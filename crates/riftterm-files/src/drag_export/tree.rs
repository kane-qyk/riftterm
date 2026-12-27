use crate::drag_export::RemoteDragFile;
use crate::file_browser::{
    FileBrowserBackendKind, FileBrowserService, FileTransferEntryError,
    file_browser_copy_destination_invalid,
};
use crate::remote_file::RemoteFileService;
use crate::sftp::{SftpFileEntry, SftpFileType, SftpTransferControl};
use std::path::PathBuf;

/// Selecting an ancestor and its child in a tree exports the ancestor once.
/// Local identities are not wire tokens; only remote paths use decoded bytes.
pub fn prune_nested_roots(
    backend: FileBrowserBackendKind,
    roots: Vec<SftpFileEntry>,
) -> anyhow::Result<Vec<SftpFileEntry>> {
    anyhow::ensure!(roots.len() <= 1024, FileTransferEntryError::LimitExceeded);
    if backend == FileBrowserBackendKind::Local {
        return Ok(roots
            .iter()
            .filter(|entry| {
                !roots.iter().any(|parent| {
                    parent.path != entry.path
                        && parent.is_directory()
                        && file_browser_copy_destination_invalid(
                            backend,
                            &parent.path,
                            &entry.path,
                            true,
                        )
                })
            })
            .cloned()
            .collect());
    }
    let identities = roots
        .iter()
        .map(|entry| {
            let path = entry.remote_path();
            path.raw_path()
                .map(|raw| raw.unwrap_or_else(|| path.display_path.into_bytes()))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(roots
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            !roots.iter().enumerate().any(|(parent_index, parent)| {
                if parent_index == *index || parent.file_type != SftpFileType::Directory {
                    return false;
                }
                let mut prefix = identities[parent_index].clone();
                while prefix.len() > 1 && prefix.last() == Some(&b'/') {
                    prefix.pop();
                }
                if !prefix.ends_with(b"/") {
                    prefix.push(b'/');
                }
                identities[*index].starts_with(&prefix)
            })
        })
        .map(|(_, entry)| entry.clone())
        .collect())
}

#[derive(Clone, Debug)]
pub struct RemoteDragEntry {
    pub relative_path: PathBuf,
    pub root_index: usize,
    pub file: RemoteDragFile,
    pub is_directory: bool,
}

/// Enumerate metadata on a worker; files remain deferred and empty directories
/// have descriptors of their own. Raw remote paths come from the SFTP listing.
pub fn enumerate_remote_drag(
    service: &RemoteFileService,
    roots: Vec<SftpFileEntry>,
    control: &SftpTransferControl,
) -> anyhow::Result<Vec<RemoteDragEntry>> {
    service.export_sftp_service().enumerate_drag(roots, control)
}

pub fn enumerate_remote_drag_with_root_controls(
    service: &RemoteFileService,
    roots: Vec<SftpFileEntry>,
    control: &SftpTransferControl,
    root_controls: Vec<SftpTransferControl>,
) -> anyhow::Result<Vec<RemoteDragEntry>> {
    service
        .export_sftp_service()
        .enumerate_drag_with_root_controls(roots, control, root_controls)
}

pub fn enumerate_file_browser_drag_with_root_controls(
    service: &FileBrowserService,
    roots: Vec<SftpFileEntry>,
    control: &SftpTransferControl,
    root_controls: Vec<SftpTransferControl>,
) -> anyhow::Result<Vec<RemoteDragEntry>> {
    if let FileBrowserService::Remote(service) = service {
        return enumerate_remote_drag_with_root_controls(service, roots, control, root_controls);
    }
    if matches!(service, FileBrowserService::Ftp(_)) {
        return enumerate_ftp(service, roots, control, root_controls);
    }
    anyhow::bail!(FileTransferEntryError::UnsupportedBackend);
}

fn enumerate_ftp(
    service: &FileBrowserService,
    roots: Vec<SftpFileEntry>,
    control: &SftpTransferControl,
    root_controls: Vec<SftpTransferControl>,
) -> anyhow::Result<Vec<RemoteDragEntry>> {
    use crate::remote_file::copy_inventory::{Inventory, MAX_ENTRIES};
    anyhow::ensure!(
        roots.len() <= 1024 && (root_controls.is_empty() || root_controls.len() == roots.len()),
        FileTransferEntryError::LimitExceeded
    );
    let mut found = Vec::new();
    for (root_index, root) in roots.into_iter().enumerate() {
        control.check_cancelled()?;
        let item_control = root_controls.get(root_index).unwrap_or(control);
        if item_control.is_cancelled() {
            continue;
        }
        crate::download_path::validate_name(&root.name)?;
        let source = service.transfer_endpoint(&root.remote_path());
        let inventory =
            Inventory::scan_with_wait(&source, item_control, MAX_ENTRIES - found.len(), |item| {
                control.check_cancelled()?;
                if let FileBrowserService::Ftp(ftp) = service {
                    crate::ftp::resume::wait(ftp, item, std::time::Duration::ZERO)?;
                }
                Ok(())
            })?;
        anyhow::ensure!(
            inventory.properties(&source)?.file_type == root.file_type,
            FileTransferEntryError::SourceChanged
        );
        let mut pending = vec![(source, PathBuf::from(&root.name))];
        while let Some((endpoint, relative_path)) = pending.pop() {
            control.check_cancelled()?;
            item_control.check_cancelled()?;
            let properties = inventory.properties(&endpoint)?;
            let crate::remote_file::FileTransferEndpoint::Ftp { path, .. } = &endpoint else {
                unreachable!("FTP inventory");
            };
            for child in inventory.children(&endpoint)?.into_iter().rev() {
                let properties = inventory.properties(&child)?;
                crate::download_path::validate_name(&properties.name)?;
                pending.push((child, relative_path.join(&properties.name)));
            }
            found.push(RemoteDragEntry {
                relative_path,
                root_index,
                is_directory: properties.is_directory(),
                file: RemoteDragFile {
                    display_name: properties.name.clone().into(),
                    remote_path: path.clone(),
                    size: properties.size,
                    modified_at: properties.modified_at.map(|value| {
                        std::time::UNIX_EPOCH + std::time::Duration::from_secs(u64::from(value))
                    }),
                },
            });
        }
    }
    anyhow::ensure!(!found.is_empty(), FileTransferEntryError::NoSelection);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::prune_nested_roots;
    use crate::file_browser::FileBrowserBackendKind;
    use crate::local_fs::LocalFileService;
    use crate::sftp::{RemoteFilePath, SftpFileEntry, SftpFileType};
    fn entry(raw: &[u8], directory: bool) -> SftpFileEntry {
        SftpFileEntry {
            name: "display".into(),
            path: "/same-display".into(),
            file_type: if directory {
                SftpFileType::Directory
            } else {
                SftpFileType::File
            },
            size: None,
            permissions: None,
            owner: String::new(),
            group: String::new(),
            modified_at: None,
            raw_path_token: RemoteFilePath::from_raw("/same-display", raw).raw_path_token,
            symlink_target_is_directory: false,
        }
    }
    #[test]
    fn ancestor_selection_removes_only_descendants_with_the_same_wire_identity() {
        let roots = vec![
            entry(b"/folder/child", false),
            entry(b"/folder", true),
            entry(b"/folder-other", false),
            entry(b"/other-\xff/child", false),
        ];
        let pruned = prune_nested_roots(FileBrowserBackendKind::Remote, roots.clone()).unwrap();
        assert_eq!(pruned, roots[1..]);
        assert_eq!(
            prune_nested_roots(
                FileBrowserBackendKind::Remote,
                vec![entry(b"/", true), entry(b"/child", false)],
            )
            .unwrap()
            .len(),
            1
        );
    }

    #[test]
    fn local_drag_selection_preserves_single_files_and_prunes_nested_children() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir(directory.path().join("folder")).unwrap();
        std::fs::write(directory.path().join("folder/child"), b"child").unwrap();
        std::fs::write(directory.path().join("folder-other"), b"sibling").unwrap();
        let roots = LocalFileService.list_dir(directory.path()).unwrap();
        let child = LocalFileService
            .list_dir(directory.path().join("folder"))
            .unwrap()
            .remove(0);
        assert_eq!(
            prune_nested_roots(FileBrowserBackendKind::Local, vec![child.clone()]).unwrap(),
            vec![child.clone()]
        );
        let mut selection = vec![child];
        selection.extend(roots.clone());
        assert_eq!(
            prune_nested_roots(FileBrowserBackendKind::Local, selection).unwrap(),
            roots
        );
    }

    #[test]
    fn remote_drag_selection_rejects_local_identity_tokens() {
        let mut file = entry(b"/file", false);
        file.raw_path_token = Some("local-path:/file".into());
        assert!(prune_nested_roots(FileBrowserBackendKind::Remote, vec![file]).is_err());
    }
}

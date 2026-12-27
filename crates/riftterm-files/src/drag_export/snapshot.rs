//! Sequential remote protocols share a private disk snapshot for native random reads.
use crate::drag_export::{EXPORT_READ_CHUNK, ExportObserver, ExportReadEvent, RemoteDragFile};
use crate::file_browser::{FileBrowserService, FileTransferEntryError, WeakFileBrowserService};
use crate::sftp::{SFTP_TRANSFER_CANCELLED, SftpTransferControl};
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// TempDir removal may run when a native descriptor is released on the UI thread.
// Initialize the janitor on the first worker download and only enqueue on release.
static CLEANUP: std::sync::OnceLock<std::sync::mpsc::Sender<tempfile::TempDir>> =
    std::sync::OnceLock::new();

fn cleanup_sender() -> io::Result<&'static std::sync::mpsc::Sender<tempfile::TempDir>> {
    if let Some(sender) = CLEANUP.get() {
        return Ok(sender);
    }
    let (sender, receiver) = std::sync::mpsc::channel::<tempfile::TempDir>();
    std::thread::Builder::new()
        .name("export-cleanup".into())
        .spawn(move || {
            for directory in receiver {
                drop(directory);
            }
        })?;
    let _ = CLEANUP.set(sender);
    Ok(CLEANUP.get().expect("cleanup initialized"))
}

fn remove_snapshot(snapshot: &Mutex<Snapshot>) {
    if let Ok(mut snapshot) = snapshot.try_lock()
        && let Some(directory) = snapshot.directory.take()
    {
        // A successful snapshot always initialized the worker janitor.
        let _ = CLEANUP
            .get()
            .expect("snapshot cleanup initialized")
            .send(directory);
    }
}

#[derive(Default)]
struct Snapshot {
    directory: Option<tempfile::TempDir>,
    failed: bool,
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        if let Some(directory) = self.directory.take() {
            let _ = CLEANUP
                .get()
                .expect("snapshot cleanup initialized")
                .send(directory);
        }
    }
}

pub struct SnapshotReadSource {
    service: WeakFileBrowserService,
    file: RemoteDragFile,
    observers: Arc<dyn Fn() -> ExportObserver + Send + Sync>,
    control: SftpTransferControl,
    snapshot: Arc<Mutex<Snapshot>>,
    streams: Arc<AtomicUsize>,
    options: crate::sftp_transfer_types::SftpPathTransferOptions,
}

impl SnapshotReadSource {
    pub fn new(
        service: impl Into<WeakFileBrowserService>,
        file: RemoteDragFile,
        observers: Arc<dyn Fn() -> ExportObserver + Send + Sync>,
        control: SftpTransferControl,
    ) -> Self {
        Self {
            service: service.into(),
            file,
            observers,
            control: control.child(),
            snapshot: Arc::default(),
            streams: Arc::default(),
            options: Default::default(),
        }
    }

    pub fn with_path_options(
        mut self,
        options: crate::sftp_transfer_types::SftpPathTransferOptions,
    ) -> Self {
        self.options = options;
        self
    }
    /// Only native workers call open/read_at; no content is fetched during render.
    pub fn open(&self) -> io::Result<SnapshotReadStream> {
        let observer = (self.observers)();
        let result = self.control.check_cancelled().and_then(|()| {
            self.streams
                .try_update(Ordering::AcqRel, Ordering::Acquire, |count| {
                    (count < 16).then_some(count + 1)
                })
                .map(|_| ())
                .map_err(|_| FileTransferEntryError::LimitExceeded.into())
        });
        if let Err(error) = result {
            observer(ExportReadEvent::Failed {
                backend: self.service.kind(),
                error,
            });
            return Err(io::Error::other("Remote file export unavailable"));
        }
        let control = self.control.child();
        observer(ExportReadEvent::Opened(control.clone()));
        Ok(SnapshotReadStream {
            service: self.service.clone(),
            file: self.file.clone(),
            observer,
            control,
            snapshot: self.snapshot.clone(),
            finished: false,
            streams: self.streams.clone(),
            options: self
                .options
                .with_transfer_options(self.options.transfer_options().clone()),
        })
    }

    pub fn cancel(&self) {
        self.control.cancel();
        remove_snapshot(&self.snapshot);
    }

    pub fn cancellation_cleanup(&self) -> (SftpTransferControl, Arc<dyn Fn() + Send + Sync>) {
        let snapshot = Arc::downgrade(&self.snapshot);
        (
            self.control.clone(),
            Arc::new(move || {
                if let Some(snapshot) = snapshot.upgrade() {
                    remove_snapshot(&snapshot);
                }
            }),
        )
    }
}

impl Drop for SnapshotReadSource {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub struct SnapshotReadStream {
    service: WeakFileBrowserService,
    file: RemoteDragFile,
    observer: ExportObserver,
    control: SftpTransferControl,
    snapshot: Arc<Mutex<Snapshot>>,
    finished: bool,
    streams: Arc<AtomicUsize>,
    options: crate::sftp_transfer_types::SftpPathTransferOptions,
}

impl SnapshotReadStream {
    pub fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.len() > EXPORT_READ_CHUNK {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        if buffer.is_empty() {
            return Ok(0);
        }
        let result = self.read_snapshot(offset, buffer);
        match result {
            Ok((length, total)) => {
                (self.observer)(ExportReadEvent::Delivered {
                    offset,
                    length: length as u64,
                    total: Some(total),
                });
                Ok(length)
            }
            Err(error) => {
                remove_snapshot(&self.snapshot);
                if !self.finished {
                    self.finished = true;
                    (self.observer)(ExportReadEvent::Failed {
                        backend: self.service.kind(),
                        error,
                    });
                }
                Err(io::Error::other("Remote file export failed"))
            }
        }
    }

    fn read_snapshot(&self, offset: u64, buffer: &mut [u8]) -> anyhow::Result<(usize, u64)> {
        let service = self
            .service
            .upgrade()
            .ok_or_else(|| anyhow::Error::new(FileTransferEntryError::Unavailable))?;
        wait_for_source(&service, &self.control)?;
        let mut snapshot = loop {
            wait_for_source(&service, &self.control)?;
            match self.snapshot.try_lock() {
                Ok(snapshot) => break snapshot,
                Err(std::sync::TryLockError::WouldBlock) => {
                    std::thread::sleep(std::time::Duration::from_millis(25))
                }
                Err(_) => anyhow::bail!("Remote export snapshot unavailable"),
            }
        };
        anyhow::ensure!(!snapshot.failed, "Remote export snapshot failed");
        if snapshot.directory.is_none() {
            let result = (|| {
                let before = service.remote_file_properties(&self.file.remote_path)?;
                anyhow::ensure!(
                    self.file.size.is_none_or(|size| Some(size) == before.size)
                        && self.file.modified_at.is_none_or(|mtime| before
                            .modified_at
                            .is_some_and(|value| mtime
                                == std::time::UNIX_EPOCH
                                    + std::time::Duration::from_secs(u64::from(value)))),
                    FileTransferEntryError::SourceChanged
                );
                cleanup_sender()?;
                let directory = tempfile::tempdir()?;
                let target = directory.path().join("content");
                if matches!(service, FileBrowserService::Ftp(_)) {
                    self.options.secure_staging_directory(directory.path())?;
                }
                let progress = |bytes| {
                    (self.observer)(ExportReadEvent::Progress {
                        bytes,
                        total: self.file.size,
                    });
                };
                let bytes = match &service {
                    FileBrowserService::Ftp(ftp) => self.options.ftp_runtime.download(
                        ftp,
                        &self.file.remote_path.display_path,
                        directory.path(),
                        &target,
                        false,
                        &self.control,
                        self.options.transfer_options(),
                        true,
                        |bytes, _| progress(bytes),
                    )?,
                    _ => anyhow::bail!(FileTransferEntryError::UnsupportedBackend),
                };
                let after = service.remote_file_properties(&self.file.remote_path)?;
                anyhow::ensure!(
                    before.size == after.size
                        && before.modified_at == after.modified_at
                        && before.file_type == after.file_type,
                    FileTransferEntryError::SourceChanged
                );
                anyhow::ensure!(
                    self.file.size.is_none_or(|size| bytes == size),
                    FileTransferEntryError::SourceChanged
                );
                Ok::<_, anyhow::Error>(directory)
            })();
            match result {
                Ok(directory) => snapshot.directory = Some(directory),
                Err(error) => {
                    snapshot.failed = true;
                    return Err(error);
                }
            }
        }
        let mut reader = std::fs::File::open(
            snapshot
                .directory
                .as_ref()
                .expect("snapshot initialized")
                .path()
                .join("content"),
        )?;
        let total = reader.metadata()?.len();
        reader.seek(SeekFrom::Start(offset))?;
        let length = reader.read(buffer)?;
        self.control.check_cancelled()?;
        wait_for_source(&service, &self.control)?;
        Ok((length, total))
    }

    pub fn cancel(&self) {
        self.control.cancel();
    }
}

impl Drop for SnapshotReadStream {
    fn drop(&mut self) {
        self.streams.fetch_sub(1, Ordering::AcqRel);
        if !self.finished {
            (self.observer)(ExportReadEvent::Finished(if self.control.is_cancelled() {
                Err(SFTP_TRANSFER_CANCELLED.into())
            } else {
                Ok(0)
            }));
        }
        self.control.cancel();
    }
}

fn wait_for_source(
    service: &FileBrowserService,
    control: &SftpTransferControl,
) -> anyhow::Result<()> {
    match service {
        FileBrowserService::Ftp(ftp) => Ok(crate::ftp::resume::wait(
            ftp,
            control,
            std::time::Duration::ZERO,
        )?),
        _ => anyhow::bail!(FileTransferEntryError::UnsupportedBackend),
    }
}

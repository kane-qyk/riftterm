//! File-browser failure labels relocated from the removed Android labels module.
//! Strings and logic are unchanged; only the Android/MTP branches were dropped.
use rust_i18n::t;

/// Preserve unrelated backends' diagnostics; error chains never expose raw backend output.
pub(in crate::features) fn file_error_message(error: &anyhow::Error) -> String {
    if let Some(error) = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<riftterm_files::ftp::FtpError>())
    {
        return crate::features::ftp::labels::error_message(error);
    }

    if let Some(error) = error.chain().find_map(|cause| {
        cause.downcast_ref::<riftterm_files::file_browser::FileTransferEntryError>()
    }) {
        use riftterm_files::file_browser::FileTransferEntryError;
        return match error {
            FileTransferEntryError::Unavailable => t!("fileExplorer.transferSourceUnavailable"),
            FileTransferEntryError::UnsupportedBackend => {
                t!("fileExplorer.transferBackendUnsupported")
            }
            FileTransferEntryError::InvalidDestination => {
                t!("fileExplorer.transferInvalidDestination")
            }
            FileTransferEntryError::PickerFailed => t!("fileExplorer.transferPickerFailed"),
            FileTransferEntryError::PickerClosed => t!("fileExplorer.transferPickerClosed"),
            FileTransferEntryError::PickerAlreadyOpen => {
                t!("fileExplorer.transferPickerAlreadyOpen")
            }
            FileTransferEntryError::DragPlatformUnsupported => {
                t!("fileExplorer.dragPlatformUnsupported")
            }
            FileTransferEntryError::NoSelection => t!("fileExplorer.transferNoSelection"),
            FileTransferEntryError::UnsupportedFileType => {
                t!("fileExplorer.transferUnsupportedFileType")
            }
            FileTransferEntryError::SourceChanged => t!("fileExplorer.transferSourceChanged"),
            FileTransferEntryError::LimitExceeded => t!("fileExplorer.transferLimitExceeded"),
            FileTransferEntryError::TargetExists => t!("fileExplorer.transferTargetExists"),
        }
        .into_owned();
    }
    error.to_string()
}

/// Classify failures without formatting the error chain, which can contain user data.
pub(in crate::features) fn file_error_code(error: &anyhow::Error) -> &'static str {
    if let Some(error) = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<riftterm_files::ftp::FtpError>())
    {
        return if *error == riftterm_files::ftp::FtpError::Cancelled {
            "Cancelled"
        } else {
            error.code()
        };
    }

    for cause in error.chain() {
        if let Some(error) =
            cause.downcast_ref::<riftterm_files::file_browser::FileTransferEntryError>()
        {
            return error.code();
        }
        if let Some(error) = cause.downcast_ref::<std::io::Error>() {
            return io_error_code(error);
        }
    }
    if error
        .chain()
        .any(|cause| cause.to_string() == riftterm_files::sftp::SFTP_TRANSFER_CANCELLED)
    {
        "Cancelled"
    } else {
        "OperationFailed"
    }
}

fn io_error_code(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::NotFound => "FileMissing",
        std::io::ErrorKind::PermissionDenied => "PermissionDenied",
        std::io::ErrorKind::TimedOut => "Timeout",
        _ => "Io",
    }
}

pub(in crate::features) fn log_file_error(
    operation: &'static str,
    backend: riftterm_files::file_browser::FileBrowserBackendKind,
    request_id: &str,
    error: &anyhow::Error,
) {
    let code = file_error_code(error);
    if code != "Cancelled" {
        tracing::warn!(operation, backend = ?backend, request_id, error_code = code, "File browser operation failed");
    }
}

#[cfg(test)]
mod tests {
    use super::{file_error_code, file_error_message, log_file_error};
    use riftterm_files::file_browser::{FileBrowserBackendKind, FileTransferEntryError};

    #[test]
    fn file_error_codes_stay_stable_without_sensitive_error_context() {
        assert_eq!(
            file_error_code(&anyhow::Error::new(std::io::Error::from(
                std::io::ErrorKind::PermissionDenied
            ))),
            "PermissionDenied"
        );
        assert_eq!(
            file_error_code(&anyhow::anyhow!("unknown sensitive detail")),
            "OperationFailed"
        );
        assert_eq!(
            file_error_code(&anyhow::Error::new(FileTransferEntryError::Unavailable)),
            FileTransferEntryError::Unavailable.code()
        );
    }

    #[test]
    fn cancelled_failures_are_recognized_across_surviving_backends() {
        assert_eq!(
            file_error_code(&anyhow::Error::new(
                riftterm_files::ftp::FtpError::Cancelled
            )),
            "Cancelled"
        );
        let cancelled = anyhow::anyhow!("transfer stopped")
            .context(riftterm_files::sftp::SFTP_TRANSFER_CANCELLED);
        assert_eq!(file_error_code(&cancelled), "Cancelled");
    }

    #[test]
    fn file_error_messages_keep_translations_for_surviving_backends() {
        riftterm_i18n::preload().expect("catalog");
        assert_eq!(
            file_error_message(&anyhow::Error::new(FileTransferEntryError::Unavailable)),
            rust_i18n::t!("fileExplorer.transferSourceUnavailable").into_owned()
        );
        let unrelated = anyhow::Error::new(riftterm_transport::SessionError::NotFound(
            "other backend".into(),
        ));
        assert_eq!(file_error_message(&unrelated), unrelated.to_string());
    }

    #[test]
    fn file_diagnostics_include_stable_failure_codes_without_sensitive_error_context() {
        use std::io::Write;
        use std::sync::{Arc, Mutex};
        #[derive(Clone)]
        struct LogWriter(Arc<Mutex<Vec<u8>>>);
        impl Write for LogWriter {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let sink = LogWriter(bytes.clone());
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_max_level(tracing::Level::WARN)
            .with_writer(move || sink.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            let error = anyhow::Error::new(std::io::Error::from(std::io::ErrorKind::NotFound))
                .context("sensitive path, device and output");
            log_file_error(
                "list-directory",
                FileBrowserBackendKind::Remote,
                "request-1",
                &error,
            );
            log_file_error(
                "list-directory",
                FileBrowserBackendKind::Remote,
                "request-cancelled",
                &anyhow::Error::new(riftterm_files::ftp::FtpError::Cancelled),
            );
        });
        let logs = String::from_utf8(bytes.lock().unwrap().clone()).unwrap();
        assert!(logs.contains("list-directory"));
        assert!(logs.contains("request-1"));
        assert!(logs.contains("FileMissing"));
        assert!(!logs.contains("sensitive"));
        assert!(!logs.contains("request-cancelled"));
    }
}

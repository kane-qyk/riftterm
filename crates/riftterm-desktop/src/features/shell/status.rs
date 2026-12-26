use rust_i18n::t;
use std::borrow::Cow;

/// Keep operation arguments until display so language changes also update pending work.
pub(in crate::features) enum ShellStatus {
    Text(String),
    SavingConnection,
    SavingDefaults,
    RestoringTabs(usize),
    RestoredWindows,
    RestoredPanes,
    RestoredTabs,
    MissingConnection(String),
    UnsupportedTab { title: String, kind: String },
    RestoredOpenTabs,
    RestoredWorkspace,
    RestoreFailed(String),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum StatusKind {
    Ready,
    Running,
    Attention,
}

impl StatusKind {
    pub(super) fn label(self) -> String {
        match self {
            Self::Ready => t!("appShell.sessionReady"),
            Self::Running => t!("appShell.sessionRunning"),
            Self::Attention => t!("appShell.sessionAttention"),
        }
        .into_owned()
    }
}

impl ShellStatus {
    pub(super) fn kind(&self) -> StatusKind {
        match self {
            // Preserve the existing classification only for legacy free-form callers.
            Self::Text(text) if text.starts_with("running") => StatusKind::Running,
            Self::Text(text) if text.contains("failed") || text.contains("error") => {
                StatusKind::Attention
            }
            Self::RestoreFailed(_) | Self::MissingConnection(_) | Self::UnsupportedTab { .. } => {
                StatusKind::Attention
            }
            Self::SavingConnection | Self::SavingDefaults | Self::RestoringTabs(_) => {
                StatusKind::Running
            }
            Self::Text(_)
            | Self::RestoredWindows
            | Self::RestoredPanes
            | Self::RestoredTabs
            | Self::RestoredOpenTabs
            | Self::RestoredWorkspace => StatusKind::Ready,
        }
    }

    pub(super) fn message(&self, locale: &str) -> Cow<'_, str> {
        match self {
            Self::Text(text) => Cow::Borrowed(text),
            Self::SavingConnection => t!("dialog.savingConnection", locale = locale),
            Self::SavingDefaults => t!("dialog.savingDefaultSessionSettings", locale = locale),
            Self::RestoringTabs(count) => t!(
                "settings.restoringWorkspaceTabs",
                locale = locale,
                count = count
            ),
            Self::RestoredWindows => t!("settings.restoredWindowLayout", locale = locale),
            Self::RestoredPanes => t!("settings.restoredPaneLayout", locale = locale),
            Self::RestoredTabs => t!("settings.restoredTabs", locale = locale),
            Self::MissingConnection(id) => t!(
                "settings.restoreSkippedMissingConnection",
                locale = locale,
                id = id
            ),
            Self::UnsupportedTab { title, kind } => t!(
                "settings.restoreSkippedUnsupportedTab",
                locale = locale,
                title = title,
                kind = kind
            ),
            Self::RestoredOpenTabs => {
                t!("settings.restoredPaneLayoutFromOpenTabs", locale = locale)
            }
            Self::RestoredWorkspace => t!("settings.restoredWorkspacePaneLayout", locale = locale),
            Self::RestoreFailed(error) => t!(
                "settings.restorePaneLayoutFailed",
                locale = locale,
                error = error
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ShellStatus, StatusKind};

    #[test]
    fn restore_failure_and_ready_status_kinds() {
        assert_eq!(
            ShellStatus::RestoreFailed("timeout".into()).kind(),
            StatusKind::Attention
        );
        assert_eq!(ShellStatus::RestoredTabs.kind(), StatusKind::Ready);
    }
}

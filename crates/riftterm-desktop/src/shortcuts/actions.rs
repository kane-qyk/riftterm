//! Semantic GPUI actions dispatched by the resolved RiftTerm keymap.

use gpui::actions;

actions!(
    riftterm_shortcuts,
    [
        TerminalCopy,
        TerminalPaste,
        TerminalPasteSelected,
        TerminalFind,
        TerminalClear,
        TerminalClearAll,
        TerminalCommandPrevious,
        TerminalCommandNext,
        TerminalCommandSelect,
        TerminalSelectAll,
        ManageSyncGroups,
        ShowCommandSuggestions,
        ToggleRecording,
        NewSession,
        OpenNewSessionMenu,
        TemporarySshLink,
        QuickSwitch,
        NewLocalTerminal,
        CloseTab,
        NextTab,
        PreviousTab,
        NextTerminalGroup,
        PreviousTerminalGroup,
        DuplicateSession,
        MultiplexSsh,
        DuplicateSessionWithCommand,
        MultiplexSshWithCommand,
        ToggleLeftSidebar,
        ToggleRightSidebar,
        TogglePaneFocus,
        ToggleNativeFullscreen,
        ZoomIn,
        ZoomOut,
        ResetZoom,
        OpenSettings,
        OpenChat,
        ShowAllCommands,
        RenameFile,
        UploadFile,
        DownloadFiles,
        CopySelectedConnections,
        LockScreen
    ]
);

#[derive(Clone, Debug, PartialEq, Eq, gpui::Action)]
#[action(namespace = riftterm_shortcuts, no_json)]
pub(crate) struct SwitchToTab {
    pub(crate) index: usize,
}

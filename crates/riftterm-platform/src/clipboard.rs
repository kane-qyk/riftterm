//! 剪贴板

/// 剪贴板
pub struct Clipboard;

impl Clipboard {
    pub fn new() -> Self {
        Self
    }

    pub async fn read(&self, _clipboard_type: u8) -> Option<String> {
        None
    }

    pub async fn write(&self, text: &str, _clipboard_type: u8) -> gpui::Result<()> {
        let _ = text;
        Ok(())
    }
}

impl Default for Clipboard {
    fn default() -> Self {
        Self::new()
    }
}

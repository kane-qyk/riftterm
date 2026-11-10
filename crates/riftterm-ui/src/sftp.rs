//! SFTP 文件视图

pub struct SFTPView {
    pub current_path: String,
    pub files: Vec<String>,
}

impl SFTPView {
    pub fn new() -> Self {
        Self {
            current_path: "/".to_string(),
            files: Vec::new(),
        }
    }
}

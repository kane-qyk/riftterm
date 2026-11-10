//! 密钥环

/// 密钥环 (凭据存储)
pub struct KeyRing;

impl KeyRing {
    pub fn new() -> Self {
        Self
    }

    /// 保存凭据
    pub fn store(&self, key: &str, value: &str) -> Result<(), anyhow::Error> {
        let _ = (key, value);
        Ok(())
    }

    /// 获取凭据
    pub fn load(&self, key: &str) -> Result<Option<String>, anyhow::Error> {
        let _ = key;
        Ok(None)
    }

    /// 删除凭据
    pub fn remove(&self, key: &str) -> Result<(), anyhow::Error> {
        let _ = key;
        Ok(())
    }
}

impl Default for KeyRing {
    fn default() -> Self {
        Self::new()
    }
}

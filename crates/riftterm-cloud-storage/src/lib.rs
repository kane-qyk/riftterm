//! Minimal stub crate for riftterm-cloud-storage types used by riftterm-desktop.

pub mod auth {
    /// GitHub Gist device flow event.
    #[derive(Debug, Clone)]
    pub enum GithubGistAuthEvent {
        Pending,
        Failed(String),
        Cancelled,
        Succeeded { access_token: String, gist_id: String, login: String },
        Started { user_code: String, verification_uri: String },
        Polling { slow_down: bool },
    }

    /// GitHub Gist auth job event.
    #[derive(Debug, Clone)]
    pub struct GithubGistAuthJobEvent {
        pub poll_url: String,
        pub job_id: String,
        pub event: super::auth::GithubGistAuthEvent,
    }

    impl Default for GithubGistAuthJobEvent {
        fn default() -> Self {
            Self {
                poll_url: String::new(),
                job_id: String::new(),
                event: super::auth::GithubGistAuthEvent::Pending,
            }
        }
    }

    /// Run the GitHub Gist device authorization flow.
    pub fn run_github_gist_device_flow(
        _job_id: String,
        _existing_gist_id: Option<String>,
        _cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
        _tx: std::sync::mpsc::Sender<super::auth::GithubGistAuthEvent>,
    ) -> Result<super::auth::GithubGistAuthEvent, String> {
        Ok(GithubGistAuthEvent::Pending)
    }
}

pub mod metrics {
    /// Begin a metrics scope.
    pub fn begin_scope() -> (std::sync::Arc<std::sync::Mutex<riftterm_core::CloudSyncIoStats>>, String) {
        (std::sync::Arc::new(std::sync::Mutex::new(riftterm_core::CloudSyncIoStats::default())), String::new())
    }

    /// End the metrics scope.
    pub fn end_scope() {}
}

pub mod test_support {
    /// Cloud storage fixture for tests.
    pub struct CloudStorageFixture;

    /// Drive fixture for tests.
    pub struct DriveFixture;

    /// Create a temporary test drive with the given HTTP client.
    pub fn with_test_drive_http(
        _f: impl FnOnce(&str) -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        Ok(())
    }
}

// Re-export key types from the stub.
pub use auth::GithubGistAuthEvent;
pub use auth::GithubGistAuthJobEvent;
pub use auth::run_github_gist_device_flow;

/// Cloud token sink trait.
pub trait CloudTokenSink {
    fn save_token(&mut self, token: &str);
}

/// OpenDAL drive remote.
#[derive(Debug, Clone)]
pub struct OpenDalDriveRemote {
    pub endpoint: String,
}

impl OpenDalDriveRemote {
    pub fn google_drive(
        _settings: &riftterm_core::OAuthDriveSyncSettings,
        _sink: std::sync::Arc<dyn crate::CloudTokenSink>,
        _stats: std::sync::Arc<std::sync::Mutex<riftterm_core::CloudSyncIoStats>>,
    ) -> Result<Self, riftterm_core::CloudSyncError> {
        Ok(Self { endpoint: String::new() })
    }
    pub fn onedrive(
        _settings: &riftterm_core::OAuthDriveSyncSettings,
        _sink: std::sync::Arc<dyn crate::CloudTokenSink>,
        _stats: std::sync::Arc<std::sync::Mutex<riftterm_core::CloudSyncIoStats>>,
    ) -> Result<Self, riftterm_core::CloudSyncError> {
        Ok(Self { endpoint: String::new() })
    }
    pub fn aliyun_drive(
        _settings: &riftterm_core::AliyunDriveSyncSettings,
        _sink: std::sync::Arc<dyn crate::CloudTokenSink>,
        _stats: std::sync::Arc<std::sync::Mutex<riftterm_core::CloudSyncIoStats>>,
    ) -> Result<Self, riftterm_core::CloudSyncError> {
        Ok(Self { endpoint: String::new() })
    }
}

impl riftterm_core::cloud_sync::CloudSyncRemote for OpenDalDriveRemote {
    fn provider(&self) -> &'static str { "drive" }
    fn create_dir(&self, _path: &str) -> Result<(), riftterm_core::CloudSyncError> { Ok(()) }
    fn read_if_exists(&self, _path: &str) -> Result<Option<Vec<u8>>, riftterm_core::CloudSyncError> { Ok(None) }
    fn write(&self, _path: &str, _bytes: &[u8]) -> Result<(), riftterm_core::CloudSyncError> { Ok(()) }
    fn delete(&self, _path: &str) -> Result<(), riftterm_core::CloudSyncError> { Ok(()) }
    fn list_files(&self, _path: &str) -> Result<Vec<String>, riftterm_core::CloudSyncError> { Ok(Vec::new()) }
}

/// OpenDAL remote.
#[derive(Debug, Clone)]
pub struct OpenDalRemote;

impl OpenDalRemote {
    pub fn webdav(_settings: &riftterm_core::WebdavSyncSettings, _stats: std::sync::Arc<std::sync::Mutex<riftterm_core::CloudSyncIoStats>>) -> Result<Self, riftterm_core::CloudSyncError> {
        Ok(Self)
    }
    pub fn s3(_settings: &riftterm_core::S3SyncSettings, _stats: std::sync::Arc<std::sync::Mutex<riftterm_core::CloudSyncIoStats>>) -> Result<Self, riftterm_core::CloudSyncError> {
        Ok(Self)
    }
}

impl riftterm_core::cloud_sync::CloudSyncRemote for OpenDalRemote {
    fn provider(&self) -> &'static str { "local" }
    fn create_dir(&self, _path: &str) -> Result<(), riftterm_core::CloudSyncError> { Ok(()) }
    fn read_if_exists(&self, _path: &str) -> Result<Option<Vec<u8>>, riftterm_core::CloudSyncError> { Ok(None) }
    fn write(&self, _path: &str, _bytes: &[u8]) -> Result<(), riftterm_core::CloudSyncError> { Ok(()) }
    fn delete(&self, _path: &str) -> Result<(), riftterm_core::CloudSyncError> { Ok(()) }
    fn list_files(&self, _path: &str) -> Result<Vec<String>, riftterm_core::CloudSyncError> { Ok(Vec::new()) }
}

/// Native AliyunDrive remote.
#[derive(Debug, Clone)]
pub struct NativeAliyunDriveRemote;

/// Native Google Drive remote.
#[derive(Debug, Clone)]
pub struct NativeGoogleDriveRemote;

/// Native OneDrive remote.
#[derive(Debug, Clone)]
pub struct NativeOneDriveRemote;

/// Native S3 remote.
#[derive(Debug, Clone)]
pub struct NativeS3Remote;

/// Native snippet HTTP client.
#[derive(Debug, Clone)]
pub struct NativeSnippetHttpClient;

impl NativeSnippetHttpClient {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

impl riftterm_core::cloud_sync::snippet::SnippetHttpClient for NativeSnippetHttpClient {
    fn send(&self, _request: riftterm_core::cloud_sync::snippet::SnippetHttpRequest) -> Result<riftterm_core::cloud_sync::snippet::SnippetHttpResponse, riftterm_core::CloudSyncError> {
        Ok(riftterm_core::cloud_sync::snippet::SnippetHttpResponse {
            status: 200,
            body: String::new(),
        })
    }
}

/// Native WebDAV remote.
#[derive(Debug, Clone)]
pub struct NativeWebdavRemote;

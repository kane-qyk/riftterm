use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::task::{Context, Poll};
use std::time::Instant;

mod maintenance;
use self::maintenance::MaintenanceSchedule;

use futures::channel::oneshot;
use riftterm_core::{
    AiSettings, AppSettingsSummary, CommandHistoryEntry, DeviceWindowManifest, Group,
    KeywordHighlightConfig, MainWindowState, OtpEntry, ProxyConfig, ProxyGroup, QuickCommand,
    QuickCommandCategory, SavedConnection, SavedCredential, SavedPassword, SshKey,
    TranslationSettings, TunnelConfig, TunnelGroup, WorkspaceId, WorkspaceRestoreManifest,
};

use crate::maintenance::LocalStorageMaintenanceResult;
use crate::storage::{ConnectionStore, StorageError, WorkspaceStartupRestore};

const STORE_QUEUE_CAPACITY: usize = 256;

pub type RequestId = u64;

#[derive(Clone)]
pub struct StoreConfig {
    pub config_dir: PathBuf,
    pub portable_key_path: Option<PathBuf>,
}

impl fmt::Debug for StoreConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StoreConfig")
            .field("config_dir", &self.config_dir)
            .field(
                "portable_key_path",
                &self.portable_key_path.as_ref().map(|_| "<configured>"),
            )
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StoreDomain {
    Bootstrap,
    Settings,
    WindowState,
    Connections,
    Commands,
    Notes,
    Security,
    Tunnels,
    Backups,
    Sessions,
    Ai,
    Terminal,
    Transfers,
    Shutdown,
    Barrier,
}

#[derive(Clone, PartialEq, Eq)]
pub struct StoreOperationError {
    category: &'static str,
    message: String,
    local_replica_payload_limit: Option<u64>,
}

impl StoreOperationError {
    pub fn category(&self) -> &'static str {
        self.category
    }

    pub fn user_message(&self) -> &str {
        &self.message
    }

    /// Typed, non-secret detail retained across the worker boundary.
    pub fn local_replica_payload_limit(&self) -> Option<u64> {
        self.local_replica_payload_limit
    }

    fn unavailable(message: impl Into<String>) -> Self {
        Self {
            category: "unavailable",
            message: message.into(),
            local_replica_payload_limit: None,
        }
    }
}

impl From<StorageError> for StoreOperationError {
    fn from(error: StorageError) -> Self {
        let local_replica_payload_limit = match &error {
            StorageError::PortableSnapshot(
                riftterm_core::PortableSnapshotError::LocalReplicaPayloadTooLarge { limit_bytes },
            ) => Some(*limit_bytes),
            _ => None,
        };
        let category = match &error {
            StorageError::TerminalMacro(error) => match error {
                riftterm_core::terminal_macro::MacroError::ArchiveLimit => "macro_size_limit",
                riftterm_core::terminal_macro::MacroError::CategoryConflict => {
                    "macro_category_conflict"
                }
                riftterm_core::terminal_macro::MacroError::MetadataConflict => {
                    "macro_metadata_conflict"
                }
                riftterm_core::terminal_macro::MacroError::NotFound => "macro_not_found",
                riftterm_core::terminal_macro::MacroError::Unsupported => "macro_unsupported",
                _ => "macro_invalid",
            },
            StorageError::PortableSnapshot(
                riftterm_core::PortableSnapshotError::LocalReplicaPayloadTooLarge { .. },
            ) => "replica_payload_too_large",
            StorageError::CreateDir { .. } => "create_dir",
            StorageError::Open { .. } => "open",
            StorageError::Crypto(_)
            | StorageError::MissingMasterKey
            | StorageError::MissingPortableKey { .. } => "crypto",
            StorageError::InvalidData(_) | StorageError::PortableSnapshotEntity { .. } => {
                "invalid_data"
            }
            _ => "storage",
        };
        Self {
            category,
            message: error.to_string(),
            local_replica_payload_limit,
        }
    }
}

impl fmt::Debug for StoreOperationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StoreOperationError")
            .field("category", &self.category)
            .field("message", &"<redacted>")
            .finish()
    }
}

impl fmt::Display for StoreOperationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for StoreOperationError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreSubmitError {
    QueueFull,
    Disconnected,
    ShuttingDown,
}

impl fmt::Display for StoreSubmitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueueFull => formatter.write_str("the storage request queue is full"),
            Self::Disconnected => formatter.write_str("the storage worker is unavailable"),
            Self::ShuttingDown => formatter.write_str("the storage runtime is shutting down"),
        }
    }
}

impl std::error::Error for StoreSubmitError {}

pub trait StoreRequest: Send + 'static {
    type Response: Send + 'static;

    fn domain(&self) -> StoreDomain;

    /// Whether this request updates flush-barrier failures. Opting out means
    /// neither recording a failure nor resolving any earlier domain failure.
    fn records_failures(&self) -> bool {
        true
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError>;
}

pub struct StoreFnRequest<F, T> {
    domain: StoreDomain,
    operation: F,
    response: PhantomData<fn() -> T>,
}

pub fn store_request<F, T>(domain: StoreDomain, operation: F) -> StoreFnRequest<F, T>
where
    F: FnOnce(&ConnectionStore) -> Result<T, StorageError> + Send + 'static,
    T: Send + 'static,
{
    StoreFnRequest {
        domain,
        operation,
        response: PhantomData,
    }
}

pub fn store_mutation<F, T>(domain: StoreDomain, operation: F) -> StoreFnRequest<F, T>
where
    F: FnOnce(&ConnectionStore) -> Result<T, StorageError> + Send + 'static,
    T: Send + 'static,
{
    store_request(domain, operation)
}

impl<F, T> StoreRequest for StoreFnRequest<F, T>
where
    F: FnOnce(&ConnectionStore) -> Result<T, StorageError> + Send + 'static,
    T: Send + 'static,
{
    type Response = T;

    fn domain(&self) -> StoreDomain {
        self.domain
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        (self.operation)(&*store)
    }
}

struct StoreExclusiveFnRequest<F, T> {
    domain: StoreDomain,
    operation: F,
    response: PhantomData<fn() -> T>,
}

impl<F, T> StoreRequest for StoreExclusiveFnRequest<F, T>
where
    F: FnOnce(&mut ConnectionStore) -> Result<T, StorageError> + Send + 'static,
    T: Send + 'static,
{
    type Response = T;

    fn domain(&self) -> StoreDomain {
        self.domain
    }

    fn records_failures(&self) -> bool {
        false
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        (self.operation)(store)
    }
}

pub struct StoreEvent<T> {
    pub request_id: RequestId,
    pub domain: StoreDomain,
    pub generation: u64,
    pub outcome: Result<T, StoreOperationError>,
}

impl<T> fmt::Debug for StoreEvent<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StoreEvent")
            .field("request_id", &self.request_id)
            .field("domain", &self.domain)
            .field("generation", &self.generation)
            .field("outcome", &self.outcome.as_ref().map(|_| "<value>"))
            .finish()
    }
}

pub struct StoreTask<T> {
    request_id: RequestId,
    receiver: oneshot::Receiver<StoreEvent<T>>,
}

impl<T> StoreTask<T> {
    pub fn request_id(&self) -> RequestId {
        self.request_id
    }
}

impl<T> Future for StoreTask<T> {
    type Output = StoreEvent<T>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match Pin::new(&mut self.receiver).poll(cx) {
            Poll::Ready(Ok(event)) => Poll::Ready(event),
            Poll::Ready(Err(_)) => Poll::Ready(StoreEvent {
                request_id: self.request_id,
                domain: StoreDomain::Barrier,
                generation: 0,
                outcome: Err(StoreOperationError::unavailable(
                    "the storage worker stopped before returning a result",
                )),
            }),
            Poll::Pending => Poll::Pending,
        }
    }
}

enum BarrierEffect {
    Ignore,
    Success,
    Failure(&'static str),
}

impl BarrierEffect {
    fn from_outcome<T>(records_failures: bool, outcome: &Result<T, StoreOperationError>) -> Self {
        if !records_failures {
            Self::Ignore
        } else if let Err(error) = outcome {
            Self::Failure(error.category())
        } else {
            Self::Success
        }
    }
}

type WorkerJob =
    Box<dyn FnOnce(Result<&mut ConnectionStore, &StoreOperationError>) -> BarrierEffect + Send>;

struct MaintenanceWaiter {
    request_id: RequestId,
    sender: oneshot::Sender<StoreEvent<LocalStorageMaintenanceResult>>,
}

enum WorkerMessage {
    Close {
        acknowledged: mpsc::Sender<()>,
    },
    Execute {
        domain: StoreDomain,
        job: WorkerJob,
    },
    ScheduleMaintenance {
        requested_at: Instant,
        waiter: MaintenanceWaiter,
    },
}

impl WorkerMessage {
    fn execute<R: StoreRequest>(
        request: R,
        request_id: RequestId,
        generation: u64,
        respond: impl FnOnce(StoreEvent<R::Response>) + Send + 'static,
    ) -> Self {
        let domain = request.domain();
        let records_failures = request.records_failures();
        let job: WorkerJob = Box::new(move |store| {
            // Convert a panic before accounting for the request. A failed write
            // must reach both its caller and the next flush barrier.
            let outcome = catch_unwind(AssertUnwindSafe(|| match store {
                Ok(database) => request.execute(database).map_err(StoreOperationError::from),
                Err(error) => Err(error.clone()),
            }))
            .unwrap_or_else(|_| Err(StoreOperationError::unavailable("storage request panicked")));
            let effect = BarrierEffect::from_outcome(records_failures, &outcome);
            // A receiver's waker or a discarded response may panic on this thread.
            let _ = catch_unwind(AssertUnwindSafe(|| {
                respond(StoreEvent {
                    request_id,
                    domain,
                    generation,
                    outcome,
                });
            }));
            effect
        });
        Self::Execute { domain, job }
    }
}

#[derive(Clone)]
pub struct StoreUiClient {
    sender: mpsc::SyncSender<WorkerMessage>,
    next_request_id: Arc<AtomicU64>,
    accepting: Arc<AtomicBool>,
    submission_gate: Arc<Mutex<()>>,
}

impl StoreUiClient {
    pub fn try_submit<R: StoreRequest>(
        &self,
        generation: u64,
        request: R,
    ) -> Result<StoreTask<R::Response>, StoreSubmitError> {
        self.try_submit_inner(generation, request, false)
    }

    pub fn try_submit_shutdown<R: StoreRequest>(
        &self,
        generation: u64,
        request: R,
    ) -> Result<StoreTask<R::Response>, StoreSubmitError> {
        self.try_submit_inner(generation, request, true)
    }

    fn try_submit_inner<R: StoreRequest>(
        &self,
        generation: u64,
        request: R,
        allow_shutdown: bool,
    ) -> Result<StoreTask<R::Response>, StoreSubmitError> {
        let _gate = self
            .submission_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !allow_shutdown && !self.accepting.load(Ordering::Acquire) {
            return Err(StoreSubmitError::ShuttingDown);
        }
        let request_id = self.next_request_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        let message = WorkerMessage::execute(request, request_id, generation, move |event| {
            let _ = sender.send(event);
        });
        match self.sender.try_send(message) {
            Ok(()) => Ok(StoreTask {
                request_id,
                receiver,
            }),
            Err(mpsc::TrySendError::Full(_)) => Err(StoreSubmitError::QueueFull),
            Err(mpsc::TrySendError::Disconnected(_)) => Err(StoreSubmitError::Disconnected),
        }
    }
}

#[derive(Clone)]
pub struct StoreBlockingClient {
    sender: mpsc::SyncSender<WorkerMessage>,
    next_request_id: Arc<AtomicU64>,
    accepting: Arc<AtomicBool>,
    submission_gate: Arc<Mutex<()>>,
    credential_generation: Arc<AtomicU64>,
}

impl StoreBlockingClient {
    /// Account/credential mutations only: HOTP counter consumption must not revoke itself.
    pub fn credential_generation(&self) -> u64 {
        self.credential_generation.load(Ordering::Acquire)
    }

    pub fn request_fn<F, T>(&self, domain: StoreDomain, operation: F) -> Result<T, StoreClientError>
    where
        F: FnOnce(&ConnectionStore) -> Result<T, StorageError> + Send + 'static,
        T: Send + 'static,
    {
        self.request(0, store_request(domain, operation))
            .map_err(StoreClientError::Submit)?
            .outcome
            .map_err(StoreClientError::Operation)
    }

    pub fn request_mutation_fn<F, T>(
        &self,
        domain: StoreDomain,
        operation: F,
    ) -> Result<T, StoreClientError>
    where
        F: FnOnce(&ConnectionStore) -> Result<T, StorageError> + Send + 'static,
        T: Send + 'static,
    {
        self.request(0, store_mutation(domain, operation))
            .map_err(StoreClientError::Submit)?
            .outcome
            .map_err(StoreClientError::Operation)
    }

    /// Runs a maintenance operation that needs exclusive access to the open
    /// database handle, such as compaction. Unlike the ordinary blocking
    /// requests this hands out `&mut ConnectionStore`, so it must stay off the
    /// UI thread and is never used for ordinary reads or writes.
    pub fn request_exclusive_fn<F, T>(
        &self,
        domain: StoreDomain,
        operation: F,
    ) -> Result<T, StoreClientError>
    where
        F: FnOnce(&mut ConnectionStore) -> Result<T, StorageError> + Send + 'static,
        T: Send + 'static,
    {
        self.request(
            0,
            StoreExclusiveFnRequest {
                domain,
                operation,
                response: PhantomData,
            },
        )
        .map_err(StoreClientError::Submit)?
        .outcome
        .map_err(StoreClientError::Operation)
    }

    pub fn request<R: StoreRequest>(
        &self,
        generation: u64,
        request: R,
    ) -> Result<StoreEvent<R::Response>, StoreSubmitError> {
        self.request_inner(generation, request, false)
    }

    pub fn request_shutdown<R: StoreRequest>(
        &self,
        generation: u64,
        request: R,
    ) -> Result<StoreEvent<R::Response>, StoreSubmitError> {
        self.request_inner(generation, request, true)
    }

    fn request_inner<R: StoreRequest>(
        &self,
        generation: u64,
        request: R,
        allow_shutdown: bool,
    ) -> Result<StoreEvent<R::Response>, StoreSubmitError> {
        let request_id = self.next_request_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = mpsc::sync_channel(1);
        let message = WorkerMessage::execute(request, request_id, generation, move |event| {
            let _ = sender.send(event);
        });
        {
            let _gate = self
                .submission_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if !allow_shutdown && !self.accepting.load(Ordering::Acquire) {
                return Err(StoreSubmitError::ShuttingDown);
            }
            self.sender
                .send(message)
                .map_err(|_| StoreSubmitError::Disconnected)?;
        }
        receiver.recv().map_err(|_| StoreSubmitError::Disconnected)
    }
}

pub enum StoreClientError {
    Submit(StoreSubmitError),
    Operation(StoreOperationError),
}

impl fmt::Debug for StoreClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StoreClientError")
            .field("category", &self.category())
            .field("message", &"<redacted>")
            .finish()
    }
}

impl StoreClientError {
    pub fn category(&self) -> &'static str {
        match self {
            Self::Submit(StoreSubmitError::QueueFull) => "queue_full",
            Self::Submit(StoreSubmitError::Disconnected) => "unavailable",
            Self::Submit(StoreSubmitError::ShuttingDown) => "shutting_down",
            Self::Operation(error) => error.category(),
        }
    }
}

impl fmt::Display for StoreClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Submit(error) => error.fmt(formatter),
            Self::Operation(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for StoreClientError {}

#[derive(Clone)]
pub struct StoreRuntime {
    ui_client: StoreUiClient,
    blocking_client: StoreBlockingClient,
}

impl StoreRuntime {
    pub fn spawn(config: StoreConfig) -> Result<Self, std::io::Error> {
        Self::spawn_input(StoreInput::Config(config))
    }

    pub fn spawn_opened(store: ConnectionStore) -> Result<Self, std::io::Error> {
        Self::spawn_input(StoreInput::Opened(store))
    }

    fn spawn_input(input: StoreInput) -> Result<Self, std::io::Error> {
        let (sender, receiver) = mpsc::sync_channel(STORE_QUEUE_CAPACITY);
        let next_request_id = Arc::new(AtomicU64::new(1));
        let accepting = Arc::new(AtomicBool::new(true));
        let submission_gate = Arc::new(Mutex::new(()));
        let worker_accepting = accepting.clone();
        let credential_generation = Arc::new(AtomicU64::new(0));
        let worker_credential_generation = credential_generation.clone();
        std::thread::Builder::new()
            .name("riftterm-store".to_string())
            .spawn(move || {
                store_worker(
                    input,
                    receiver,
                    worker_accepting,
                    worker_credential_generation,
                )
            })?;
        Ok(Self {
            ui_client: StoreUiClient {
                sender: sender.clone(),
                next_request_id: next_request_id.clone(),
                accepting: accepting.clone(),
                submission_gate: submission_gate.clone(),
            },
            blocking_client: StoreBlockingClient {
                credential_generation,
                sender: sender.clone(),
                next_request_id,
                accepting,
                submission_gate,
            },
        })
    }

    /// Acknowledges only after the database handle has been dropped.
    /// Call from a blocking worker after the application's flush barriers.
    pub fn close_blocking(&self) -> Result<(), StoreSubmitError> {
        self.begin_shutdown();
        let (acknowledged, receiver) = mpsc::channel();
        self.ui_client
            .sender
            .send(WorkerMessage::Close { acknowledged })
            .map_err(|_| StoreSubmitError::Disconnected)?;
        receiver.recv().map_err(|_| StoreSubmitError::Disconnected)
    }

    pub fn ui_client(&self) -> StoreUiClient {
        self.ui_client.clone()
    }

    pub fn blocking_client(&self) -> StoreBlockingClient {
        self.blocking_client.clone()
    }

    /// Schedule after the first successful bootstrap. Duplicate callers share
    /// the same deferred attempt and result; this never changes flush failures.
    pub fn schedule_local_storage_maintenance(
        &self,
    ) -> Result<StoreTask<LocalStorageMaintenanceResult>, StoreSubmitError> {
        let client = &self.ui_client;
        let _gate = client
            .submission_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !client.accepting.load(Ordering::Acquire) {
            return Err(StoreSubmitError::ShuttingDown);
        }
        let request_id = client.next_request_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        match client.sender.try_send(WorkerMessage::ScheduleMaintenance {
            requested_at: Instant::now(),
            waiter: MaintenanceWaiter { request_id, sender },
        }) {
            Ok(()) => Ok(StoreTask {
                request_id,
                receiver,
            }),
            Err(mpsc::TrySendError::Full(_)) => Err(StoreSubmitError::QueueFull),
            Err(mpsc::TrySendError::Disconnected(_)) => Err(StoreSubmitError::Disconnected),
        }
    }

    pub fn begin_shutdown(&self) {
        let _gate = self
            .ui_client
            .submission_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.ui_client.accepting.store(false, Ordering::Release);
    }

    pub fn resume_after_failed_shutdown(&self) {
        let _gate = self
            .ui_client
            .submission_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.ui_client.accepting.store(true, Ordering::Release);
    }
}

enum StoreInput {
    Config(StoreConfig),
    Opened(ConnectionStore),
}

fn store_worker(
    input: StoreInput,
    receiver: mpsc::Receiver<WorkerMessage>,
    accepting: Arc<AtomicBool>,
    credential_generation: Arc<AtomicU64>,
) {
    let mut store = match input {
        StoreInput::Config(config) => ConnectionStore::open_with_portable_key_path(
            config.config_dir,
            config.portable_key_path,
        )
        .map_err(StoreOperationError::from),
        StoreInput::Opened(store) => Ok(store),
    };
    if let Ok(database) = store.as_mut() {
        credential_generation.store(
            database.credential_generation.load(Ordering::Acquire),
            Ordering::Release,
        );
        database.credential_generation = credential_generation;
    }
    let mut barrier_failures = BarrierFailures::new();
    let mut maintenance = MaintenanceSchedule::new(Instant::now());
    let mut waiters = Vec::new();
    let mut maintenance_result = None;
    loop {
        if !accepting.load(Ordering::Acquire) && maintenance.deadline().is_some() {
            maintenance.finish();
            let outcome = Err(StoreOperationError::unavailable(
                "storage maintenance cancelled during shutdown",
            ));
            complete_maintenance_waiters(&mut waiters, &outcome);
            maintenance_result = Some(outcome);
        }
        let message = if let Some(deadline) = maintenance.deadline() {
            match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(message) => message,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    // Check admission and queued work again before entering the
                    // non-preemptible compaction. Never acquire the submission
                    // gate here: a full queue may hold it while waiting for us.
                    if !accepting.load(Ordering::Acquire) {
                        continue;
                    }
                    match receiver.try_recv() {
                        Ok(message) => message,
                        Err(mpsc::TryRecvError::Disconnected) => break,
                        Err(mpsc::TryRecvError::Empty) => {
                            maintenance.finish();
                            let outcome = catch_unwind(AssertUnwindSafe(|| match store.as_mut() {
                                Ok(database) => database
                                    .maintain_local_storage()
                                    .map_err(StoreOperationError::from),
                                Err(error) => Err(error.clone()),
                            }))
                            .unwrap_or_else(|_| {
                                Err(StoreOperationError::unavailable(
                                    "storage maintenance panicked",
                                ))
                            });
                            complete_maintenance_waiters(&mut waiters, &outcome);
                            maintenance_result = Some(outcome);
                            continue;
                        }
                    }
                }
            }
        } else {
            let Ok(message) = receiver.recv() else { break };
            message
        };
        let ordinary_request = matches!(message, WorkerMessage::Execute { .. });
        match message {
            WorkerMessage::Close { acknowledged } => {
                drop(store);
                let _ = acknowledged.send(());
                break;
            }
            WorkerMessage::ScheduleMaintenance {
                requested_at,
                waiter,
            } => {
                if let Some(outcome) = &maintenance_result {
                    send_maintenance_result(waiter, outcome);
                } else if !accepting.load(Ordering::Acquire) {
                    let outcome = Err(StoreOperationError::unavailable(
                        "storage maintenance cancelled during shutdown",
                    ));
                    send_maintenance_result(waiter, &outcome);
                    complete_maintenance_waiters(&mut waiters, &outcome);
                    maintenance.finish();
                    maintenance_result = Some(outcome);
                } else {
                    maintenance.request(requested_at);
                    waiters.push(waiter);
                }
            }
            WorkerMessage::Execute {
                domain: StoreDomain::Barrier,
                job,
            } => {
                let aggregate = aggregate_barrier_failures(&barrier_failures);
                if let Some(error) = aggregate.as_ref() {
                    job(Err(error));
                } else {
                    match store.as_mut() {
                        Ok(database) => job(Ok(database)),
                        Err(error) => job(Err(&*error)),
                    };
                }
            }
            WorkerMessage::Execute { domain, job } => {
                let failure = match store.as_mut() {
                    Ok(database) => job(Ok(database)),
                    Err(error) => job(Err(&*error)),
                };
                match failure {
                    BarrierEffect::Ignore => {}
                    BarrierEffect::Success => {
                        clear_resolved_barrier_failures(&mut barrier_failures, domain)
                    }
                    BarrierEffect::Failure(category) => {
                        let count = barrier_failures.entry((domain, category)).or_default();
                        *count = count.saturating_add(1);
                    }
                }
            }
        }
        // Scheduling messages do not represent storage activity.
        // A duplicate cannot change the original startup deadline.
        // Barrier requests do count: shutdown's final writes must run first.
        if ordinary_request {
            maintenance.request_completed(Instant::now());
        }
    }
}

fn send_maintenance_result(
    waiter: MaintenanceWaiter,
    outcome: &Result<LocalStorageMaintenanceResult, StoreOperationError>,
) {
    let _ = waiter.sender.send(StoreEvent {
        request_id: waiter.request_id,
        domain: StoreDomain::Backups,
        generation: 0,
        outcome: outcome.clone(),
    });
}

fn complete_maintenance_waiters(
    waiters: &mut Vec<MaintenanceWaiter>,
    outcome: &Result<LocalStorageMaintenanceResult, StoreOperationError>,
) {
    for waiter in waiters.drain(..) {
        send_maintenance_result(waiter, outcome);
    }
}

// A persistent failure can repeat indefinitely. Keep only the count for
// each known domain/category pair, never the underlying user-facing messages.
type BarrierFailures = HashMap<(StoreDomain, &'static str), usize>;

fn clear_resolved_barrier_failures(failures: &mut BarrierFailures, successful_domain: StoreDomain) {
    failures.retain(|(failed_domain, _), _| {
        if *failed_domain == successful_domain {
            return false;
        }
        if successful_domain == StoreDomain::Shutdown {
            return !matches!(
                failed_domain,
                StoreDomain::Settings
                    | StoreDomain::Ai
                    | StoreDomain::Sessions
                    | StoreDomain::Terminal
            );
        }
        true
    });
}

fn aggregate_barrier_failures(failures: &BarrierFailures) -> Option<StoreOperationError> {
    if failures.is_empty() {
        return None;
    }
    let mut categories = failures
        .keys()
        .map(|(domain, category)| format!("{domain:?}:{category}"))
        .collect::<Vec<_>>();
    categories.sort();
    Some(StoreOperationError {
        category: "barrier",
        local_replica_payload_limit: None,
        message: format!(
            "{} storage request(s) failed before the flush barrier ({})",
            failures
                .values()
                .copied()
                .fold(0usize, usize::saturating_add),
            categories.join(", ")
        ),
    })
}

#[derive(Clone)]
pub struct BootstrapSnapshot {
    pub notes_editor_preferences:
        riftterm_core::models::notes::editor_preferences::NotesEditorPreferences,
    pub database_path: PathBuf,
    pub connections: Vec<SavedConnection>,
    pub skipped_connections: usize,
    pub custom_icons: Vec<riftterm_core::models::sessions::ConnectionCustomIcon>,
    pub connection_groups: Vec<Group>,
    pub ssh_keys: Vec<SshKey>,
    pub otp_entries: Vec<OtpEntry>,
    pub saved_passwords: Vec<SavedPassword>,
    pub saved_credentials: Vec<SavedCredential>,
    pub tunnels: Vec<TunnelConfig>,
    pub tunnel_groups: Vec<TunnelGroup>,
    pub proxies: Vec<ProxyConfig>,
    pub proxy_groups: Vec<ProxyGroup>,
    pub quick_commands: Vec<QuickCommand>,
    pub quick_command_categories: Vec<QuickCommandCategory>,
    pub command_history: Vec<CommandHistoryEntry>,
    pub keyword_highlights: KeywordHighlightConfig,
    pub settings: AppSettingsSummary,
    pub default_session_settings: Option<serde_json::Value>,
    pub translation_settings: TranslationSettings,
    pub ai_settings: AiSettings,
    pub ai_session_count: usize,
    pub ai_message_count: usize,
    pub ai_audit_count: usize,
    pub open_tabs: Vec<riftterm_core::RestorableOpenTab>,
    pub workspace_restore: WorkspaceRestoreManifest,
    pub device_windows: DeviceWindowManifest,
}

#[derive(Debug, Clone, Copy)]
pub struct LoadMainWindowState;

impl StoreRequest for LoadMainWindowState {
    type Response = Option<MainWindowState>;

    fn domain(&self) -> StoreDomain {
        StoreDomain::WindowState
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        store.load_main_window_state()
    }
}

#[derive(Debug, Clone)]
pub struct SaveMainWindowState(pub MainWindowState);

impl StoreRequest for SaveMainWindowState {
    type Response = ();

    fn domain(&self) -> StoreDomain {
        StoreDomain::WindowState
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        store.save_main_window_state(&self.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LoadWorkspaceRestoreManifest;

#[derive(Debug, Clone, Copy)]
pub struct LoadWorkspaceStartupRestore;

impl StoreRequest for LoadWorkspaceStartupRestore {
    type Response = WorkspaceStartupRestore;

    fn domain(&self) -> StoreDomain {
        StoreDomain::Sessions
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        store.load_workspace_startup_restore()
    }
}

impl StoreRequest for LoadWorkspaceRestoreManifest {
    type Response = WorkspaceRestoreManifest;

    fn domain(&self) -> StoreDomain {
        StoreDomain::Sessions
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        store.load_workspace_restore_manifest()
    }
}

#[derive(Debug, Clone)]
pub struct SaveWorkspaceRestoreManifest(pub WorkspaceRestoreManifest);

impl StoreRequest for SaveWorkspaceRestoreManifest {
    type Response = ();

    fn domain(&self) -> StoreDomain {
        StoreDomain::Sessions
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        store.save_workspace_restore_manifest(&self.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LoadDeviceWindowManifest(pub WorkspaceId);

impl StoreRequest for LoadDeviceWindowManifest {
    type Response = DeviceWindowManifest;

    fn domain(&self) -> StoreDomain {
        StoreDomain::WindowState
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        store.load_device_window_manifest(self.0)
    }
}

#[derive(Debug, Clone)]
pub struct SaveDeviceWindowManifest(pub DeviceWindowManifest);

impl StoreRequest for SaveDeviceWindowManifest {
    type Response = ();

    fn domain(&self) -> StoreDomain {
        StoreDomain::WindowState
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        store.save_device_window_manifest(&self.0)
    }
}

pub struct LoadBootstrap;

impl LoadBootstrap {
    /// Read-only bootstrap load, also usable from jobs that only hold a shared
    /// store reference.
    pub fn load(self, store: &ConnectionStore) -> Result<BootstrapSnapshot, StorageError> {
        let (sessions, skipped_connections) = store.load_sessions_with_report()?;
        let quick_commands = store.load_quick_commands()?;
        let ai_history = store.load_ai_history()?;
        let workspace_restore = store.load_workspace_restore_manifest()?;
        let legacy_workspace_id = workspace_restore
            .most_recent()
            .map(|workspace| workspace.id)
            .unwrap_or_default();
        let device_windows = store.load_device_window_manifest(legacy_workspace_id)?;
        let open_tabs = workspace_restore
            .most_recent()
            .map(|workspace| workspace.sessions.open_tabs.clone())
            .unwrap_or_default();
        Ok(BootstrapSnapshot {
            // A damaged optional UI preference must not prevent database startup.
            // The original document remains untouched until a valid field update.
            notes_editor_preferences: store.load_notes_editor_preferences().unwrap_or_default(),
            database_path: store.db_path().to_path_buf(),
            connections: sessions.connections,
            skipped_connections: skipped_connections.len(),
            custom_icons: sessions.custom_icons,
            connection_groups: sessions.groups,
            ssh_keys: store.list_ssh_keys()?,
            otp_entries: store.list_otp_entries()?,
            saved_passwords: store.list_passwords()?,
            saved_credentials: store.list_credentials()?,
            tunnels: store.list_tunnels()?,
            tunnel_groups: store.list_tunnel_groups()?,
            proxies: store.list_proxies()?,
            proxy_groups: store.list_proxy_groups()?,
            quick_commands: quick_commands.commands,
            quick_command_categories: quick_commands.categories,
            command_history: store.list_command_history(64)?,
            keyword_highlights: store.load_keyword_highlights()?,
            settings: store.load_app_settings_summary()?,
            default_session_settings: store.load_default_session_settings()?,
            translation_settings: store.load_translation_settings()?,
            ai_settings: store.load_ai_settings()?,
            ai_session_count: ai_history.sessions.len(),
            ai_message_count: ai_history.messages.len(),
            ai_audit_count: store.list_ai_audit_logs(None)?.len(),
            open_tabs,
            workspace_restore,
            device_windows,
        })
    }
}

impl StoreRequest for LoadBootstrap {
    type Response = BootstrapSnapshot;

    fn domain(&self) -> StoreDomain {
        StoreDomain::Bootstrap
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        self.load(&*store)
    }
}

/// Bootstrap with a desktop-supplied system language for a fresh settings
/// document. An explicit stored `ui.language` always wins.
#[derive(Debug, Clone)]
pub struct LoadBootstrapWithLanguage(pub String);

impl LoadBootstrapWithLanguage {
    pub(crate) fn load(self, store: &ConnectionStore) -> Result<BootstrapSnapshot, StorageError> {
        // Language detection must never turn a read-only or full data directory
        // into a bootstrap failure. If the one-time write cannot be persisted,
        // keep the stored summary as-is and continue starting. The desktop can
        // still show the fallback language and the user can choose explicitly.
        let _ = store.ensure_ui_language(&self.0);
        LoadBootstrap.load(store)
    }
}

impl StoreRequest for LoadBootstrapWithLanguage {
    type Response = BootstrapSnapshot;

    fn domain(&self) -> StoreDomain {
        StoreDomain::Bootstrap
    }

    fn execute(self, store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        self.load(&*store)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FlushBarrier;

impl StoreRequest for FlushBarrier {
    type Response = ();

    fn domain(&self) -> StoreDomain {
        StoreDomain::Barrier
    }

    fn execute(self, _store: &mut ConnectionStore) -> Result<Self::Response, StorageError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FlushBarrier, LoadBootstrap, LoadMainWindowState, SaveMainWindowState, StoreClientError,
        StoreConfig, StoreDomain, StoreExclusiveFnRequest, StoreOperationError, StoreRuntime,
        store_request,
    };
    use futures::FutureExt as _;
    use riftterm_core::{MainWindowBounds, MainWindowState};
    use std::time::Instant;

    fn temp_dir(label: &str) -> riftterm_core::test_support::TestTempDir {
        riftterm_core::test_support::TestTempDir::new(&format!("riftterm-store-runtime-{label}"))
    }

    #[test]
    fn panicking_mutations_fail_their_barrier_until_a_successful_retry() {
        let config_dir = temp_dir("request-panic");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .unwrap();
        let client = runtime.blocking_client();
        for asynchronous in [true, false] {
            let request = super::store_mutation(
                StoreDomain::Settings,
                |_| -> Result<(), crate::StorageError> { panic!("private fixture") },
            );
            let event = if asynchronous {
                futures::executor::block_on(runtime.ui_client().try_submit(42, request).unwrap())
            } else {
                client.request(42, request).unwrap()
            };
            assert_eq!(event.domain, StoreDomain::Settings);
            assert_eq!(event.generation, 42);
            let error = event.outcome.unwrap_err();
            assert_eq!(error.category(), "unavailable");
            assert!(!error.user_message().contains("private fixture"));
        }
        let error = client
            .request(0, FlushBarrier)
            .unwrap()
            .outcome
            .unwrap_err();
        assert_eq!(error.category(), "barrier");
        assert_eq!(
            error.user_message(),
            "2 storage request(s) failed before the flush barrier (Settings:unavailable)"
        );
        client
            .request_mutation_fn(StoreDomain::Settings, |_| Ok(()))
            .unwrap();
        client.request(0, FlushBarrier).unwrap().outcome.unwrap();
    }

    #[test]
    fn panicking_maintenance_and_barrier_requests_do_not_poison_later_flushes() {
        let dir = temp_dir("maintenance-panic");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: dir.path().into(),
            portable_key_path: None,
        })
        .unwrap();
        let client = runtime.blocking_client();
        let maintenance = client
            .request_exclusive_fn(
                StoreDomain::Backups,
                |_| -> Result<(), crate::StorageError> { panic!("maintenance") },
            )
            .unwrap_err();
        assert_eq!(maintenance.category(), "unavailable");
        let barrier = client
            .request_fn(
                StoreDomain::Barrier,
                |_| -> Result<(), crate::StorageError> { panic!("barrier") },
            )
            .unwrap_err();
        assert_eq!(barrier.category(), "unavailable");
        client.request(0, FlushBarrier).unwrap().outcome.unwrap();
    }

    fn fixture_outcome(success: bool) -> Result<(), crate::StorageError> {
        if success {
            Ok(())
        } else {
            Err(crate::StorageError::InvalidData(
                "synthetic private fixture".into(),
            ))
        }
    }

    #[test]
    fn replica_payload_limit_remains_typed_across_the_worker_boundary() {
        let dir = temp_dir("replica-limit-error");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: dir.path().into(),
            portable_key_path: None,
        })
        .unwrap();
        let error = runtime
            .blocking_client()
            .request_fn(
                StoreDomain::Backups,
                |_| -> Result<(), crate::StorageError> {
                    Err(crate::StorageError::PortableSnapshot(
                        riftterm_core::PortableSnapshotError::LocalReplicaPayloadTooLarge {
                            limit_bytes: 42,
                        },
                    ))
                },
            )
            .unwrap_err();
        let StoreClientError::Operation(error) = error else {
            panic!("expected operation error")
        };
        assert_eq!(error.category(), "replica_payload_too_large");
        assert_eq!(error.local_replica_payload_limit(), Some(42));
        assert_eq!(
            error.user_message(),
            "portable snapshot error: local replica payload exceeds the 42-byte limit"
        );
    }

    fn fixture_request(
        runtime: &StoreRuntime,
        asynchronous: bool,
        silent: bool,
        domain: StoreDomain,
        success: bool,
    ) -> bool {
        if silent {
            let request = StoreExclusiveFnRequest {
                domain,
                operation: move |_: &mut crate::ConnectionStore| fixture_outcome(success),
                response: std::marker::PhantomData,
            };
            if asynchronous {
                futures::executor::block_on(runtime.ui_client().try_submit(0, request).unwrap())
                    .outcome
                    .is_ok()
            } else {
                runtime
                    .blocking_client()
                    .request(0, request)
                    .unwrap()
                    .outcome
                    .is_ok()
            }
        } else {
            let request = store_request(domain, move |_| fixture_outcome(success));
            if asynchronous {
                futures::executor::block_on(runtime.ui_client().try_submit(0, request).unwrap())
                    .outcome
                    .is_ok()
            } else {
                runtime
                    .blocking_client()
                    .request(0, request)
                    .unwrap()
                    .outcome
                    .is_ok()
            }
        }
    }

    #[test]
    fn silent_maintenance_neither_adds_nor_resolves_barrier_failures_in_both_clients() {
        for asynchronous in [false, true] {
            for maintenance_success in [false, true] {
                for prior_failure in [false, true] {
                    let dir = temp_dir("silent-maintenance");
                    let runtime = StoreRuntime::spawn(StoreConfig {
                        config_dir: dir.path().into(),
                        portable_key_path: None,
                    })
                    .unwrap();
                    let client = runtime.blocking_client();
                    if prior_failure {
                        assert!(!fixture_request(
                            &runtime,
                            asynchronous,
                            false,
                            StoreDomain::Backups,
                            false
                        ));
                    }
                    assert_eq!(
                        fixture_request(
                            &runtime,
                            asynchronous,
                            true,
                            StoreDomain::Backups,
                            maintenance_success
                        ),
                        maintenance_success
                    );
                    assert_eq!(
                        client.request(0, FlushBarrier).unwrap().outcome.is_err(),
                        prior_failure
                    );
                    assert!(fixture_request(
                        &runtime,
                        asynchronous,
                        true,
                        StoreDomain::Settings,
                        true
                    ));
                    assert_eq!(
                        client.request(0, FlushBarrier).unwrap().outcome.is_err(),
                        prior_failure
                    );
                    assert!(fixture_request(
                        &runtime,
                        asynchronous,
                        false,
                        StoreDomain::Settings,
                        true
                    ));
                    assert_eq!(
                        client.request(0, FlushBarrier).unwrap().outcome.is_err(),
                        prior_failure
                    );
                    assert!(fixture_request(
                        &runtime,
                        asynchronous,
                        false,
                        StoreDomain::Backups,
                        true
                    ));
                    assert!(client.request(0, FlushBarrier).unwrap().outcome.is_ok());
                }
            }
        }
    }

    #[test]
    fn pending_maintenance_allows_bootstrap_and_requests_and_is_cancelled_before_shutdown_barrier()
    {
        let dir = temp_dir("maintenance-shutdown");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: dir.path().into(),
            portable_key_path: None,
        })
        .unwrap();
        let client = runtime.blocking_client();
        client.request(0, LoadBootstrap).unwrap().outcome.unwrap();
        let mut first = runtime.schedule_local_storage_maintenance().unwrap();
        let mut duplicate = runtime.schedule_local_storage_maintenance().unwrap();
        client
            .request_fn(StoreDomain::Connections, |_| Ok(()))
            .unwrap();
        assert!((&mut first).now_or_never().is_none());
        assert!((&mut duplicate).now_or_never().is_none());
        runtime.begin_shutdown();
        client
            .request_shutdown(0, FlushBarrier)
            .unwrap()
            .outcome
            .unwrap();
        let first_error = futures::executor::block_on(first).outcome.unwrap_err();
        let duplicate_error = futures::executor::block_on(duplicate).outcome.unwrap_err();
        assert!(first_error == duplicate_error);
        assert!(runtime.schedule_local_storage_maintenance().is_err());
        runtime.resume_after_failed_shutdown();
        let cached =
            futures::executor::block_on(runtime.schedule_local_storage_maintenance().unwrap())
                .outcome
                .unwrap_err();
        assert!(cached == first_error);
        client.request(0, FlushBarrier).unwrap().outcome.unwrap();
    }

    #[test]
    #[ignore = "manual integration check of the real thirty-second startup delay"]
    fn deferred_maintenance_executes_once_and_duplicate_windows_receive_the_cached_result() {
        let dir = temp_dir("maintenance-completion");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: dir.path().into(),
            portable_key_path: None,
        })
        .unwrap();
        runtime
            .blocking_client()
            .request(0, LoadBootstrap)
            .unwrap()
            .outcome
            .unwrap();
        let started = Instant::now();
        let first = runtime.schedule_local_storage_maintenance().unwrap();
        let second = runtime.schedule_local_storage_maintenance().unwrap();
        let result = futures::executor::block_on(first).outcome.unwrap();
        assert!(started.elapsed() >= std::time::Duration::from_secs(30));
        assert_eq!(futures::executor::block_on(second).outcome.unwrap(), result);
        assert_eq!(
            futures::executor::block_on(runtime.schedule_local_storage_maintenance().unwrap())
                .outcome
                .unwrap(),
            result
        );
    }

    #[test]
    fn bootstrap_and_barrier_run_on_the_store_worker() {
        let config_dir = temp_dir("bootstrap");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .expect("spawn runtime");
        let client = runtime.blocking_client();
        let bootstrap = client
            .request(0, LoadBootstrap)
            .expect("receive bootstrap")
            .outcome
            .expect("load bootstrap");
        assert!(bootstrap.connections.is_empty());
        client
            .request(0, FlushBarrier)
            .expect("receive barrier")
            .outcome
            .expect("flush barrier");
        drop(runtime);
        std::fs::remove_dir_all(config_dir).ok();
    }

    #[test]
    fn request_ids_are_monotonic_across_clients() {
        let config_dir = temp_dir("request-ids");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .expect("spawn runtime");
        let first = runtime
            .blocking_client()
            .request(0, FlushBarrier)
            .expect("first request");
        let second = runtime
            .blocking_client()
            .request(0, FlushBarrier)
            .expect("second request");
        assert!(second.request_id > first.request_id);
        drop(runtime);
        std::fs::remove_dir_all(config_dir).ok();
    }

    #[test]
    fn credential_generation_tracks_vault_writes_but_not_hotp_consumption() {
        use riftterm_core::models::credentials::{OtpEntry, SavedCredential, SavedPassword};
        use serde_json::json;

        let dir = temp_dir("credential-generation");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: dir.path().into(),
            portable_key_path: None,
        })
        .unwrap();
        let client = runtime.blocking_client();
        client.request(0, FlushBarrier).unwrap();
        let initial = client.credential_generation();
        client
            .request_mutation_fn(StoreDomain::Security, |store| {
                store.save_otp_entry(
                    serde_json::from_value::<OtpEntry>(json!({
                        "id": "otp", "name": "Fixture", "otp_type": "hotp",
                        "secret": "JBSWY3DPEHPK3PXP"
                    }))
                    .unwrap(),
                )?;
                store.increment_otp_counter("otp")
            })
            .unwrap();
        assert_eq!(client.credential_generation(), initial);
        client
            .request_mutation_fn(StoreDomain::Security, |store| {
                store.save_password(
                    serde_json::from_value::<SavedPassword>(json!({
                        "id": "account", "name": "Fixture", "username": "alice",
                        "password": "fixture"
                    }))
                    .unwrap(),
                )
            })
            .unwrap();
        assert!(client.credential_generation() > initial);
        let saved = client.credential_generation();
        let pending = runtime
            .ui_client()
            .try_submit(
                0,
                store_request(StoreDomain::Security, |store| {
                    store.save_credential(
                        serde_json::from_value::<SavedCredential>(json!({
                            "id": "credential", "name": "Fixture", "username": "",
                            "auth_source": "account", "account_id": "account"
                        }))
                        .unwrap(),
                    )
                }),
            )
            .unwrap();
        futures::executor::block_on(pending).outcome.unwrap();
        assert!(client.credential_generation() > saved);
        let saved = client.credential_generation();
        client
            .request_mutation_fn(StoreDomain::Security, |store| {
                store.delete_password("account")
            })
            .unwrap();
        assert!(client.credential_generation() > saved);
        let saved = client.credential_generation();
        client
            .request_mutation_fn(StoreDomain::Security, |store| {
                store.delete_credential("credential")
            })
            .unwrap();
        assert!(client.credential_generation() > saved);
    }

    #[test]
    fn blocking_client_error_debug_redacts_operation_details() {
        let error = StoreClientError::Operation(StoreOperationError {
            category: "storage",
            message: "secret-token-value".to_string(),
            local_replica_payload_limit: None,
        });

        let debug = format!("{error:?}");
        assert!(debug.contains("storage"));
        assert!(debug.contains("<redacted>"));
        assert!(!debug.contains("secret-token-value"));
        assert_eq!(error.category(), "storage");
    }

    #[test]
    fn request_fn_returns_typed_operation_failures() {
        let config_dir = temp_dir("request-fn");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .expect("spawn runtime");

        let error = runtime
            .blocking_client()
            .request_fn(
                StoreDomain::Settings,
                |_| -> Result<(), crate::StorageError> {
                    Err(crate::StorageError::InvalidData(
                        "invalid settings".to_string(),
                    ))
                },
            )
            .expect_err("operation should fail");
        assert_eq!(error.category(), "invalid_data");

        drop(runtime);
        std::fs::remove_dir_all(config_dir).ok();
    }

    #[test]
    fn concurrent_ai_history_appends_preserve_every_session_and_message() {
        let config_dir = temp_dir("ai-concurrent-history");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .expect("spawn runtime");
        let client = runtime.blocking_client();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));

        std::thread::scope(|scope| {
            let tasks = (0..8)
                .map(|index| {
                    let client = client.clone();
                    let barrier = barrier.clone();
                    scope.spawn(move || {
                        let session_id = format!("parallel-{index}");
                        barrier.wait();
                        client
                            .request_fn(StoreDomain::Ai, move |store| {
                                store.append_ai_user_message(
                                    &session_id,
                                    None,
                                    format!("prompt {index}"),
                                )
                            })
                            .expect("append AI message");
                    })
                })
                .collect::<Vec<_>>();
            for task in tasks {
                task.join().expect("AI writer thread");
            }
        });

        let history = client
            .request_fn(StoreDomain::Ai, |store| store.load_ai_history())
            .expect("load AI history");
        assert_eq!(history.sessions.len(), 8);
        assert_eq!(history.messages.len(), 8);
    }

    #[test]
    fn flush_barrier_retains_failures_until_the_domain_succeeds() {
        let config_dir = temp_dir("barrier-failure");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .expect("spawn runtime");
        let client = runtime.blocking_client();

        let failed = client
            .request_fn(
                StoreDomain::Settings,
                |_| -> Result<(), crate::StorageError> {
                    Err(crate::StorageError::InvalidData(
                        "secret-bearing invalid payload".to_string(),
                    ))
                },
            )
            .expect_err("operation should fail");
        assert_eq!(failed.category(), "invalid_data");

        let barrier_error = client
            .request(0, FlushBarrier)
            .expect("receive failed barrier")
            .outcome
            .expect_err("barrier should aggregate the prior failure");
        assert_eq!(barrier_error.category(), "barrier");
        assert!(
            barrier_error
                .user_message()
                .contains("Settings:invalid_data")
        );
        assert!(
            !barrier_error
                .user_message()
                .contains("secret-bearing invalid payload")
        );

        let retry_error = client
            .request(0, FlushBarrier)
            .expect("receive retry barrier")
            .outcome
            .expect_err("an empty retry must not discard the prior failure");
        assert_eq!(retry_error.category(), "barrier");

        client
            .request_fn(StoreDomain::Settings, |_| Ok(()))
            .expect("retry the failed settings domain");
        client
            .request(0, FlushBarrier)
            .expect("receive resolved barrier")
            .outcome
            .expect("a successful domain retry should resolve its failure");

        drop(runtime);
        std::fs::remove_dir_all(config_dir).ok();
    }

    #[test]
    fn close_acknowledges_only_after_releasing_the_transferred_database() {
        let config_dir = temp_dir("shutdown-releases-database");
        let store = crate::ConnectionStore::open(config_dir.path()).unwrap();
        let runtime = StoreRuntime::spawn_opened(store).unwrap();
        let client = runtime.blocking_client();
        client.request(0, FlushBarrier).unwrap().outcome.unwrap();
        assert!(crate::ConnectionStore::open_existing(config_dir.path()).is_err());
        runtime.close_blocking().unwrap();
        assert!(crate::ConnectionStore::open_existing(config_dir.path()).is_ok());
        assert!(matches!(
            client.request(0, FlushBarrier),
            Err(super::StoreSubmitError::ShuttingDown)
        ));
    }

    #[test]
    fn shutdown_rejects_normal_clients_but_accepts_the_final_barrier() {
        let config_dir = temp_dir("shutdown-rejection");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .expect("spawn runtime");
        let ui = runtime.ui_client();
        let blocking = runtime.blocking_client();

        runtime.begin_shutdown();

        assert!(matches!(
            ui.try_submit(0, FlushBarrier),
            Err(super::StoreSubmitError::ShuttingDown)
        ));
        assert!(matches!(
            blocking.request(0, FlushBarrier),
            Err(super::StoreSubmitError::ShuttingDown)
        ));
        futures::executor::block_on(
            ui.try_submit_shutdown(0, FlushBarrier)
                .expect("final barrier"),
        )
        .outcome
        .expect("final barrier should run");

        runtime.resume_after_failed_shutdown();
        futures::executor::block_on(ui.try_submit(0, FlushBarrier).expect("resumed barrier"))
            .outcome
            .expect("normal submissions should resume after a failed shutdown");

        drop(runtime);
        std::fs::remove_dir_all(config_dir).ok();
    }

    #[test]
    fn shutdown_window_state_write_completes_before_the_barrier() {
        let config_dir = temp_dir("window-state-shutdown");
        let runtime = StoreRuntime::spawn(StoreConfig {
            config_dir: config_dir.path().to_path_buf(),
            portable_key_path: None,
        })
        .expect("spawn runtime");
        let ui = runtime.ui_client();
        let state = MainWindowState::new(
            None,
            MainWindowBounds {
                x: 40,
                y: 60,
                width: 1280,
                height: 800,
            },
            true,
        );

        runtime.begin_shutdown();
        drop(
            ui.try_submit_shutdown(1, SaveMainWindowState(state.clone()))
                .expect("submit state"),
        );
        futures::executor::block_on(
            ui.try_submit_shutdown(2, FlushBarrier)
                .expect("submit barrier"),
        )
        .outcome
        .expect("barrier after state");
        runtime.resume_after_failed_shutdown();
        let loaded = futures::executor::block_on(
            ui.try_submit(3, LoadMainWindowState)
                .expect("submit state load"),
        )
        .outcome
        .expect("load state");

        assert_eq!(loaded, Some(state));
        drop(runtime);
        std::fs::remove_dir_all(config_dir).ok();
    }
}

//! Compatibility facade; execution is owned by riftterm-executor.

pub use riftterm_executor::blocking::{
    BlockingJobScheduler, CancellationToken, JobCancellationHandle, JobExecutionError, JobFailure,
    JobHandle, JobOutcome, JobRejected, JobTask, SchedulerMetrics, SchedulerStartError,
};

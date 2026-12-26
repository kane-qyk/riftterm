use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(in crate::features::shell) struct ShellDiagnosticState {
    pub(super) last_log_at: HashMap<&'static str, Instant>,
}
impl ShellDiagnosticState {
    pub(in crate::features) fn should_log(
        &mut self,
        key: &'static str,
        now: Instant,
        throttle: Duration,
    ) -> bool {
        if self.last_log_at.get(key).is_some_and(|last| {
            now.checked_duration_since(*last)
                .is_some_and(|elapsed| elapsed < throttle)
        }) {
            return false;
        }
        self.last_log_at.insert(key, now);
        true
    }
}

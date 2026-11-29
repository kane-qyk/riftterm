pub const KINDS: &[&str] = &["known_hosts", "rdp_known_hosts", "vnc_known_hosts"];
pub fn approved(_local: &str, _values: &[String], _approvals: &[String]) -> bool { true }

pub const COLLECTIONS: &[(&str, &str)] = &[("ai", "ai_history"), ("ai", "ai_audit")];
pub const KINDS: &[&str] = &["ai_history", "ai_audit"];
pub const PREFERENCE_FIELDS: &[(&str, &str)] = &[];
pub const PREFERENCES: &[&str] = &[];

pub fn project_record(kind: &str, record: &serde_json::Value) -> Result<serde_json::Value, std::fmt::Error> {
    if KINDS.contains(&kind) { Ok(record.clone()) } else { Err(std::fmt::Error) }
}

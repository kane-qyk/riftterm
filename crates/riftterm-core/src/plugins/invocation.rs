//! Minimal invocation types for plugin actions.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Action input parameters.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActionInput {
    #[serde(default)]
    pub parameters: HashMap<String, ParameterValue>,
}

/// Action result types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ActionResult {
    Command {
        command: String,
        args: Vec<String>,
        stdout: bool,
        stderr: bool,
    },
    Text(String),
    Error(String),
}

/// Parameter value types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ParameterValue {
    String(String),
    Number(f64),
    Bool(bool),
    Null,
}

/// Validate an action result.
pub fn validate_result(
    result: &Option<String>,
    expected: &ActionResult,
) -> Result<(), String> {
    match result {
        Some(s) => match expected {
            ActionResult::Text(exp) if s == exp.as_str() => Ok(()),
            _ => Err(format!("result mismatch: {s:?} vs {expected:?}")),
        },
        None => Err(format!("expected result, got None ({expected:?})")),
    }
}

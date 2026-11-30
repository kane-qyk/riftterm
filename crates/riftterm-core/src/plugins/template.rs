//! Minimal template expansion.

use super::invocation::ActionInput;
use super::manifest::PluginAction;
use super::ErrorCode;

/// Expand template strings in a command.
pub fn expand(
    action: &PluginAction,
    template: &str,
    input: &ActionInput,
) -> Result<super::ActionResult, ErrorCode> {
    let mut result = template.to_string();
    for (key, value) in &input.parameters {
        let placeholder = format!("${{{}}}", key);
        let replacement = match value {
            super::invocation::ParameterValue::String(s) => s.clone(),
            super::invocation::ParameterValue::Number(n) => n.to_string(),
            super::invocation::ParameterValue::Bool(b) => b.to_string(),
            super::invocation::ParameterValue::Null => "null".into(),
        };
        result = result.replace(&placeholder, &replacement);
    }

    if result.contains("${") {
        return Err(ErrorCode::Invalid);
    }

    Ok(super::ActionResult::Command {
        command: result,
        args: action.arguments.clone(),
        stdout: true,
        stderr: true,
    })
}

/// Validate a template string.
pub fn validate_template(_action: &PluginAction, template: &str) -> Result<(), ErrorCode> {
    if template.is_empty() {
        return Err(ErrorCode::Invalid);
    }
    if template.contains("${") && !template.contains("}") {
        return Err(ErrorCode::Invalid);
    }
    Ok(())
}

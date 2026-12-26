//! `rmcp` tool handlers for the headless MCP surface.
//!
//! Each area has its tools and what they need: [`library`], [`develop`], [`imports`], and [`settings`]
//! with the audit log. A tool in a new area also has to be added to [`LumenarkMcp::tool_router`].
//! [`crate::server`] has what all tools share, such as writing with an audit entry.

use lumenark_catalog::bounded_audit_text;
use rmcp::ErrorData;
use rmcp::handler::server::router::tool::ToolRouter;
use serde_json::Value;

use crate::server::{AUDIT_COLLECTION_FIELD_CHARS, AUDIT_RAW_FIELD_CHARS, LumenarkMcp, invalid};

mod develop;
mod imports;
mod library;
mod settings;
#[cfg(test)]
mod tests;

impl LumenarkMcp {
    /// All tools that clients can call.
    pub(crate) fn tool_router() -> ToolRouter<Self> {
        Self::library_tools()
            + Self::develop_tools()
            + Self::imports_tools()
            + Self::settings_tools()
    }
}

/// Serde ignores unknown struct fields by default. Compare the input with the
/// normalized value recursively so a typo is an error rather than a no-op.
fn ensure_known_keys(current: &Value, patch: &Value, path: &str) -> Result<(), ErrorData> {
    match (current, patch) {
        (Value::Object(current), Value::Object(patch)) => {
            for (key, value) in patch {
                let Some(existing) = current.get(key) else {
                    return Err(invalid(format!("unknown field '{path}.{key}'")));
                };
                ensure_known_keys(existing, value, &format!("{path}.{key}"))?;
            }
        }
        (Value::Array(current), Value::Array(patch)) => {
            for (index, (existing, value)) in current.iter().zip(patch).enumerate() {
                ensure_known_keys(existing, value, &format!("{path}[{index}]"))?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn raw_audit_field(value: String) -> String {
    bounded_audit_text(&value, AUDIT_RAW_FIELD_CHARS)
}

fn collection_audit_field(value: String) -> String {
    bounded_audit_text(&value, AUDIT_COLLECTION_FIELD_CHARS)
}

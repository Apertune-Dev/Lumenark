//! `rmcp` tool handlers for the headless MCP surface.
//!
//! Each area has its tools and what they need: [`library`], [`develop`], [`ai`], [`imports`], and [`settings`]
//! with the audit log. A tool in a new area also has to be added to [`LumenarkMcp::tool_router`].
//! [`crate::server`] has what all tools share, such as writing with an audit entry.

use lumenark_catalog::{AuditOutcome, Catalog, bounded_audit_text};
use lumenark_core::ImageId;
use lumenark_services::ServiceError;
use rmcp::ErrorData;
use rmcp::handler::server::router::tool::ToolRouter;
use serde_json::Value;

use crate::dto::{ApplyPresetResponse, ImageEditResult};
use crate::server::{
    AUDIT_COLLECTION_FIELD_CHARS, AUDIT_RAW_FIELD_CHARS, LumenarkMcp, McpState, WriteSuccess,
    invalid, track_service,
};

mod ai;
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
            + Self::ai_tools()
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

/// Change the edits of each photo. A photo that fails does not stop the others.
///
/// `change` returns whether the edits and whether the catalog changed. `note` is added to the audit detail.
fn edit_each(
    state: &mut McpState,
    ids: &[ImageId],
    note: &str,
    change: impl Fn(&Catalog, ImageId) -> Result<(bool, bool), ServiceError>,
) -> WriteSuccess<ApplyPresetResponse> {
    let mut results = Vec::with_capacity(ids.len());
    let mut failures = 0;
    for id in ids {
        let result = change(&state.catalog, *id);
        let result = track_service(state, result, |(_, catalog_changed)| *catalog_changed);
        let error = result.as_ref().err().map(|error| error.message.to_string());
        failures += usize::from(error.is_some());
        results.push(ImageEditResult {
            id: id.to_string(),
            changed: result.is_ok_and(|(changed, _)| changed),
            error,
        });
    }
    let changed = results.iter().filter(|result| result.changed).count();
    let detail = format!(
        "requested={} images; changed={changed}; failed={failures}; {note}",
        ids.len()
    );
    let outcome = match failures {
        0 => AuditOutcome::Success,
        _ if failures == ids.len() => AuditOutcome::Error,
        _ => AuditOutcome::Partial,
    };
    WriteSuccess::with_outcome(ApplyPresetResponse { results }, outcome, Some(detail))
}

fn raw_audit_field(value: String) -> String {
    bounded_audit_text(&value, AUDIT_RAW_FIELD_CHARS)
}

fn collection_audit_field(value: String) -> String {
    bounded_audit_text(&value, AUDIT_COLLECTION_FIELD_CHARS)
}

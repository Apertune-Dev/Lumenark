//! Tools for the settings of the server, and for its audit log.

use lumenark_catalog::AuditOutcome;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{ErrorData, tool, tool_router};

use crate::dto::{
    AuditListRequest, AuditListResponse, SettingInfo, SettingsGetRequest, SettingsListResponse,
    SettingsSetRequest,
};
use crate::server::{
    LumenarkMcp, WriteSuccess, audit_info, catalog_error, invalid, record_session_success,
    retry_pending_audits,
};
use crate::settings::MAX_AUDIT_LIMIT;

#[tool_router(router = settings_tools, vis = "pub(super)")]
impl LumenarkMcp {
    /// List persistent MCP write audit records.
    #[tool(
        name = "mcp_audit_list",
        description = "List recent MCP write attempts and outcomes, newest first."
    )]
    pub(super) fn mcp_audit_list(
        &self,
        Parameters(request): Parameters<AuditListRequest>,
    ) -> Result<Json<AuditListResponse>, ErrorData> {
        let mut state = self.lock_state_for_audit()?;
        let default_limit = self.lock_settings()?.audit_limit;
        retry_pending_audits(&mut state)?;
        let limit = request
            .limit
            .unwrap_or(default_limit)
            .clamp(1, MAX_AUDIT_LIMIT);
        let entries = state
            .catalog
            .list_audit(limit as usize)
            .map_err(catalog_error)?
            .into_iter()
            .map(audit_info)
            .collect();
        Ok(Json(AuditListResponse { entries }))
    }

    /// List effective headless settings and their mutability.
    #[tool(
        name = "settings_list",
        description = "List allowlisted headless MCP settings, values, and mutability."
    )]
    pub(super) fn settings_list(&self) -> Result<Json<SettingsListResponse>, ErrorData> {
        let settings = [
            "read_only",
            "audit_limit",
            "transport",
            "develop_presets_path",
            "export_presets_path",
            "settings_path",
        ]
        .into_iter()
        .map(|key| self.setting_info(key))
        .collect::<Result<Vec<_>, _>>()?;
        Ok(Json(SettingsListResponse { settings }))
    }

    /// Get one allowlisted headless setting.
    #[tool(
        name = "settings_get",
        description = "Get one allowlisted headless MCP setting."
    )]
    pub(super) fn settings_get(
        &self,
        Parameters(request): Parameters<SettingsGetRequest>,
    ) -> Result<Json<SettingInfo>, ErrorData> {
        Ok(Json(self.setting_info(&request.key)?))
    }

    /// Tighten read-only safety for this server session.
    #[tool(
        name = "settings_set",
        description = "Enable read_only for this session only. File-backed settings, audit_limit, paths, transport, and disabling read_only are operator-only or rejected."
    )]
    pub(super) fn settings_set(
        &self,
        Parameters(request): Parameters<SettingsSetRequest>,
    ) -> Result<Json<SettingInfo>, ErrorData> {
        let key = request.key.clone();
        let value = request.value.clone();
        let audit_target = format!("setting:{key}");
        let response = self.write_inner("settings_set", &[audit_target], false, move |state| {
            if key != "read_only" {
                return Err(invalid(format!(
                    "setting '{key}' is operator-only and not client-writable"
                )));
            }
            let enabled = value
                .as_bool()
                .ok_or_else(|| invalid("read_only must be a boolean"))?;
            if !enabled {
                return Err(invalid("a client cannot disable read-only mode"));
            }
            let previous = {
                let settings = self.lock_settings()?;
                self.is_read_only(&settings)
            };
            let previous_session = self
                .session_read_only
                .swap(true, std::sync::atomic::Ordering::AcqRel);
            if !previous_session {
                record_session_success(state);
            }
            let info = self.setting_info(&key)?;
            Ok(WriteSuccess::with_outcome(
                info,
                AuditOutcome::Success,
                Some(format!(
                    "setting 'read_only': {previous} -> true (session only; settings file unchanged)"
                )),
            ))
        })?;
        Ok(Json(response))
    }
}

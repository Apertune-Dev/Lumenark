//! Tools for the edits of a photo, and for rendering it.

use lumenark_catalog::AuditOutcome;
use lumenark_core::{Adjustments, BlendMode, LayerType, Mask};
use lumenark_services::{
    DevelopCommand, LayerParameter, NewLayer, apply_develop_command_detailed,
    apply_develop_preset_detailed,
};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::model::CallToolResult;
use rmcp::{ErrorData, tool, tool_router};
use serde_json::Value;

use super::{ensure_known_keys, raw_audit_field};
use crate::dto::{
    ApplyPresetRequest, ApplyPresetResponse, CreateLayerRequest, CreateLayerResponse,
    DevelopRenderRequest, EditGraphResponse, GetImageRequest, ImageEditResult, LayerEditResponse,
    SetLayerParamRequest,
};
use crate::server::{LumenarkMcp, WriteSuccess, catalog_error, internal, invalid, track_service};

#[tool_router(router = develop_tools, vis = "pub(super)")]
impl LumenarkMcp {
    /// Retrieve the complete current edit graph.
    #[tool(
        name = "develop_get_edit_graph",
        description = "Retrieve the full versioned non-destructive edit graph for an image."
    )]
    pub(super) fn develop_get_edit_graph(
        &self,
        Parameters(request): Parameters<GetImageRequest>,
    ) -> Result<Json<EditGraphResponse>, ErrorData> {
        let id = Self::parse_id(&request.id)?;
        let state = self.lock_state()?;
        let (_, graph) = state.catalog.get_image(id).map_err(catalog_error)?;
        let graph = serde_json::to_value(&graph)
            .map_err(|error| internal(format!("cannot serialize edit graph: {error}")))?;
        Ok(Json(EditGraphResponse {
            id: id.to_string(),
            graph,
        }))
    }

    /// Apply a named develop preset to a batch, preserving per-image history.
    #[tool(
        name = "develop_apply_preset",
        description = "Apply a configured develop preset to images. Returns per-image results; batches are not atomic."
    )]
    pub(super) fn develop_apply_preset(
        &self,
        Parameters(request): Parameters<ApplyPresetRequest>,
    ) -> Result<Json<ApplyPresetResponse>, ErrorData> {
        let audit_targets = request.ids.clone();
        let response = self.write("develop_apply_preset", &audit_targets, move |state| {
            let ids = Self::parse_ids(&request.ids)?;
            let preset_name = request.preset.trim().to_string();
            if preset_name.is_empty() {
                return Err(invalid("preset name cannot be empty"));
            }
            Self::ensure_images(state, &ids)?;
            let preset = state
                .presets
                .develop
                .find(&preset_name)
                .cloned()
                .ok_or_else(|| invalid(format!("develop preset not found: {preset_name}")))?;
            let mut results = Vec::with_capacity(ids.len());
            let mut failures = 0;
            for id in &ids {
                let result = apply_develop_preset_detailed(&state.catalog, *id, &preset);
                match track_service(state, result, |outcome| outcome.catalog_changed) {
                    Ok(outcome) => results.push(ImageEditResult {
                        id: id.to_string(),
                        changed: outcome.changed,
                        error: None,
                    }),
                    Err(error) => {
                        failures += 1;
                        results.push(ImageEditResult {
                            id: id.to_string(),
                            changed: false,
                            error: Some(error.message.to_string()),
                        });
                    }
                }
            }
            let changed = results.iter().filter(|result| result.changed).count();
            let response = ApplyPresetResponse { results };
            let detail = format!(
                "requested={} images; changed={changed}; failed={failures}; {}",
                ids.len(),
                raw_audit_field(format!("preset={preset_name:?}")),
            );
            if failures == 0 {
                Ok(WriteSuccess::with_detail(response, detail))
            } else {
                let outcome = if failures == ids.len() {
                    AuditOutcome::Error
                } else {
                    AuditOutcome::Partial
                };
                Ok(WriteSuccess::with_outcome(response, outcome, Some(detail)))
            }
        })?;
        Ok(Json(response))
    }

    /// Add an adjustment layer with an optional validated non-AI mask.
    #[tool(
        name = "develop_create_layer",
        description = "Create an adjustment layer with optional non-AI mask and save one history step."
    )]
    pub(super) fn develop_create_layer(
        &self,
        Parameters(request): Parameters<CreateLayerRequest>,
    ) -> Result<Json<CreateLayerResponse>, ErrorData> {
        let audit_target = request.id.clone();
        let response = self.write("develop_create_layer", &[audit_target], move |state| {
            let image_id = Self::parse_id(&request.id)?;
            let adjustments = request
                .adjustments
                .clone()
                .map(parse_adjustments)
                .transpose()?
                .unwrap_or_default();
            let mask = match request.mask.clone() {
                None | Some(Value::Null) => None,
                Some(value) => Some(parse_mask(value)?),
            };
            let blend_mode = request
                .blend_mode
                .clone()
                .map(|mode| parse_blend_mode(&Value::String(mode)))
                .transpose()?
                .unwrap_or_default();
            let layer_name = request.name.clone();
            let new_layer = NewLayer {
                name: layer_name.clone(),
                adjustments,
                mask,
                enabled: request.enabled.unwrap_or(true),
                opacity: request.opacity.unwrap_or(1.0),
                blend_mode,
            };
            Self::ensure_images(state, &[image_id])?;
            let result = apply_develop_command_detailed(
                &state.catalog,
                image_id,
                DevelopCommand::AddLayer(Box::new(new_layer)),
            );
            let outcome = track_service(state, result, |outcome| outcome.catalog_changed)?;
            let layer_id = outcome
                .layer_id
                .ok_or_else(|| internal("created layer ID is missing from the service outcome"))?;
            let changed = outcome.changed;
            Ok(WriteSuccess::with_detail(
                CreateLayerResponse {
                    id: image_id.to_string(),
                    layer_id: layer_id.0.to_string(),
                    changed,
                },
                format!(
                    "created layer id={} changed={changed}; {}",
                    layer_id.0,
                    raw_audit_field(format!("name={layer_name:?}")),
                ),
            ))
        })?;
        Ok(Json(response))
    }

    /// Change a typed property on an existing layer.
    #[tool(
        name = "develop_set_layer_param",
        description = "Set layer name, enabled, opacity, blend_mode, or adjustments; adjustments accepts a JSON merge patch."
    )]
    pub(super) fn develop_set_layer_param(
        &self,
        Parameters(request): Parameters<SetLayerParamRequest>,
    ) -> Result<Json<LayerEditResponse>, ErrorData> {
        let audit_target = request.id.clone();
        let response = self.write("develop_set_layer_param", &[audit_target], move |state| {
            let image_id = Self::parse_id(&request.id)?;
            let layer_id = Self::parse_layer_id(&request.layer_id)?;
            let parameter_name = request.parameter.clone();
            let value = request.value.clone();
            Self::ensure_images(state, &[image_id])?;
            let parameter = match parameter_name.as_str() {
                "name" => LayerParameter::Name(
                    value
                        .as_str()
                        .ok_or_else(|| invalid("name must be a string"))?
                        .to_string(),
                ),
                "enabled" => LayerParameter::Enabled(
                    value
                        .as_bool()
                        .ok_or_else(|| invalid("enabled must be a boolean"))?,
                ),
                "opacity" => LayerParameter::Opacity(
                    value
                        .as_f64()
                        .ok_or_else(|| invalid("opacity must be a number"))?
                        as f32,
                ),
                "blend_mode" => LayerParameter::BlendMode(parse_blend_mode(&value)?),
                "adjustments" => {
                    let (_, graph) = state.catalog.get_image(image_id).map_err(catalog_error)?;
                    let layer = graph
                        .layer(layer_id)
                        .ok_or_else(|| invalid(format!("layer not found: {}", layer_id.0)))?;
                    let LayerType::Adjustments(current) = &layer.layer_type else {
                        return Err(invalid(
                            "adjustments can only be changed on an adjustment layer",
                        ));
                    };
                    LayerParameter::Adjustments(Box::new(merge_adjustments(current, &value)?))
                }
                _ => {
                    return Err(invalid(format!(
                        "unsupported layer parameter '{parameter_name}'"
                    )));
                }
            };
            let result = apply_develop_command_detailed(
                &state.catalog,
                image_id,
                DevelopCommand::SetLayerParameter {
                    layer_id,
                    parameter,
                },
            );
            let outcome = track_service(state, result, |outcome| outcome.catalog_changed)?;
            let changed = outcome.changed;
            Ok(WriteSuccess::with_detail(
                LayerEditResponse {
                    id: image_id.to_string(),
                    layer_id: layer_id.0.to_string(),
                    changed,
                },
                format!(
                    "layer={} changed={changed}; parameter={parameter_name}; {}",
                    layer_id.0,
                    raw_audit_field(format!("value={value}")),
                ),
            ))
        })?;
        Ok(Json(response))
    }

    /// Render an in-memory preview without writing an export or changing the catalog.
    #[tool(
        name = "develop_export_render",
        description = "Render a bounded JPEG or PNG preview from the stored edit graph. Returns native MCP image content; does not write files, history, or audit entries."
    )]
    pub(super) async fn develop_export_render(
        &self,
        Parameters(request): Parameters<DevelopRenderRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        self.render_tool(request).await
    }
}

fn parse_blend_mode(value: &Value) -> Result<BlendMode, ErrorData> {
    serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid blend mode: {error}")))
}

pub(super) fn parse_adjustments(value: Value) -> Result<Adjustments, ErrorData> {
    let parsed: Adjustments = serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid adjustments: {error}")))?;
    let normalized = serde_json::to_value(&parsed)
        .map_err(|error| internal(format!("cannot serialize adjustments: {error}")))?;
    ensure_known_keys(&normalized, &value, "adjustments")?;
    Ok(parsed)
}

fn parse_mask(value: Value) -> Result<Mask, ErrorData> {
    let parsed: Mask = serde_json::from_value(value.clone())
        .map_err(|error| invalid(format!("invalid mask: {error}")))?;
    let normalized = serde_json::to_value(&parsed)
        .map_err(|error| internal(format!("cannot serialize mask: {error}")))?;
    ensure_known_keys(&normalized, &value, "mask")?;
    Ok(parsed)
}

pub(super) fn merge_adjustments(
    current: &Adjustments,
    patch: &Value,
) -> Result<Adjustments, ErrorData> {
    let mut value = serde_json::to_value(current)
        .map_err(|error| internal(format!("cannot serialize current adjustments: {error}")))?;
    ensure_known_keys(&value, patch, "adjustments")?;
    merge_json(&mut value, patch);
    serde_json::from_value(value)
        .map_err(|error| invalid(format!("invalid adjustments patch: {error}")))
}

fn merge_json(current: &mut Value, patch: &Value) {
    match (current, patch) {
        (Value::Object(current), Value::Object(patch)) => {
            for (key, value) in patch {
                if value.is_null() {
                    current.remove(key);
                } else if let Some(existing) = current.get_mut(key) {
                    merge_json(existing, value);
                } else {
                    current.insert(key.clone(), value.clone());
                }
            }
        }
        (current, patch) => *current = patch.clone(),
    }
}

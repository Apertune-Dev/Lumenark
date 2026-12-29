//! Local ONNX inference for image-to-image AI capabilities.
//!
//! Models are user-selected local files. Denoise and SuperResolution can have
//! different paths and adapter metadata. Inference uses wgpu when available and
//! CPU tract only as a fallback; unsupported GPU operators are errors.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use async_trait::async_trait;
use lumenark_ai::{
    AiCapability, AiError, AiProvider, AiRequest, AiResponse, LinearAiRequest, LinearAiResponse,
    ModelAdapter, ProviderConfig, ProviderHealth,
};
use tokio_util::sync::CancellationToken;
use tract_onnx::prelude::*;

use crate::ai::onnx::cache::{ModelCache, clear_cache};
use crate::ai::onnx::execute::execute;
use crate::ai::onnx::image::{decode_output, encode_tile, health_tile};
use crate::ai::onnx::runtime::{HEALTH_CHECK_DIMENSIONS, PreparedModel, RuntimeChoice, prepare};

const CAPABILITIES: &[AiCapability] = &[AiCapability::Denoise, AiCapability::SuperResolution];
pub(crate) const DENOISE_MODEL_KEY: &str = "denoise_model";
pub(crate) const SUPER_RESOLUTION_MODEL_KEY: &str = "super_resolution_model";
pub(crate) const ADAPTER_KEY: &str = "adapter";
pub(crate) const DENOISE_ADAPTER_KEY: &str = "denoise_adapter";
pub(crate) const SUPER_RESOLUTION_ADAPTER_KEY: &str = "super_resolution_adapter";

fn validate_capability_adapter(
    capability: AiCapability,
    adapter: &ModelAdapter,
) -> Result<(), AiError> {
    adapter.validate()?;
    let required_scale = match capability {
        AiCapability::Denoise if adapter.expected_scale != 1 => Some("1"),
        AiCapability::SuperResolution if !(2..=8).contains(&adapter.expected_scale) => {
            Some("between 2 and 8")
        }
        _ => None,
    };
    if let Some(required_scale) = required_scale {
        return Err(AiError::NotConfigured(format!(
            "{capability} model expected_scale must be {required_scale}, got {}",
            adapter.expected_scale
        )));
    }
    Ok(())
}

fn prepare_and_check(
    path: &Path,
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
    cancellation: &CancellationToken,
) -> Result<PreparedModel, AiError> {
    if cancellation.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    let prepared = prepare(path, adapter, width, height, RuntimeChoice::Auto)?;
    if cancellation.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    run_health_inference(&prepared, adapter, width, height, cancellation)?;
    Ok(prepared)
}

pub(crate) fn check_onnx_model(
    path: &Path,
    capability: AiCapability,
    adapter: &ModelAdapter,
    cancellation: &CancellationToken,
) -> Result<String, AiError> {
    validate_capability_adapter(capability, adapter)?;
    check_onnx_model_validated(path, capability, adapter, cancellation)
}

fn check_onnx_model_validated(
    path: &Path,
    capability: AiCapability,
    adapter: &ModelAdapter,
    cancellation: &CancellationToken,
) -> Result<String, AiError> {
    if cancellation.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    let [height, width] = adapter.input_dimensions.unwrap_or(HEALTH_CHECK_DIMENSIONS);
    let prepared = prepare_and_check(path, adapter, width, height, cancellation)?;
    if cancellation.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    Ok(format!(
        "{capability}: {} — {}",
        path.display(),
        prepared.description()
    ))
}

fn run_health_inference(
    prepared: &PreparedModel,
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
    cancellation: &CancellationToken,
) -> Result<(), AiError> {
    let tile = health_tile(adapter, width, height)?;
    let input = encode_tile(&tile, adapter)?;
    if cancellation.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    let outputs = prepared
        .runnable
        .run(tvec!(input.into_tvalue()))
        .map_err(|error| AiError::Provider(format!("ONNX health inference failed: {error:#}")))?;
    if cancellation.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    if outputs.len() != 1 {
        return Err(AiError::Provider(format!(
            "health inference returned {} outputs, expected 1",
            outputs.len()
        )));
    }
    decode_output(&outputs[0], &tile, adapter)?;
    if cancellation.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    Ok(())
}

#[derive(Clone)]
struct CapabilityConfig {
    model_path: PathBuf,
    adapter: ModelAdapter,
}

/// ONNX provider with shared and capability-specific model configuration.
pub struct OnnxProvider {
    model_path: Option<PathBuf>,
    adapter: ModelAdapter,
    denoise: Option<CapabilityConfig>,
    super_resolution: Option<CapabilityConfig>,
    cache: Arc<Mutex<ModelCache>>,
}

impl OnnxProvider {
    pub fn new() -> Self {
        Self {
            model_path: None,
            adapter: ModelAdapter::default(),
            denoise: None,
            super_resolution: None,
            cache: Arc::new(Mutex::new(ModelCache::default())),
        }
    }

    pub fn with_model(path: PathBuf) -> Self {
        Self {
            model_path: Some(path),
            ..Self::new()
        }
    }

    fn configuration(&self, capability: AiCapability) -> Option<(&Path, &ModelAdapter)> {
        let specific = match capability {
            AiCapability::Denoise => &self.denoise,
            AiCapability::SuperResolution => &self.super_resolution,
            _ => return None,
        };
        specific
            .as_ref()
            .map(|config| (config.model_path.as_path(), &config.adapter))
            .or_else(|| self.model_path.as_deref().map(|path| (path, &self.adapter)))
    }

    fn configured(&self) -> Vec<(AiCapability, PathBuf, ModelAdapter)> {
        CAPABILITIES
            .iter()
            .filter_map(|capability| {
                self.configuration(*capability)
                    .map(|(path, adapter)| (*capability, path.to_path_buf(), adapter.clone()))
            })
            .collect()
    }
}

impl Default for OnnxProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AiProvider for OnnxProvider {
    fn id(&self) -> &str {
        "onnx-local"
    }

    fn display_name(&self) -> &str {
        "ONNX (local)"
    }

    fn capabilities(&self) -> &[AiCapability] {
        CAPABILITIES
    }

    fn is_remote(&self) -> bool {
        false
    }

    fn configure(&mut self, config: &ProviderConfig) -> Result<(), AiError> {
        let adapter = parse_adapter(config, ADAPTER_KEY)?.unwrap_or_default();
        let denoise = parse_capability(config, DENOISE_MODEL_KEY, DENOISE_ADAPTER_KEY, &adapter)?;
        let super_resolution = parse_capability(
            config,
            SUPER_RESOLUTION_MODEL_KEY,
            SUPER_RESOLUTION_ADAPTER_KEY,
            &adapter,
        )?;
        self.model_path = config
            .model
            .as_deref()
            .filter(|path| !path.is_empty())
            .map(PathBuf::from);
        self.adapter = adapter;
        self.denoise = denoise;
        self.super_resolution = super_resolution;
        clear_cache(&self.cache);
        Ok(())
    }

    async fn health_check(&self) -> Result<ProviderHealth, AiError> {
        let start = Instant::now();
        let configured = self.configured();
        if configured.is_empty() {
            return Ok(ProviderHealth {
                available: false,
                latency: Some(start.elapsed()),
                message: "No model configured. Set the model path in AI settings.".to_string(),
                display: None,
            });
        }

        let outcome = tokio::task::spawn_blocking(move || {
            let mut messages = Vec::new();
            for (capability, path, adapter) in configured {
                if let Err(error) = validate_capability_adapter(capability, &adapter) {
                    return (false, error.to_string());
                }
                if !path.exists() {
                    return (
                        false,
                        format!("{capability}: model file not found: {}", path.display()),
                    );
                }
                match check_onnx_model(&path, capability, &adapter, &CancellationToken::new()) {
                    Ok(message) => messages.push(message),
                    Err(error) => return (false, format!("{capability}: {error}")),
                }
            }
            (true, messages.join("; "))
        })
        .await;

        let (available, message) = match outcome {
            Ok(outcome) => outcome,
            Err(error) => (false, format!("health check task failed: {error}")),
        };
        Ok(ProviderHealth {
            available,
            latency: Some(start.elapsed()),
            message,
            display: None,
        })
    }

    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError> {
        if !CAPABILITIES.contains(&request.capability) {
            return Err(AiError::UnsupportedCapability(
                self.id().to_string(),
                request.capability,
            ));
        }
        if request.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let Some((path, _)) = self.configuration(request.capability) else {
            return Err(AiError::NotConfigured(
                "No ONNX model configured. Set the model path in AI settings.".to_string(),
            ));
        };
        if !path.exists() {
            return Err(AiError::NotConfigured(format!(
                "Model file not found: {}",
                path.display()
            )));
        }
        Err(AiError::Provider(
            "PNG requests are not used by this foundation; use run_linear with a LinearImageTile"
                .to_string(),
        ))
    }

    async fn run_linear(&self, request: LinearAiRequest) -> Result<LinearAiResponse, AiError> {
        let LinearAiRequest {
            capability,
            tile,
            cancellation,
        } = request;
        if !CAPABILITIES.contains(&capability) {
            return Err(AiError::UnsupportedCapability(
                self.id().to_string(),
                capability,
            ));
        }
        if cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let start = Instant::now();
        let Some((path, adapter)) = self
            .configuration(capability)
            .map(|(path, adapter)| (path.to_path_buf(), adapter.clone()))
        else {
            return Err(AiError::NotConfigured(format!(
                "No ONNX model configured for {capability}"
            )));
        };
        validate_capability_adapter(capability, &adapter)?;
        if !path.exists() {
            return Err(AiError::NotConfigured(format!(
                "Model file not found: {}",
                path.display()
            )));
        }

        let cache = Arc::clone(&self.cache);
        let outcome = tokio::task::spawn_blocking(move || {
            if cancellation.is_cancelled() {
                return Err(AiError::Cancelled);
            }
            let bytes = std::fs::read(&path).map_err(|error| {
                AiError::Provider(format!(
                    "cannot read ONNX model {}: {error}",
                    path.display()
                ))
            })?;
            execute(
                &cache,
                capability,
                &path,
                &bytes,
                &adapter,
                &tile,
                &cancellation,
                RuntimeChoice::Auto,
            )
        })
        .await
        .map_err(|error| AiError::Provider(format!("ONNX inference task failed: {error}")))?;
        let (tile, runtime) = outcome?;

        Ok(LinearAiResponse {
            tile,
            provider_id: self.id().to_string(),
            duration: start.elapsed(),
            was_remote: false,
            runtime,
        })
    }
}

fn parse_capability(
    config: &ProviderConfig,
    model_key: &str,
    adapter_key: &str,
    shared_adapter: &ModelAdapter,
) -> Result<Option<CapabilityConfig>, AiError> {
    let model_path = parse_path(config, model_key)?;
    let adapter = parse_adapter(config, adapter_key)?;
    match (model_path, adapter) {
        (Some(model_path), adapter) => Ok(Some(CapabilityConfig {
            model_path,
            adapter: adapter.unwrap_or_else(|| shared_adapter.clone()),
        })),
        (None, Some(_)) => Err(AiError::NotConfigured(format!(
            "{adapter_key} requires {model_key}"
        ))),
        (None, None) => Ok(None),
    }
}

fn parse_path(config: &ProviderConfig, key: &str) -> Result<Option<PathBuf>, AiError> {
    match config.extra.get(key) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(path)) if path.is_empty() => Ok(None),
        Some(serde_json::Value::String(path)) => Ok(Some(PathBuf::from(path))),
        Some(_) => Err(AiError::NotConfigured(format!(
            "{key} must be a filesystem path string"
        ))),
    }
}

fn parse_adapter(config: &ProviderConfig, key: &str) -> Result<Option<ModelAdapter>, AiError> {
    let Some(value) = config.extra.get(key) else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let adapter: ModelAdapter = serde_json::from_value(value.clone())
        .map_err(|error| AiError::NotConfigured(format!("invalid {key}: {error}")))?;
    adapter.validate()?;
    Ok(Some(adapter))
}

#[cfg(test)]
mod tests;

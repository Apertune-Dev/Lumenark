//! Built-in denoise AI provider.
//!
//! Wraps the existing multi-scale noise reduction algorithm from
//! `lumenark-image` as an `AiProvider`. This is a classical algorithm, not
//! an AI model — but it works immediately with no model downloads and runs
//! entirely offline.
//!
//! Parameters (from `AiRequest.parameters` JSON):
//! - `luminance`: 0-100, strength of brightness noise removal
//! - `color`: 0-100, strength of color noise removal
//! - `detail`: 0-100, how much fine detail to preserve

use std::time::Instant;

use async_trait::async_trait;
use lumenark_ai::{
    AiCapability, AiError, AiProvider, AiRequest, AiResponse, AiResult, ProviderConfig,
    ProviderHealth,
};
use lumenark_core::NoiseReduction;
use lumenark_image::LinearImage;

/// Capabilities supported by this provider.
const CAPABILITIES: &[AiCapability] = &[AiCapability::Denoise];

/// A denoise provider that uses the app's built-in multi-scale algorithm.
pub struct BuiltinDenoiseProvider;

impl BuiltinDenoiseProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for BuiltinDenoiseProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AiProvider for BuiltinDenoiseProvider {
    fn id(&self) -> &str {
        "builtin-denoise"
    }

    fn display_name(&self) -> &str {
        "Built-in Denoise"
    }

    fn capabilities(&self) -> &[AiCapability] {
        CAPABILITIES
    }

    fn is_remote(&self) -> bool {
        false
    }

    fn configure(&mut self, _config: &ProviderConfig) -> Result<(), AiError> {
        // No configuration needed — parameters come with each request.
        Ok(())
    }

    async fn health_check(&self) -> Result<ProviderHealth, AiError> {
        Ok(ProviderHealth {
            available: true,
            latency: Some(std::time::Duration::from_millis(0)),
            message: "Built-in denoise is always available (no model needed)".to_string(),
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

        let start = Instant::now();

        let Some(payload) = request.image else {
            return Err(AiError::Provider("No image provided".to_string()));
        };

        // Parse denoise parameters from the request JSON.
        let settings = parse_noise_reduction(&request.parameters);

        // Decode PNG bytes to a DynamicImage, then to LinearImage.
        let dynamic = image::load_from_memory(&payload.bytes)
            .map_err(|e| AiError::Provider(format!("Failed to decode image: {e}")))?;
        let rgba = dynamic.to_rgba32f();
        let (width, height) = (rgba.width(), rgba.height());
        let mut linear = LinearImage::from_rgba32f(rgba);

        if request.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }

        // Apply the denoise filter.
        lumenark_image::apply_denoise(&mut linear, &settings);

        if request.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }

        // Encode back to PNG.
        let result_image = linear.to_rgba8();
        let mut png_bytes = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
        image::ImageEncoder::write_image(
            encoder,
            result_image.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| AiError::Provider(format!("Failed to encode PNG: {e}")))?;

        Ok(AiResponse {
            result: AiResult::Image(png_bytes),
            provider_id: self.id().to_string(),
            duration: start.elapsed(),
            was_remote: false,
        })
    }
}

/// Parse noise reduction settings from request parameters JSON.
///
/// Expected format: `{"luminance": 50, "color": 30, "detail": 50}`
/// All values are 0-100. Missing values default to 0 (no effect).
fn parse_noise_reduction(params: &serde_json::Value) -> NoiseReduction {
    let get_f32 = |key: &str| -> f32 {
        params
            .get(key)
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .unwrap_or(0.0)
            .clamp(0.0, 100.0)
    };
    NoiseReduction {
        luminance: get_f32("luminance"),
        color: get_f32("color"),
        detail: get_f32("detail"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    #[test]
    fn test_provider_info() {
        let provider = BuiltinDenoiseProvider::new();
        assert_eq!(provider.id(), "builtin-denoise");
        assert_eq!(provider.display_name(), "Built-in Denoise");
        assert!(!provider.is_remote());
        assert_eq!(provider.capabilities(), &[AiCapability::Denoise]);
    }

    #[tokio::test]
    async fn test_health_check() {
        let provider = BuiltinDenoiseProvider::new();
        let health = provider.health_check().await.unwrap();
        assert!(health.available);
    }

    #[test]
    fn test_parse_noise_reduction_defaults() {
        let params = serde_json::Value::Null;
        let settings = parse_noise_reduction(&params);
        assert_eq!(settings.luminance, 0.0);
        assert_eq!(settings.color, 0.0);
        assert_eq!(settings.detail, 0.0);
    }

    #[test]
    fn test_parse_noise_reduction_values() {
        let params = serde_json::json!({
            "luminance": 50.0,
            "color": 30.0,
            "detail": 70.0
        });
        let settings = parse_noise_reduction(&params);
        assert_eq!(settings.luminance, 50.0);
        assert_eq!(settings.color, 30.0);
        assert_eq!(settings.detail, 70.0);
    }

    #[test]
    fn test_parse_noise_reduction_clamped() {
        let params = serde_json::json!({
            "luminance": 150.0,
            "color": -10.0,
            "detail": 50.0
        });
        let settings = parse_noise_reduction(&params);
        assert_eq!(settings.luminance, 100.0);
        assert_eq!(settings.color, 0.0);
        assert_eq!(settings.detail, 50.0);
    }

    #[tokio::test]
    async fn test_run_no_image() {
        let provider = BuiltinDenoiseProvider::new();
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: None,
            parameters: serde_json::json!({"luminance": 50}),
            cancellation: CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_run_unsupported_capability() {
        let provider = BuiltinDenoiseProvider::new();
        let request = AiRequest {
            capability: AiCapability::Sharpen,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(matches!(
            result,
            Err(AiError::UnsupportedCapability(_, AiCapability::Sharpen))
        ));
    }

    #[tokio::test]
    async fn test_run_cancelled() {
        let provider = BuiltinDenoiseProvider::new();
        let token = CancellationToken::new();
        token.cancel();
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: token,
        };
        let result = provider.run(request).await;
        assert!(matches!(result, Err(AiError::Cancelled)));
    }

    /// Create a small test PNG image with noise.
    fn noisy_png() -> Vec<u8> {
        let img = image::RgbaImage::from_fn(32, 32, |x, y| {
            // Add some pseudo-random noise to a gray background.
            let base = 128i16;
            let noise = ((x * 7 + y * 13) % 20) as i16 - 10;
            let value = (base + noise).clamp(0, 255) as u8;
            image::Rgba([value, value, value, 255])
        });
        let mut bytes = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut bytes);
        image::ImageEncoder::write_image(
            encoder,
            img.as_raw(),
            32,
            32,
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
        bytes
    }

    #[tokio::test]
    async fn test_run_denoise_produces_output() {
        let provider = BuiltinDenoiseProvider::new();
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: Some(lumenark_ai::ImagePayload {
                bytes: noisy_png(),
                media_type: "image/png",
                width: 32,
                height: 32,
            }),
            parameters: serde_json::json!({
                "luminance": 50.0,
                "color": 30.0,
                "detail": 50.0
            }),
            cancellation: CancellationToken::new(),
        };
        let response = provider.run(request).await.unwrap();
        assert_eq!(response.provider_id, "builtin-denoise");
        assert!(!response.was_remote);
        match response.result {
            AiResult::Image(bytes) => {
                assert!(!bytes.is_empty(), "output PNG should not be empty");
                // Verify it's a valid PNG.
                let decoded = image::load_from_memory(&bytes).unwrap();
                assert_eq!(decoded.width(), 32);
                assert_eq!(decoded.height(), 32);
            }
            _ => panic!("expected Image result"),
        }
    }
}

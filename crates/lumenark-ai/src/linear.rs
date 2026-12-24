//! Linear floating-point image requests and model adapter metadata.
//!
//! Canonical tiles use linear light with sRGB primaries, as required by
//! ADR-019. Negative and greater-than-one samples are valid and are never
//! clamped by this type. Model-specific limits belong to [`ModelAdapter`].

use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::{AiCapability, AiError};

/// Runtime that executed a local inference request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InferenceRuntime {
    Cpu,
    Wgpu,
}

impl InferenceRuntime {
    pub fn name(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Wgpu => "wgpu",
        }
    }
}

/// Tensor dimension order accepted by a model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TensorLayout {
    #[default]
    Nchw,
    Nhwc,
}

/// Color channel order in the model tensor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelOrder {
    #[default]
    Rgb,
    Bgr,
}

/// Transfer encoding of model input and output samples.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorEncoding {
    Linear,
    #[default]
    SrgbEncoded,
}

/// Color primaries used by the model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorPrimaries {
    #[default]
    Srgb,
    Rec2020,
}

/// Describes the representation expected by one local model.
///
/// Ranges apply after color conversion. The default describes a typical
/// encoded-sRGB, NCHW RGB model accepting and returning values in 0–1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelAdapter {
    pub layout: TensorLayout,
    pub channel_order: ChannelOrder,
    pub encoding: ColorEncoding,
    pub primaries: ColorPrimaries,
    pub input_range: [f32; 2],
    pub output_range: [f32; 2],
    /// Fixed input height and width, or `None` for dynamic spatial dimensions.
    /// Also used as the health-check shape when present.
    pub input_dimensions: Option<[u32; 2]>,
    /// Maximum core tile side in input pixels, or `None` for whole-image inference.
    pub tile_size: Option<u32>,
    /// Additional model context per side in input pixels. Requires `tile_size`.
    pub halo: u32,
    /// Expected output scale in both dimensions. Denoise uses 1.
    pub expected_scale: u32,
}

impl Default for ModelAdapter {
    fn default() -> Self {
        Self {
            layout: TensorLayout::Nchw,
            channel_order: ChannelOrder::Rgb,
            encoding: ColorEncoding::SrgbEncoded,
            primaries: ColorPrimaries::Srgb,
            input_range: [0.0, 1.0],
            output_range: [0.0, 1.0],
            input_dimensions: None,
            tile_size: None,
            halo: 0,
            expected_scale: 1,
        }
    }
}

impl ModelAdapter {
    pub fn validate(&self) -> Result<(), AiError> {
        for (name, range) in [
            ("input_range", self.input_range),
            ("output_range", self.output_range),
        ] {
            if !range[0].is_finite() || !range[1].is_finite() || range[0] >= range[1] {
                return Err(AiError::NotConfigured(format!(
                    "{name} must contain two finite, increasing values"
                )));
            }
        }
        if !(1..=8).contains(&self.expected_scale) {
            return Err(AiError::NotConfigured(
                "expected_scale must be between 1 and 8".to_string(),
            ));
        }
        if let Some([height, width]) = self.input_dimensions
            && (height == 0 || width == 0)
        {
            return Err(AiError::NotConfigured(
                "input_dimensions must be non-zero".to_string(),
            ));
        }
        if self.tile_size == Some(0) {
            return Err(AiError::NotConfigured(
                "tile_size must be non-zero".to_string(),
            ));
        }
        if self.halo > 0 && self.tile_size.is_none() {
            return Err(AiError::NotConfigured(
                "halo requires tile_size".to_string(),
            ));
        }
        if self.tile_size.is_some() && self.input_dimensions.is_some() {
            return Err(AiError::NotConfigured(
                "tile_size cannot be combined with fixed input_dimensions".to_string(),
            ));
        }
        Ok(())
    }
}

/// One image or tile in canonical linear sRGB, with separate alpha coverage.
#[derive(Debug, Clone, PartialEq)]
pub struct LinearImageTile {
    width: u32,
    height: u32,
    samples: Vec<[f32; 3]>,
    alpha: Option<Vec<f32>>,
}

impl LinearImageTile {
    pub fn new(
        width: u32,
        height: u32,
        samples: Vec<[f32; 3]>,
        alpha: Option<Vec<f32>>,
    ) -> Result<Self, AiError> {
        if width == 0 || height == 0 {
            return Err(AiError::Provider(
                "image dimensions must be non-zero".to_string(),
            ));
        }
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| {
                AiError::Provider("image dimensions overflow addressable memory".to_string())
            })?;
        if samples.len() != pixels {
            return Err(AiError::Provider(format!(
                "expected {pixels} RGB samples, got {}",
                samples.len()
            )));
        }
        if samples.iter().flatten().any(|value| !value.is_finite()) {
            return Err(AiError::Provider(
                "image samples must be finite".to_string(),
            ));
        }
        if let Some(alpha) = &alpha {
            if alpha.len() != pixels {
                return Err(AiError::Provider(format!(
                    "expected {pixels} alpha samples, got {}",
                    alpha.len()
                )));
            }
            if alpha
                .iter()
                .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
            {
                return Err(AiError::Provider(
                    "alpha samples must be finite and in 0–1".to_string(),
                ));
            }
        }
        Ok(Self {
            width,
            height,
            samples,
            alpha,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn samples(&self) -> &[[f32; 3]] {
        &self.samples
    }

    pub fn alpha(&self) -> Option<&[f32]> {
        self.alpha.as_deref()
    }
}

/// A linear image request. Model configuration comes from the provider.
pub struct LinearAiRequest {
    pub capability: AiCapability,
    pub tile: LinearImageTile,
    pub cancellation: CancellationToken,
}

/// A linear image result and the runtime that produced it.
#[derive(Debug)]
pub struct LinearAiResponse {
    pub tile: LinearImageTile,
    pub provider_id: String,
    pub duration: std::time::Duration,
    pub was_remote: bool,
    pub runtime: InferenceRuntime,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_adapter_describes_encoded_srgb() {
        let adapter = ModelAdapter::default();
        adapter.validate().unwrap();
        assert_eq!(adapter.layout, TensorLayout::Nchw);
        assert_eq!(adapter.channel_order, ChannelOrder::Rgb);
        assert_eq!(adapter.encoding, ColorEncoding::SrgbEncoded);
        assert_eq!(adapter.input_range, [0.0, 1.0]);
        assert_eq!(adapter.expected_scale, 1);
    }

    #[test]
    fn adapter_rejects_invalid_ranges_and_scale() {
        let adapter = ModelAdapter {
            input_range: [1.0, 0.0],
            ..ModelAdapter::default()
        };
        assert!(adapter.validate().is_err());
        let adapter = ModelAdapter {
            expected_scale: 0,
            ..ModelAdapter::default()
        };
        assert!(adapter.validate().is_err());
    }

    #[test]
    fn adapter_rejects_invalid_tiling() {
        let zero_tile = ModelAdapter {
            tile_size: Some(0),
            ..ModelAdapter::default()
        };
        assert!(zero_tile.validate().is_err());

        let missing_tile = ModelAdapter {
            halo: 1,
            ..ModelAdapter::default()
        };
        assert!(missing_tile.validate().is_err());

        let fixed_tile = ModelAdapter {
            input_dimensions: Some([64, 64]),
            tile_size: Some(32),
            ..ModelAdapter::default()
        };
        assert!(fixed_tile.validate().is_err());
    }

    #[test]
    fn tile_preserves_unbounded_linear_samples() {
        let tile = LinearImageTile::new(
            2,
            1,
            vec![[-0.5, 0.25, 2.0], [4.0, -2.0, 1.0]],
            Some(vec![0.0, 1.0]),
        )
        .unwrap();
        assert_eq!(tile.samples()[0], [-0.5, 0.25, 2.0]);
        assert_eq!(tile.samples()[1], [4.0, -2.0, 1.0]);
        assert_eq!(tile.alpha(), Some(&[0.0, 1.0][..]));
    }

    #[test]
    fn tile_rejects_invalid_lengths_and_alpha() {
        assert!(LinearImageTile::new(2, 2, vec![[0.0; 3]; 3], None).is_err());
        assert!(LinearImageTile::new(1, 1, vec![[0.0; 3]], Some(vec![1.5])).is_err());
        assert!(LinearImageTile::new(1, 1, vec![[f32::NAN, 0.0, 0.0]], None).is_err());
    }
}

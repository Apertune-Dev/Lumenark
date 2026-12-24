//! Conversion between canonical linear tiles and ONNX image tensors.

use lumenark_ai::{
    AiError, ChannelOrder, ColorEncoding, ColorPrimaries, LinearImageTile, ModelAdapter,
    TensorLayout,
};
use lumenark_image::{
    ColorRgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode_srgb, encode_srgb, multiply_color,
};
use tract_onnx::prelude::{TValue, Tensor};

pub(crate) fn encode_tile(
    tile: &LinearImageTile,
    adapter: &ModelAdapter,
) -> Result<Tensor, AiError> {
    adapter.validate()?;
    let pixels = tile.samples().len();
    let length = pixels
        .checked_mul(3)
        .ok_or_else(|| AiError::Provider("tensor length overflows usize".to_string()))?;
    let mut data = vec![0.0; length];
    for (index, sample) in tile.samples().iter().enumerate() {
        let encoded = encode_pixel(sample, adapter)
            .map_err(|error| AiError::Provider(format!("cannot encode pixel {index}: {error}")))?;
        for model_channel in 0..3 {
            let source_channel = source_channel(adapter.channel_order, model_channel);
            let target = tensor_index(adapter.layout, pixels, index, model_channel);
            data[target] = encoded[source_channel];
        }
    }
    let (width, height) = tile.dimensions();
    let shape = tensor_shape(adapter.layout, width as usize, height as usize);
    Tensor::from_shape(&shape, &data)
        .map_err(|error| AiError::Provider(format!("cannot create input tensor: {error}")))
}

pub(crate) fn decode_output(
    output: &TValue,
    input: &LinearImageTile,
    adapter: &ModelAdapter,
) -> Result<LinearImageTile, AiError> {
    adapter.validate()?;
    let dimensions = output.shape();
    if dimensions.len() != 4 {
        return Err(AiError::Provider(format!(
            "model output must have rank 4, got {dimensions:?}"
        )));
    }
    let (batch, channels, height, width) = match adapter.layout {
        TensorLayout::Nchw => (dimensions[0], dimensions[1], dimensions[2], dimensions[3]),
        TensorLayout::Nhwc => (dimensions[0], dimensions[3], dimensions[1], dimensions[2]),
    };
    if batch != 1 || channels != 3 {
        return Err(AiError::Provider(format!(
            "model output must have batch 1 and 3 channels, got {dimensions:?}"
        )));
    }
    let expected_width = input
        .width()
        .checked_mul(adapter.expected_scale)
        .ok_or_else(|| AiError::Provider("output width overflows u32".to_string()))?;
    let expected_height = input
        .height()
        .checked_mul(adapter.expected_scale)
        .ok_or_else(|| AiError::Provider("output height overflows u32".to_string()))?;
    if width != expected_width as usize || height != expected_height as usize {
        return Err(AiError::Provider(format!(
            "model output is {height}x{width}, expected {expected_height}x{expected_width}"
        )));
    }

    let view = output
        .to_plain_array_view::<f32>()
        .map_err(|error| AiError::Provider(format!("model output must be f32: {error}")))?;
    let data: Vec<f32> = view.iter().copied().collect();
    let pixels = height * width;
    if data.len() != pixels * 3 {
        return Err(AiError::Provider(format!(
            "model output has {} values, expected {}",
            data.len(),
            pixels * 3
        )));
    }

    let mut samples = Vec::with_capacity(pixels);
    for index in 0..pixels {
        let mut model_rgb = [0.0; 3];
        for model_channel in 0..3 {
            let source = tensor_index(adapter.layout, pixels, index, model_channel);
            let target = source_channel(adapter.channel_order, model_channel);
            model_rgb[target] = data[source];
        }
        let sample = decode_pixel(&model_rgb, adapter)
            .map_err(|error| AiError::Provider(format!("cannot decode pixel {index}: {error}")))?;
        samples.push(sample);
    }
    let alpha = input
        .alpha()
        .map(|alpha| resample_alpha(alpha, input.dimensions(), (width as u32, height as u32)));
    LinearImageTile::new(width as u32, height as u32, samples, alpha)
}

/// Build an adapter-valid canonical tile for executable health checks.
pub(crate) fn health_tile(
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
) -> Result<LinearImageTile, AiError> {
    adapter.validate()?;
    let midpoint = adapter.input_range[0] / 2.0 + adapter.input_range[1] / 2.0;
    let canonical = decode_pixel_in_range(&[midpoint; 3], adapter, adapter.input_range, "input")?;
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| {
            AiError::Provider("health-check dimensions overflow addressable memory".to_string())
        })?;
    LinearImageTile::new(width, height, vec![canonical; pixels], None)
}

fn encode_pixel(sample: &ColorRgb, adapter: &ModelAdapter) -> Result<ColorRgb, AiError> {
    let primaries = match adapter.primaries {
        ColorPrimaries::Srgb => *sample,
        ColorPrimaries::Rec2020 => multiply_color(&WIDE_FROM_SRGB, *sample),
    };
    let encoded = match adapter.encoding {
        ColorEncoding::Linear => primaries,
        ColorEncoding::SrgbEncoded => primaries.map(encode_srgb),
    };
    check_range(&encoded, adapter.input_range, "input")?;
    Ok(encoded)
}

fn decode_pixel(sample: &ColorRgb, adapter: &ModelAdapter) -> Result<ColorRgb, AiError> {
    decode_pixel_in_range(sample, adapter, adapter.output_range, "output")
}

fn decode_pixel_in_range(
    sample: &ColorRgb,
    adapter: &ModelAdapter,
    range: [f32; 2],
    name: &str,
) -> Result<ColorRgb, AiError> {
    check_range(sample, range, name)?;
    let linear = match adapter.encoding {
        ColorEncoding::Linear => *sample,
        ColorEncoding::SrgbEncoded => sample.map(decode_srgb),
    };
    let canonical = match adapter.primaries {
        ColorPrimaries::Srgb => linear,
        ColorPrimaries::Rec2020 => multiply_color(&SRGB_FROM_WIDE, linear),
    };
    if canonical.iter().any(|value| !value.is_finite()) {
        return Err(AiError::Provider(
            "color conversion produced a non-finite sample".to_string(),
        ));
    }
    Ok(canonical)
}

fn check_range(sample: &ColorRgb, range: [f32; 2], name: &str) -> Result<(), AiError> {
    for &value in sample {
        if !value.is_finite() || value < range[0] || value > range[1] {
            return Err(AiError::Provider(format!(
                "{name} sample {value} is outside the model range {range:?}"
            )));
        }
    }
    Ok(())
}

fn source_channel(order: ChannelOrder, model_channel: usize) -> usize {
    match order {
        ChannelOrder::Rgb => model_channel,
        ChannelOrder::Bgr => 2 - model_channel,
    }
}

fn tensor_index(layout: TensorLayout, pixels: usize, index: usize, channel: usize) -> usize {
    match layout {
        TensorLayout::Nchw => channel * pixels + index,
        TensorLayout::Nhwc => index * 3 + channel,
    }
}

fn tensor_shape(layout: TensorLayout, width: usize, height: usize) -> [usize; 4] {
    match layout {
        TensorLayout::Nchw => [1, 3, height, width],
        TensorLayout::Nhwc => [1, height, width, 3],
    }
}

fn resample_alpha(
    alpha: &[f32],
    (input_width, input_height): (u32, u32),
    (output_width, output_height): (u32, u32),
) -> Vec<f32> {
    let input_width = input_width as usize;
    let input_height = input_height as usize;
    let output_width = output_width as usize;
    let output_height = output_height as usize;
    let mut result = Vec::with_capacity(output_width * output_height);
    for y in 0..output_height {
        let source_y = (y * input_height / output_height).min(input_height - 1);
        for x in 0..output_width {
            let source_x = (x * input_width / output_width).min(input_width - 1);
            result.push(alpha[source_y * input_width + source_x]);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use tract_onnx::prelude::IntoTValue;

    fn linear_adapter(scale: u32) -> ModelAdapter {
        ModelAdapter {
            encoding: ColorEncoding::Linear,
            input_range: [-16.0, 16.0],
            output_range: [-16.0, 16.0],
            expected_scale: scale,
            ..ModelAdapter::default()
        }
    }

    fn tile(samples: &[[f32; 3]], alpha: Option<&[f32]>) -> LinearImageTile {
        LinearImageTile::new(
            samples.len() as u32,
            1,
            samples.to_vec(),
            alpha.map(<[f32]>::to_vec),
        )
        .unwrap()
    }

    #[test]
    fn linear_round_trip_preserves_unbounded_samples() {
        let input = LinearImageTile::new(
            2,
            1,
            vec![[-2.0, 0.25, 4.0], [1.5, -0.5, 8.0]],
            Some(vec![0.25, 0.75]),
        )
        .unwrap();
        let adapter = linear_adapter(1);
        let encoded = encode_tile(&input, &adapter).unwrap();
        let output = decode_output(&encoded.into_tvalue(), &input, &adapter).unwrap();
        assert_eq!(output.samples(), input.samples());
        assert_eq!(output.alpha(), input.alpha());
    }

    #[test]
    fn rec2020_round_trip_preserves_canonical_samples() {
        let input = tile(&[[0.9, 0.2, 0.05], [-0.5, 1.5, 2.0]], None);
        let adapter = ModelAdapter {
            primaries: ColorPrimaries::Rec2020,
            ..linear_adapter(1)
        };
        let encoded = encode_tile(&input, &adapter).unwrap();
        let output = decode_output(&encoded.into_tvalue(), &input, &adapter).unwrap();
        for (actual, expected) in output.samples().iter().zip(input.samples()) {
            for channel in 0..3 {
                assert!((actual[channel] - expected[channel]).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn encoded_srgb_round_trip_is_reversible() {
        let input = tile(&[[0.0, 0.25, 1.0], [0.5, 0.75, 0.1]], None);
        let adapter = ModelAdapter::default();
        let encoded = encode_tile(&input, &adapter).unwrap();
        let output = decode_output(&encoded.into_tvalue(), &input, &adapter).unwrap();
        for (actual, expected) in output.samples().iter().zip(input.samples()) {
            for channel in 0..3 {
                assert!((actual[channel] - expected[channel]).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn nhwc_bgr_uses_the_declared_layout_and_channel_order() {
        let input = tile(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], None);
        let adapter = ModelAdapter {
            layout: TensorLayout::Nhwc,
            channel_order: ChannelOrder::Bgr,
            ..linear_adapter(1)
        };
        let encoded = encode_tile(&input, &adapter).unwrap();
        assert_eq!(encoded.shape(), &[1, 1, 2, 3]);
        let values: Vec<f32> = encoded
            .to_plain_array_view::<f32>()
            .unwrap()
            .iter()
            .copied()
            .collect();
        assert_eq!(values, [3.0, 2.0, 1.0, 6.0, 5.0, 4.0]);
        let output = decode_output(&encoded.into_tvalue(), &input, &adapter).unwrap();
        assert_eq!(output.samples(), input.samples());
    }

    #[test]
    fn health_tile_uses_the_adapter_valid_midpoint() {
        let adapters = vec![
            ModelAdapter::default(),
            linear_adapter(1),
            ModelAdapter {
                layout: TensorLayout::Nhwc,
                channel_order: ChannelOrder::Bgr,
                primaries: ColorPrimaries::Rec2020,
                ..ModelAdapter::default()
            },
        ];
        for adapter in adapters {
            let tile = health_tile(&adapter, 2, 2).unwrap();
            let encoded = encode_tile(&tile, &adapter).unwrap();
            let midpoint = adapter.input_range[0] / 2.0 + adapter.input_range[1] / 2.0;
            let view = encoded.to_plain_array_view::<f32>().unwrap();
            for value in view.iter() {
                assert!(
                    (value - midpoint).abs() < 1e-4,
                    "adapter {adapter:?}: {value} != {midpoint}"
                );
            }
        }
    }

    #[test]
    fn out_of_range_values_are_errors_not_clipped() {
        let input = tile(&[[-0.5, 0.25, 2.0]], None);
        assert!(encode_tile(&input, &ModelAdapter::default()).is_err());

        let input = tile(&[[0.5, 0.5, 0.5]], None);
        let output = Tensor::from_shape(&[1, 3, 1, 1], &[0.5f32, 1.5, -0.5]).unwrap();
        assert!(decode_output(&output.into_tvalue(), &input, &ModelAdapter::default()).is_err());
    }

    #[test]
    fn alpha_is_resampled_with_super_resolution() {
        let input =
            LinearImageTile::new(2, 1, vec![[0.5; 3], [0.5; 3]], Some(vec![0.0, 1.0])).unwrap();
        let adapter = linear_adapter(2);
        let output = Tensor::from_shape(&[1, 3, 2, 4], &[0.5f32; 24]).unwrap();
        let decoded = decode_output(&output.into_tvalue(), &input, &adapter).unwrap();
        assert_eq!(decoded.dimensions(), (4, 2));
        assert_eq!(
            decoded.alpha(),
            Some(&[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0][..])
        );
    }
}

use super::*;
use crate::ai::onnx::cache::cache_stats;
use crate::ai::onnx::fixtures::{
    expected_values, input_values, tile_samples, write_identity, write_resize_x2,
};
use lumenark_ai::{ColorEncoding, LinearImageTile};
use tokio_util::sync::CancellationToken;

fn linear_adapter(scale: u32) -> ModelAdapter {
    ModelAdapter {
        encoding: ColorEncoding::Linear,
        input_range: [-16.0, 16.0],
        output_range: [-16.0, 16.0],
        expected_scale: scale,
        ..ModelAdapter::default()
    }
}

fn provider(path: PathBuf, adapter: ModelAdapter) -> OnnxProvider {
    let mut provider = OnnxProvider::with_model(path);
    provider.adapter = adapter;
    provider
}

fn capability_provider(
    capability: AiCapability,
    path: PathBuf,
    adapter: ModelAdapter,
) -> OnnxProvider {
    let mut provider = OnnxProvider::new();
    let config = CapabilityConfig {
        model_path: path,
        adapter,
    };
    match capability {
        AiCapability::Denoise => provider.denoise = Some(config),
        AiCapability::SuperResolution => provider.super_resolution = Some(config),
        _ => unreachable!("unsupported test capability"),
    }
    provider
}

fn tile_from_values(values: &[f32], side: usize) -> LinearImageTile {
    LinearImageTile::new(side as u32, side as u32, tile_samples(values, side), None).unwrap()
}

fn input_tile() -> LinearImageTile {
    tile_from_values(&input_values(), 2)
}

fn expected_tile(scale: usize) -> LinearImageTile {
    tile_from_values(&expected_values(scale), 2 * scale)
}

fn request(capability: AiCapability, tile: LinearImageTile) -> LinearAiRequest {
    LinearAiRequest {
        capability,
        tile,
        cancellation: CancellationToken::new(),
    }
}

fn assert_samples_close(actual: &LinearImageTile, expected: &LinearImageTile) {
    assert_eq!(actual.dimensions(), expected.dimensions());
    assert_eq!(actual.samples().len(), expected.samples().len());
    for (index, (actual, expected)) in actual.samples().iter().zip(expected.samples()).enumerate() {
        for channel in 0..3 {
            assert!(
                (actual[channel] - expected[channel]).abs() < 1e-5,
                "sample {index} channel {channel}: {} != {}",
                actual[channel],
                expected[channel]
            );
        }
    }
}

#[test]
fn test_provider_info() {
    let provider = OnnxProvider::new();
    assert_eq!(provider.id(), "onnx-local");
    assert_eq!(provider.display_name(), "ONNX (local)");
    assert!(!provider.is_remote());
    assert!(provider.capabilities().contains(&AiCapability::Denoise));
    assert!(
        provider
            .capabilities()
            .contains(&AiCapability::SuperResolution)
    );
    assert!(!provider.capabilities().contains(&AiCapability::AutoTagging));
}

#[test]
fn test_configure_shared_model() {
    let mut provider = OnnxProvider::new();
    let config = ProviderConfig {
        model: Some("/tmp/model.onnx".to_string()),
        ..ProviderConfig::default()
    };
    provider.configure(&config).unwrap();
    assert_eq!(provider.model_path, Some(PathBuf::from("/tmp/model.onnx")));
    assert_eq!(
        provider.configuration(AiCapability::Denoise).unwrap().0,
        Path::new("/tmp/model.onnx")
    );
    assert_eq!(
        provider
            .configuration(AiCapability::SuperResolution)
            .unwrap()
            .0,
        Path::new("/tmp/model.onnx")
    );
}

#[test]
fn test_capability_scoped_configuration() {
    let shared_adapter = linear_adapter(1);
    let super_adapter = linear_adapter(2);
    let mut config = ProviderConfig {
        model: Some("/tmp/shared.onnx".to_string()),
        ..ProviderConfig::default()
    };
    config.extra.insert(
        ADAPTER_KEY.to_string(),
        serde_json::to_value(&shared_adapter).unwrap(),
    );
    config.extra.insert(
        DENOISE_MODEL_KEY.to_string(),
        serde_json::json!("/tmp/denoise.onnx"),
    );
    config.extra.insert(
        SUPER_RESOLUTION_MODEL_KEY.to_string(),
        serde_json::json!("/tmp/super.onnx"),
    );
    config.extra.insert(
        SUPER_RESOLUTION_ADAPTER_KEY.to_string(),
        serde_json::to_value(&super_adapter).unwrap(),
    );

    let mut provider = OnnxProvider::new();
    provider.configure(&config).unwrap();
    let (denoise_path, denoise_adapter) = provider.configuration(AiCapability::Denoise).unwrap();
    assert_eq!(denoise_path, Path::new("/tmp/denoise.onnx"));
    assert_eq!(denoise_adapter.expected_scale, 1);
    let (super_path, actual_super_adapter) = provider
        .configuration(AiCapability::SuperResolution)
        .unwrap();
    assert_eq!(super_path, Path::new("/tmp/super.onnx"));
    assert_eq!(actual_super_adapter.expected_scale, 2);
}

#[test]
fn test_capability_adapter_requires_a_model() {
    let mut config = ProviderConfig::default();
    config.extra.insert(
        DENOISE_ADAPTER_KEY.to_string(),
        serde_json::to_value(linear_adapter(1)).unwrap(),
    );
    let error = OnnxProvider::new().configure(&config).unwrap_err();
    assert!(error.to_string().contains("requires"));
}

#[tokio::test]
async fn test_health_check_no_model() {
    let provider = OnnxProvider::new();
    let health = provider.health_check().await.unwrap();
    assert!(!health.available);
    assert!(health.message.contains("No model configured"));
}

#[tokio::test]
async fn test_health_check_missing_file() {
    let provider = OnnxProvider::with_model(PathBuf::from("/nonexistent/model.onnx"));
    let health = provider.health_check().await.unwrap();
    assert!(!health.available);
    assert!(health.message.contains("not found"));
}

#[tokio::test]
async fn test_health_check_rejects_invalid_onnx() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("model.onnx");
    std::fs::write(&model_path, b"fake onnx data").unwrap();
    let provider = OnnxProvider::with_model(model_path);
    let health = provider.health_check().await.unwrap();
    assert!(!health.available);
    assert!(health.message.contains("ONNX"));
}

#[tokio::test]
async fn test_health_check_does_not_use_cached_model() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let provider = provider(model_path.clone(), linear_adapter(1));
    provider
        .run_linear(request(AiCapability::Denoise, input_tile()))
        .await
        .unwrap();
    assert_eq!(cache_stats(&provider.cache), (1, 0, 1));

    std::fs::write(&model_path, b"invalid ONNX").unwrap();
    let health = provider.health_check().await.unwrap();

    assert!(!health.available, "{}", health.message);
    assert!(health.message.contains("ONNX"), "{}", health.message);
    assert_eq!(cache_stats(&provider.cache), (1, 0, 1));
}

#[tokio::test]
async fn test_health_check_executes_encoded_srgb_model() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let provider = capability_provider(AiCapability::Denoise, model_path, ModelAdapter::default());

    let health = provider.health_check().await.unwrap();

    assert!(health.available, "{}", health.message);
}

#[tokio::test]
async fn test_health_check_rejects_runtime_output_outside_adapter_range() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let adapter = ModelAdapter {
        output_range: [1.0, 2.0],
        ..linear_adapter(1)
    };
    let provider = capability_provider(AiCapability::Denoise, model_path, adapter);

    let health = provider.health_check().await.unwrap();

    assert!(!health.available, "{}", health.message);
    assert!(
        health.message.contains("outside the model range"),
        "{}",
        health.message
    );
}

#[tokio::test]
async fn test_health_check_loads_identity_model() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let provider = capability_provider(AiCapability::Denoise, model_path, linear_adapter(1));
    let health = provider.health_check().await.unwrap();
    assert!(health.available, "{}", health.message);
    assert!(health.message.contains("identity.onnx"));
    println!("identity health: {}", health.message);
}

#[tokio::test]
async fn test_health_check_loads_super_resolution_model() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("resize-x2.onnx");
    write_resize_x2(&model_path).unwrap();
    let provider =
        capability_provider(AiCapability::SuperResolution, model_path, linear_adapter(2));
    let health = provider.health_check().await.unwrap();
    assert!(health.available, "{}", health.message);
    assert!(health.message.contains("resize-x2.onnx"));
    println!("super-resolution health: {}", health.message);
}

#[tokio::test]
async fn test_health_check_rejects_identity_as_super_resolution() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let provider = provider(model_path, linear_adapter(1));
    let health = provider.health_check().await.unwrap();
    assert!(!health.available, "{}", health.message);
    assert!(
        health.message.contains("Super Resolution"),
        "{}",
        health.message
    );
    assert!(
        health.message.contains("expected_scale"),
        "{}",
        health.message
    );
}

#[tokio::test]
async fn test_run_rejects_scale_that_does_not_match_capability() {
    let dir = tempfile::tempdir().unwrap();
    let identity_path = dir.path().join("identity.onnx");
    write_identity(&identity_path).unwrap();
    let identity_provider = provider(identity_path, linear_adapter(1));
    let error = identity_provider
        .run_linear(request(AiCapability::SuperResolution, input_tile()))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("expected_scale"));

    let resize_path = dir.path().join("resize-x2.onnx");
    write_resize_x2(&resize_path).unwrap();
    let resize_provider = provider(resize_path, linear_adapter(2));
    let error = resize_provider
        .run_linear(request(AiCapability::Denoise, input_tile()))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("expected_scale"));
}

#[tokio::test]
async fn test_run_no_model() {
    let provider = OnnxProvider::new();
    let png_request = AiRequest {
        capability: AiCapability::Denoise,
        image: None,
        parameters: serde_json::Value::Null,
        cancellation: CancellationToken::new(),
    };
    assert!(matches!(
        provider.run(png_request).await,
        Err(AiError::NotConfigured(_))
    ));
    assert!(matches!(
        provider
            .run_linear(request(AiCapability::Denoise, input_tile()))
            .await,
        Err(AiError::NotConfigured(_))
    ));
}

#[tokio::test]
async fn test_run_missing_file() {
    let provider = OnnxProvider::with_model(PathBuf::from("/nonexistent/model.onnx"));
    assert!(matches!(
        provider
            .run_linear(request(AiCapability::Denoise, input_tile()))
            .await,
        Err(AiError::NotConfigured(_))
    ));
}

#[tokio::test]
async fn test_png_run_points_to_linear_api() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let provider = provider(model_path, linear_adapter(1));
    let request = AiRequest {
        capability: AiCapability::Denoise,
        image: None,
        parameters: serde_json::Value::Null,
        cancellation: CancellationToken::new(),
    };
    let error = provider.run(request).await.unwrap_err();
    assert!(error.to_string().contains("run_linear"));
}

#[tokio::test]
async fn test_run_unsupported_capability() {
    let provider = OnnxProvider::new();
    assert!(matches!(
        provider
            .run_linear(request(AiCapability::AutoTagging, input_tile()))
            .await,
        Err(AiError::UnsupportedCapability(_, AiCapability::AutoTagging))
    ));
}

#[tokio::test]
async fn test_run_cancelled() {
    let provider = OnnxProvider::new();
    let token = CancellationToken::new();
    token.cancel();
    let request = LinearAiRequest {
        capability: AiCapability::Denoise,
        tile: input_tile(),
        cancellation: token,
    };
    assert!(matches!(
        provider.run_linear(request).await,
        Err(AiError::Cancelled)
    ));
}

#[tokio::test]
async fn test_run_linear_identity() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let provider = provider(model_path, linear_adapter(1));
    let response = provider
        .run_linear(request(AiCapability::Denoise, input_tile()))
        .await
        .unwrap();
    assert_eq!(response.provider_id, "onnx-local");
    assert!(!response.was_remote);
    assert_samples_close(&response.tile, &input_tile());
    println!("identity inference runtime: {}", response.runtime.name());
}

#[tokio::test]
async fn test_run_linear_uses_configured_tiling() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let whole = provider(model_path.clone(), linear_adapter(1));
    let expected = whole
        .run_linear(request(AiCapability::Denoise, input_tile()))
        .await
        .unwrap();
    let tiled = provider(
        model_path,
        ModelAdapter {
            tile_size: Some(1),
            ..linear_adapter(1)
        },
    );

    let actual = tiled
        .run_linear(request(AiCapability::Denoise, input_tile()))
        .await
        .unwrap();

    assert_samples_close(&actual.tile, &expected.tile);
}

#[tokio::test]
async fn test_run_linear_reuses_cache_and_configure_clears_it() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let mut provider = provider(model_path, linear_adapter(1));

    for _ in 0..2 {
        provider
            .run_linear(request(AiCapability::Denoise, input_tile()))
            .await
            .unwrap();
    }
    assert_eq!(cache_stats(&provider.cache), (1, 1, 1));

    provider.configure(&ProviderConfig::default()).unwrap();
    assert_eq!(cache_stats(&provider.cache), (0, 0, 0));
}

#[tokio::test]
async fn test_run_linear_super_resolution() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("resize-x2.onnx");
    write_resize_x2(&model_path).unwrap();
    let provider = provider(model_path, linear_adapter(2));
    let response = provider
        .run_linear(request(AiCapability::SuperResolution, input_tile()))
        .await
        .unwrap();
    assert_eq!(response.provider_id, "onnx-local");
    assert!(!response.was_remote);
    assert_samples_close(&response.tile, &expected_tile(2));
    println!(
        "super-resolution inference runtime: {}",
        response.runtime.name()
    );
}

#[tokio::test]
async fn test_output_scale_mismatch_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let provider = provider(model_path, linear_adapter(2));
    let error = provider
        .run_linear(request(AiCapability::SuperResolution, input_tile()))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("expected"));
}

#[tokio::test]
async fn test_fixed_input_dimensions_are_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let model_path = dir.path().join("identity.onnx");
    write_identity(&model_path).unwrap();
    let adapter = ModelAdapter {
        input_dimensions: Some([4, 4]),
        ..linear_adapter(1)
    };
    let provider = provider(model_path, adapter);
    let error = provider
        .run_linear(request(AiCapability::Denoise, input_tile()))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("expects input 4x4"));
}

# AI Integration Spec Changes

## ADDED Requirements

### Requirement: ONNX Provider (tract)

The system SHALL provide an ONNX provider using the pure-Rust `tract`
inference engine. The provider SHALL support Denoise and SuperResolution
capabilities with user-configured ONNX model files. Inference SHALL run
entirely offline with no network communication.

#### Scenario: Denoise with ONNX model
- **WHEN** a user configures an ONNX denoise model and triggers Denoise
- **THEN** the image SHALL be processed by the ONNX model via tract
- **THEN** the result SHALL be returned as a PNG-encoded image
- **THEN** no network connection SHALL be made

#### Scenario: Missing model file
- **WHEN** the configured ONNX model file does not exist
- **THEN** the health check SHALL report the missing file path clearly

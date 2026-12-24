# AI Integration Spec Changes

## MODIFIED Requirements

### Requirement: Local Provider Support

The system SHALL support fully local AI inference using `candle`, `ort`, and/or
`tract` with `tract-wgpu`. Local providers SHALL operate entirely offline with no
network communication.

Local inference SHALL use GPU compute when a compatible GPU is available, as
required by the GPU compute spec. CPU inference SHALL only be a fallback when no
compatible GPU is available. An unsupported model or operator on an available
GPU SHALL produce an error rather than a silent CPU fallback.

Local image-to-image inference SHALL use a provider boundary that preserves
canonical linear sRGB `f32` samples, including negative and greater-than-one
values. Model-specific color encoding, primaries, and range conversions SHALL
be explicit. Silent clamping or quantization SHALL NOT occur; values outside a
model's declared representation SHALL produce a clear error. Encoded PNG
payloads used by vision-language providers are not canonical linear tiles and
SHALL be converted explicitly before entering this pipeline.

#### Scenario: Local denoise
- **WHEN** a user runs AI denoise with a local ONNX provider configured
- **THEN** the inference SHALL run on the user's hardware
- **THEN** no network connection SHALL be made
- **THEN** the result SHALL be returned as a rendered image or adjustment layer

#### Scenario: GPU-backed tract inference
- **WHEN** local ONNX inference is requested and a compatible wgpu adapter exists
- **THEN** `tract-wgpu` SHALL execute the model on the GPU
- **THEN** unsupported operators SHALL be reported instead of silently running
  part or all of the model on the CPU

#### Scenario: Linear samples cross the provider boundary
- **WHEN** image samples pass between the render pipeline and a local model
- **THEN** canonical samples SHALL remain linear sRGB `f32` without clamping
- **THEN** model-specific color and range transforms SHALL be explicit
- **THEN** unsupported values SHALL produce an error instead of silent clipping

## ADDED Requirements

### Requirement: Capability-Scoped Local Models

The system SHALL allow Denoise and SuperResolution to use different
user-selected local ONNX model files and adapter metadata through the same
provider. A capability-specific model configuration SHALL take precedence over
a shared fallback. Denoise adapters SHALL declare output scale 1; SuperResolution
adapters SHALL declare an output scale from 2 through 8. A scale that does not
match the requested capability SHALL produce a configuration error.

A provider health check SHALL load every configured model, validate its
input/output signature and selected runtime, and execute a representative
inference with adapter-valid samples before reporting the provider as available.
Missing files, invalid ONNX, unsupported tensor layouts, uncovered GPU
operators, execution failures, and output-contract violations SHALL be reported
clearly.

#### Scenario: Different models per capability
- **WHEN** Denoise and SuperResolution have different local model paths configured
- **THEN** each capability SHALL use its own configured model
- **THEN** a capability without a specific model MAY use the shared fallback

#### Scenario: Invalid local model
- **WHEN** a configured model is missing, invalid, or incompatible with the selected runtime
- **THEN** the health check SHALL report unavailable with the reason
- **THEN** the provider SHALL NOT be presented as a working option

#### Scenario: Runtime inference failure
- **WHEN** a prepared model cannot execute representative inference or its output violates the adapter contract
- **THEN** the health check SHALL report unavailable with the reason
- **THEN** the provider SHALL NOT be presented as a working option

#### Scenario: Capability and output scale mismatch
- **WHEN** a model adapter declares a scale that does not match the requested capability
- **THEN** the health check or inference request SHALL report a configuration error
- **THEN** no image result SHALL be returned

### Requirement: Prepared Model Cache

The system SHALL use a bounded least-recently-used cache for prepared local
inference pipelines. A cached pipeline SHALL be reused only when the capability,
model path and content hash, adapter metadata, input dimensions, resolved
runtime choice, and wgpu adapter identity all match. Runtime selection and
adapter identity SHALL be refreshed before every lookup. Reconfiguration SHALL clear the cache. Health checks SHALL
load current model bytes and SHALL NOT report availability from cached pipelines
alone.

#### Scenario: Repeated identical inference
- **WHEN** the same model content, capability, adapter, input shape, and runtime choice are requested again
- **THEN** the prepared pipeline SHALL be reused without parsing, optimizing, or recompiling the model

#### Scenario: Model or preparation input changes
- **WHEN** model content, capability, adapter metadata, input dimensions, or runtime choice changes
- **THEN** a stale prepared pipeline SHALL NOT be used

#### Scenario: Cached model becomes invalid
- **WHEN** a model file becomes invalid after its pipeline was cached
- **THEN** the health check SHALL report unavailable from the current file

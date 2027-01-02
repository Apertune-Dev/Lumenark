# Tasks: AI Denoise and Super-Resolution Inference Foundation

## Specification

- [x] Record foundation-first scope and supersedure of the CPU-first/PNG-only plan
- [x] Define capability-scoped model configuration and health validation
- [x] Define the canonical linear sRGB f32 tile and explicit model color transforms
- [x] Define GPU-first tract-wgpu selection with CPU fallback only when unavailable
- [x] Add the AI integration delta spec

## Engine spike

- [x] Add `tract-onnx` and `tract-wgpu` with license documentation
- [x] Generate tiny identity and fixed-×2 ONNX fixtures without external weights
- [x] Prove real ONNX loading and CPU inference
- [x] Prove wgpu transform, operator coverage, and actual GPU execution where available
- [x] Record unsupported operators and decide whether the alpha backend is viable (16 generated fixtures pass on CPU and wgpu; unsupported forms fail explicitly)

## Provider foundation

- [x] Add capability-scoped model paths and adapter metadata
- [x] Replace existence-only health checks with model/signature/runtime validation
- [x] Execute adapter-valid representative inference during health checks
- [x] Implement real offline inference for Denoise and SuperResolution
- [x] Validate input/output layout, dimensions, scale, and cancellation
- [x] Add the canonical linear sRGB f32 tile contract without silent clamping
- [x] Add explicit model-boundary color transforms and out-of-range errors
- [x] Test negative/above-white samples, alpha, invalid models, and output shapes
- [x] Update `docs/dependencies.md` and the roadmap accurately
- [x] Add bounded prepared-model caching with content-based invalidation and fresh health checks
- [x] Add halo-aware, scale-aware tiling with whole-versus-tiled tests
- [x] Support direct PixelShuffle through a public CRD-equivalent axis expansion
- [x] Support tested opset-11/13 Pad modes through public typed padding and in-memory initializer normalization; reject negative pads, axes, and shared initializers explicitly
- [x] Execute the authorized ONNX Model Zoo ×3 graph on CPU and wgpu with independent raw-weight output checks; record its fixed 224×224 spatial input, one-channel YCbCr needs, and decomposed PixelShuffle

## Deliberately deferred

These are about models that users choose. The app removes noise and enlarges photos with own networks (ADR-057, 060, 072).

- [ ] Validate real super-resolution models using direct PixelShuffle or DepthToSpace CRD/DCR exports
- [ ] Specify and implement one-channel YCbCr/chroma resizing and fixed-spatial tiling for the validated ONNX Model Zoo graph
- [ ] App registration, settings exposure, and AI operation buttons
- [ ] Develop-layer representation and dimension-changing super-resolution edits
- [ ] Export workflow integration and batch processing
- [ ] Real-model tiling validation and performance work
- [ ] Real-model commercial-output review before any future distribution

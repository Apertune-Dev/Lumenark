# Tasks: ONNX Provider (tract)

> **Superseded follow-up:** The unchecked tasks below are replaced by
> `openspec/changes/ai-denoise-super-resolution/tasks.md`. Do not implement the
> old CPU-only or PNG color path. Checked items describe the historical
> foundation, not current app registration.

- [x] Implement `OnnxProvider` in `lumenark-services`
- [x] Support Denoise and SuperResolution capabilities
- [x] Model path configuration via ProviderConfig
- [x] Health check: verifies model file exists
- [x] Register provider at app startup
- [x] Tests: provider info, configuration, health check, error handling (10 tests)
- [x] Update OpenSpec tasks

## Deferred (follow-up PRs)

- [ ] Add `tract-onnx` dependency and implement actual inference
- [ ] PNG decode → NCHW f32 tensor conversion
- [ ] ONNX inference via tract
- [ ] Output tensor → PNG encode conversion
- [ ] Provider config UI (model path picker in settings)

## Archived

Replaced by [`ai-denoise-super-resolution`](../../ai-denoise-super-resolution/), so its requirements were not added to the specs.

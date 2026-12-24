# Tasks: User-Initiated AI Model Downloads

## Specification

- [x] Define curated catalog, explicit consent, privacy, and no-auto-update requirements
- [x] Design verified streaming, atomic no-replace storage, and executable health checks
- [x] Keep workflow logic in services and settings widgets in the app
- [x] Clarify the model-download scope in `ai-denoise-super-resolution`
- [ ] Review and approve this change before implementation

## Real-model dependencies

- [ ] Obtain RealPLKSR ×2 locally and record its exact hash and license evidence
- [ ] Inspect and execute its actual ONNX graph on CPU and available wgpu
- [ ] Approve and implement required fixed-spatial tiling and adapter changes
- [ ] Register the ONNX provider and pass final-path executable health checks
- [ ] Complete and document commercial-output and software-distribution reviews

## Generic download manager

- [ ] Add catalog/domain types and validation tests
- [ ] Add the reviewed HTTPS streaming transport and redirect policy
- [ ] Implement exact size/BLAKE3 verification, progress, and cancellation
- [ ] Implement temporary-file cleanup and atomic no-replace finalization
- [ ] Integrate parse and executable health checks before provider selection
- [ ] Add or update dependencies and `docs/dependencies.md` when implementing

## Settings

- [ ] Add model source/license/destination consent UI
- [ ] Add asynchronous progress, error, and cancellation UI
- [ ] Persist selected path and acknowledged hash without storing weights
- [ ] Preserve the previous working selection on every failure
- [ ] Enable a real catalog entry only after all dependencies above pass

## Verification and documentation

- [ ] Test success and every failure path without external network downloads
- [ ] Update `docs/ai-integration.md` and `docs/roadmap.md` with actual status
- [ ] Run formatting, workspace clippy, all workspace tests, and OpenSpec validation
- [ ] Archive this change only after the delta is merged into the main specs

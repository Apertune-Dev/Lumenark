# Tasks: User-Initiated AI Model Downloads

## Specification

- [x] Define curated catalog, explicit consent, privacy, and no-auto-update requirements
- [x] Design verified streaming, atomic no-replace storage, and executable health checks
- [x] Keep workflow logic in services and settings widgets in the app
- [x] Clarify the model-download scope in `ai-denoise-super-resolution`
- [x] Review and approve this change before implementation

## Real-model dependencies

- [ ] Obtain RealPLKSR ×2 locally and record its exact hash and license evidence (tool downloads are blocked; a user-provided file is required)
- [ ] Inspect and execute its actual ONNX graph on CPU and available wgpu
- [ ] Approve and implement required fixed-spatial tiling and adapter changes
- [ ] Register the ONNX provider and pass final-path executable health checks
- [ ] Complete and document commercial-output and software-distribution reviews

## Generic download manager

- [x] Add catalog/domain types and validation tests
- [x] Add the reviewed HTTPS streaming transport and redirect policy
- [x] Implement exact size/BLAKE3 verification, progress, and cancellation
- [x] Implement private staging, identity-checked cleanup, and atomic no-overwrite finalization
- [x] Disable destructor cleanup, set and read back Unix mode 0700, and fail closed before staging where owner-only staging is not implemented
- [x] Use descriptor-relative Unix creation, no-replace persistence, and identity-checked directory cleanup; clean up staging and finalized files before resuming staged-validation panics
- [x] Integrate parse and executable health checks before provider selection
- [x] Keep the download API crate-private until a compiled curated registry exists
- [x] Expose the public application boundary now that a compiled curated registry exists
- [x] Cover metadata/destination consent, pathname replacement, stalls, privacy, and terminal progress with regression tests
- [x] Add or update dependencies and `docs/dependencies.md` when implementing
- [ ] Resolve or explicitly accept the residual pathname check/use and check/remove hardening before enabling a real entry
- [x] Design worker-process forcible termination if blocked filesystem or native ONNX calls must be interruptible (design documented in `design.md`; implementation deferred until observed need)
- [x] Implement a native owner-only Windows ACL, and validate it with the tests on Windows in CI
- [ ] Validate the no-replace rename on the filesystems that users have before enabling a real entry. The tests of the pipeline cover those of the CI runners. Network drives were not tried, and unsupported operations fail

## Settings and application boundary

- [x] Add a compiled curated catalog and a public application boundary that only accepts its enabled entries
- [x] Add model source/license/destination consent UI
- [x] Add asynchronous progress, error, and cancellation UI
- [x] Persist selected path and acknowledged fingerprint/hash without storing weights
- [x] Preserve the previous working selection on every failure
- [x] Try consent, progress, cancellation, failure, and a restart in the running app, with a temporary test model on Linux. Without an enabled entry, users see only its name
- [ ] Check the health of a downloaded model again before it is used after a restart. Nothing uses downloaded models yet
- [ ] Enable a real catalog entry only after all dependencies above pass. Then also add a row to `docs/feature-map.md`, and checks by hand on Windows and macOS to `docs/release-checklist.md`

## Verification and documentation

- [x] Test success, failure, cancellation, stall, replacement, permissions, symlink swaps, panics, and cleanup-failure paths without external network downloads. The pipeline tests also run on Windows
- [x] Update `design.md`, `docs/dependencies.md`, and `docs/roadmap.md` with actual status and residual limits
- [x] Complete the independent re-review and address its findings (final review found no remaining contradictions)
- [x] Run formatting, workspace clippy, all workspace tests, and OpenSpec validation after the descriptor-backend fixes
- [ ] Archive this change only after the delta is merged into the main specs

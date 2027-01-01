# Proposal: User-Initiated AI Model Downloads

## Status

Approved by the user. Implementation is tracked in `tasks.md`. The compiled
curated catalog, public application boundary, settings UI (consent dialog,
progress, cancellation), and settings persistence are implemented. Real
catalog entries remain disabled until their dependencies pass (real-model
graph validation, tiling, license review). Unix staging is owner-only;
Windows fails closed before staging until a native ACL implementation is
approved and validated.

## Summary

Add a curated model catalog and an explicit download workflow in AI settings.
Users SHALL be able to inspect a model's source, version, size, license, and
destination, then download it with progress and cancellation. Lumenark SHALL
verify the exact bytes and execute the model's health check before making it
available to a provider.

The initial candidate is **RealPLKSR ×2** from Darktable's ONNX repository.
It is not enabled by this proposal: its real graph still needs local validation,
fixed-spatial tiling and provider integration, and its commercial-output review
must be completed and documented.

## Why

Users currently have to find model files, assess their licenses, choose safe
storage, and configure paths themselves. A settings workflow can make that
process clearer and safer, but only if it does not hide network activity,
overwrite files, or offer models that the application cannot run.

Real-model validation also showed that a model card is not enough: actual graph
signatures and operators determine whether Lumenark can use the file. Download
and provider enablement therefore need to be separate, verifiable steps.

## What changes

- Define reviewed catalog entries with capability, version, HTTPS source,
  exact byte length, BLAKE3 hash, license evidence, and model adapter metadata.
- Require explicit consent before each model/version download and show its
  destination and commercial-output license information.
- Stream downloads asynchronously with progress and cancellation, verified
  size/hash, private same-filesystem staging, and atomic no-overwrite finalization.
- Run the same executable health check used by local providers before selecting
  the downloaded model.
- Persist only settings such as the selected path and acknowledged hash, never
  model weights in the repository or settings file.
- Prohibit background downloads, automatic updates, arbitrary unreviewed URLs,
  and silent replacement of existing models.

## Out of scope

- Bundling model weights or committing downloaded models
- Automatic downloads, update checks, or an uncurated model zoo
- Arbitrary user-supplied download URLs in the initial change
- Model-specific adapter, fixed-spatial tiling, Develop-layer, export, or AI
  operation-button implementation; these are dependencies or follow-up changes
- Claiming that RealPLKSR or any other candidate works before its real graph
  passes CPU/wgpu and adapter validation

## Relationship to other changes

This supersedes only the blanket model-download exclusion in
`ai-denoise-super-resolution`. Automatic downloads and uncurated model sources
remain excluded. The commercial-output policy in `commercial-use-output` and
the executable health-check requirements in `ai-denoise-super-resolution`
remain binding.

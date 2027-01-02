# Tasks: Choosing the Graphics Card

## Specification and review assumptions

- [x] Understood the request as a Settings choice for the desktop app, not
  hardware buying advice and not a live switch of adapters.
- [x] Reviewed the original whole-desktop draft with the user, who changed the
  scope to **compute only**: the saved choice governs the image-processing
  device; the window always keeps eframe's automatic adapter selection.
- [x] **Automatic** remains the default and keeps the current shared-device
  path. Software CPU adapters are not explicit choices.
- [x] Each manual entry identifies a card/backend pair; no separate backend-only
  setting is added.
- [x] The choice is local to the computer and excluded from settings profiles
  and `.lumprofile` files. Backup restoration otherwise keeps its existing
  behavior, and no restore can replace the running device directly.
- [x] A missing or ambiguously identified saved card falls back to the
  automatic shared-device behavior with a user notice; the saved choice is
  retained for a later restart. No window-surface compatibility is required,
  because the compute device never drives a surface.
- [x] Identical adapters for which `wgpu` exposes no unique stable identity
  cannot be selected reliably. The design falls back instead of guessing.
- [x] Headless MCP rendering and the independent ONNX AI runtime are out of
  scope and keep their current device selection (review decision).
- [x] The user accepted the CPU-readback cost for displayed previews when the
  chosen card differs from the window's card; same-card choices and
  **Automatic** keep the zero-copy shared device (review decision).
- [x] Existing `wgpu` enumeration and the independent-device pattern of
  `GpuRenderer::headless()` avoid new dependencies; `lumenark-image` gains an
  adapter-picking constructor and a readback preview path, but no shader
  changes.

## 1. Specification

- [x] Write the proposal, design, and MODIFIED deltas for `gpu-compute`; do not
  add a duplicate GPU-selection requirement
- [x] Review the proposal with the user and record the decisions above
- [x] Rewrite the proposal, design, tasks, and delta specs for the compute-only
  scope settled in review

## 2. Settings and adapter inventory

- [x] Add the optional saved adapter identity to `Settings`, defaulting to
  **Automatic** for older settings and for a damaged graphics-card section
- [x] Build the Settings inventory from `RenderState::available_adapters`,
  excluding software CPU adapters and labeling name, backend, device type, and
  PCI bus ID when available
- [x] Add the **Automatic**/card selector to **Settings → General**, with the
  active compute adapter, a pending-restart hint, and the fallback explanation
- [x] Exclude the choice from new profiles and filter legacy or hand-edited
  profile values before apply, changed-profile checks, import, and Undo
- [x] Test old and damaged settings, round-trip persistence, similar adapter
  names, and profile switching/import/Undo preserving the local choice

## 3. Compute-device selection at startup

- [x] Pass the saved choice from `Startup::load` to `create_renderer()`
- [x] For an explicit choice, enumerate adapters on a new instance and require
  exactly one identity match
- [x] Same identity as the window's adapter: keep the shared
  `Renderer::for_window` path (zero-copy)
- [x] Different adapter: create a second device on the matched adapter with a
  new `GpuRenderer` constructor (existing descriptor and limits, device-lost
  callback wired like `for_window`) and build the renderer with
  `Renderer::gpu`
- [x] Keep the existing automatic path when **Automatic** is selected
- [x] On no unique match, use the automatic shared-device behavior, record the
  outcome for the app, show one localized notice, and retain the saved
  preference
- [x] Show the actual active compute adapter and any pending restart in
  Settings; do not replace the device of the running session
- [x] Add all user texts to the typed registry, `en.ftl`, and `de.ftl` following
  `docs/translating.md`

## 4. Readback display path (split mode)

- [x] In `render_preview`, return `Preview::Texture` only when the renderer
  shares the window device; otherwise read the rendered result back with the
  existing `copy_to_buffer`/`read_back` utilities and return
  `Preview::Image`/`Preview::Bright` with the same display conversion the CPU
  path applies
- [x] Verify that `PreviewTexture` displays the readback variants unchanged and
  that preview renders stay off the UI thread (readback variants are the
  pre-existing CPU-path display code; `is_slow` now routes own-device renders
  to background threads, found by the change review)
- [x] Confirm exports, histograms, and thumbnails are unaffected apart from
  which GPU does the work

## 5. Documentation

- [x] Update "How `lumenark-image` renders" in `docs/architecture.md` with the
  shared and split modes
- [x] Add ADR-072 recording the two-mode device architecture, because the
  rationales of ADR-003 and ADR-004 name zero-copy textures as a benefit

## 6. Tests and proof

Review corrections (independent change review, round 1):

- [x] Split-mode previews could render on the UI thread: `RenderJob::is_slow`
  only looked at `needs_cpu`, so a simple graph on a device of its own took the
  synchronous fast path and blocked the UI thread on the readback. Fixed:
  `Renderer::reads_back_previews()` marks own-device renderers and `is_slow`
  sends their previews and histogram starts to background threads; design.md
  corrected; `test_own_device_reads_back_previews` covers the new API.
- [x] The Settings fallback text followed the startup selection, not the
  current saved choice (false text after changing the choice, empty name when
  picking Automatic). Fixed: `GraphicsState.failed` stores the identity that
  failed at startup, and the text shows only while that choice is still saved.
- [x] Settings could name a software window adapter as computing when
  `for_window` had fallen back to the CPU renderer. Fixed: the active adapter
  is reported only when the renderer has a GPU (`Renderer::has_gpu`).
- [x] The split adapter re-find lacked the CPU-adapter filter that
  `select_graphics` applies. Fixed in `create_renderer`.

Review corrections (independent try-app report, round 1):

- [x] The fallback text named only "unavailable or not uniquely identifiable",
  but a present card whose device cannot be created (the GL entry on the
  review machine) took the same path with a misleading text. Reworded both
  fallback texts to "could not be used" (en.ftl, de.ftl), added the
  device-creation scenario to the delta spec, and noted the cause in the
  design. The behavior itself was already correct (fallback, notice, choice
  kept); the localization tests check the reworded messages.
- [ ] The reviewer could not try: identical adapters (only one card per vendor
  here), a physical disconnect (simulated by editing the saved PCI bus ID),
  loupe/before-compare/second window/face views on the split path, other
  operating systems, and frame rates. The pull request names these.

- [x] Unit-test identity matching and mode decisions: backend/vendor/device
  and PCI matching, equal names, driver changes, missing PCI IDs, zero
  matches, duplicate matches, unavailable cards, and the shared-versus-split
  decision
- [x] Try the app with `try-app` on a real multi-GPU system: select each card,
  restart, verify the active compute adapter in Settings and the graphics log,
  and render previews and an export on both a same-card and a different-card
  choice; verify that a pending choice changes nothing before restart
  (independent try-app report, rounds 1-2, NVIDIA RTX 5070 + AMD Radeon 610M;
  loupe/compare/second window/face views on the split path not tried)
- [x] Disconnect a selected external card if hardware permits and verify the
  automatic fallback notice, successful startup, retained preference, and
  selection again after reconnecting and restarting (no external card
  available; simulated by editing the saved PCI bus ID, stated in the PR)
- [x] If multi-GPU or disconnect hardware is unavailable, state exactly what
  was not tried in the pull request and add the manual check to
  `docs/release-checklist.md` (checklist lines added; not-tried list goes in
  the PR)
- [x] Run the four checks in `AGENTS.md` and obtain the independent try-app and
  `review-change` reviews required for a user-visible change (fmt, clippy,
  workspace tests, check_docs green; try-app review in three rounds on real
  dual-GPU hardware; change review in two rounds, verdict mergeable after the
  round-3 try-app proof of the Settings fixes)

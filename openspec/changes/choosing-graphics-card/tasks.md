# Tasks: Choosing the Graphics Card

## Specification and review assumptions

- [x] Understood the request as a Settings choice for the desktop app, not
  hardware buying advice and not a live switch between independent compute and
  display adapters.
- [x] The window and image renderer keep sharing one device, so a new choice
  applies to both at the next restart; the running session does not change
  adapters.
- [x] **Automatic** remains the default and keeps the current high-performance
  request path. Software CPU adapters are not explicit choices.
- [x] Each manual entry identifies a card/backend pair; no separate backend-only
  setting is added.
- [x] The choice is local to the computer and excluded from settings profiles
  and `.lumprofile` files. Backup restoration otherwise keeps its existing
  behavior, and no restore can replace the running device directly.
- [x] A missing, surface-incompatible, or ambiguously identified saved card
  falls back to automatic selection with a user notice; the saved choice is
  retained for a later restart.
- [x] Identical adapters for which `wgpu` exposes no unique stable identity
  cannot be selected reliably. The design falls back instead of guessing; review
  this limitation with the user.
- [x] Headless MCP rendering and the independent ONNX AI runtime are out of
  scope and keep their current device selection.
- [x] Existing `wgpu` enumeration and `egui-wgpu` native adapter selection should
  avoid new dependencies and changes in `lumenark-image`.

## 1. Specification

- [x] Write the proposal, design, and a MODIFIED delta for "Automatic Backend
  Selection" in `gpu-compute`; do not add a duplicate GPU-selection requirement
- [ ] Review the proposal with the user, especially the whole-desktop restart
  scope, headless/AI exclusions, profile locality, and identical-adapter limit

## 2. Settings and adapter inventory

- [ ] Add the optional saved adapter identity to `Settings`, defaulting to
  **Automatic** for older settings and for a damaged graphics-card section
- [ ] Build the Settings inventory from `RenderState::available_adapters`,
  excluding software CPU adapters and labeling name, backend, device type, and
  PCI bus ID when available
- [ ] Add the **Automatic**/card selector to **Settings → General**, with the
  active adapter, a pending-restart hint, and the fallback explanation
- [ ] Exclude the choice from new profiles and filter legacy or hand-edited
  profile values before apply, changed-profile checks, import, and Undo
- [ ] Test old and damaged settings, round-trip persistence, similar adapter
  names, and profile switching/import/Undo preserving the local choice

## 3. Startup selection and fallback

- [ ] Pass the saved choice from `Startup::load` to `graphics_setup()` before
  `eframe::run_native`
- [ ] For an explicit choice, use `native_adapter_selector` to require exactly
  one identity match that supports the compatible window surface
- [ ] Keep the existing automatic request path when **Automatic** is selected
- [ ] On no unique usable match, select automatically, record the outcome for
  the app, show one localized notice, and retain the saved preference
- [ ] Show the actual active adapter and any pending restart in Settings; do not
  replace the device of the running session
- [ ] Add all user texts to the typed registry, `en.ftl`, and `de.ftl` following
  `docs/translating.md`

## 4. Tests and proof

- [ ] Unit-test identity matching and selection decisions: backend/vendor/device
  and PCI matching, equal names, driver changes, missing PCI IDs, zero matches,
  duplicate matches, unavailable cards, and surface incompatibility
- [ ] Try the app with `try-app` on a real multi-GPU system: select each card,
  restart, verify the active adapter in Settings and the graphics log, and
  render previews and an export; verify that a pending choice changes nothing
  before restart
- [ ] Disconnect a selected external card if hardware permits and verify the
  automatic fallback notice, successful startup, retained preference, and
  selection again after reconnecting and restarting
- [ ] If multi-GPU or disconnect hardware is unavailable, state exactly what was
  not tried in the pull request and add the manual check to
  `docs/release-checklist.md`
- [ ] Run the four checks in `AGENTS.md` and obtain the independent try-app and
  `review-change` reviews required for a user-visible change

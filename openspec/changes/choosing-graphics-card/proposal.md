# Proposal: Choosing the Graphics Card

**Status: reviewed**

## Why

On a computer with integrated and discrete graphics, or with more than one
discrete card, automatic selection can choose a card that the user does not
want Lumenark to compute on. The user may want a particular discrete card for
photo processing, or may want to leave a card free for another application.
The `gpu-compute` spec already says that the user can select a specific GPU in
settings, but the desktop has no such control: the image renderer shares the
window's device, and eframe selects that adapter automatically.

## What Changes

1. **Automatic remains the default** — the General page of Settings gains a
   graphics-card choice with **Automatic** and the hardware adapters reported
   by `wgpu`. Entries show the card name and enough backend and device
   information to distinguish similar names. Software CPU adapters are not
   manual choices.
2. **The choice governs image processing only** — the saved card selects the
   device that performs previews, histograms, thumbnails, and exports. The
   window keeps its automatically selected adapter; the choice never changes
   which card draws the user interface.
3. **One device when the cards match, a copy when they do not** — if the
   chosen card is the same physical adapter as the window's, the renderer
   shares the window device and previews stay zero-copy. If it is a different
   card, image processing runs on a second, independent device, and displayed
   results cross to the window device through a CPU readback, because `wgpu`
   cannot copy textures between devices. Exports, histograms, and thumbnails
   already read back to the CPU today; only the GPU doing the work changes for
   them. Interactive previews on a different-card choice may update more
   slowly than the performance targets, which continue to apply to
   **Automatic** and same-card choices.
4. **The user can choose a card** — the choice is saved on this computer and
   applies at the next start. Settings shows which card computes now and says
   when a new choice is waiting for a restart. Changing the choice does not
   replace the device of a running session.
5. **A missing card never prevents startup** — if the saved card is
   unavailable or cannot be identified uniquely, Lumenark computes on the
   window's device as today and tells the user. The saved choice is kept, so
   reconnecting the card and restarting can select it again.
6. **The choice stays local** — settings profiles and `.lumprofile` files do
   not capture, import, or apply it.

## Out of Scope

- Switching adapters while the app is running.
- Applying the choice to the headless MCP renderer or the ONNX AI runtime;
  both keep their current device selection (review decision).
- A separate backend-only setting. Each adapter entry includes its backend, so
  choosing an entry chooses both the card and that backend.
- Offering software CPU adapters as explicit graphics-card choices. Automatic
  selection and the existing CPU fallback are unchanged.
- GPU-to-GPU texture copies; `wgpu` exposes none, so the CPU readback is the
  only bridge between two devices.

## Impact

- **Specs:** modifies "Automatic Backend Selection" in `gpu-compute` with the
  Settings workflow, the compute-only scope, the shared-versus-split device
  modes, restart behavior, stable identity, local persistence, and fallback
  scenarios. It also scopes the Apple Silicon zero-copy scenario and the
  interactive performance targets to shared-device rendering. No second
  GPU-selection requirement is added.
- **Code:** `lumenark-app` (`main.rs`, `app.rs`, `settings.rs`,
  `settings/window.rs`, `settings/profiles.rs`) gains the saved choice,
  adapter inventory, Settings control, and the startup selector;
  `lumenark-image` (`gpu/mod.rs`, `renderer.rs`) gains an adapter-picking
  device constructor and the readback preview path. No shader changes.
- **Settings:** older settings default to **Automatic**. The saved identity
  belongs to this computer, not to a settings profile.
- **Localization:** new texts in `en.ftl` and `de.ftl` for the choice, restart
  hint, active card, and fallback notice.
- **Dependencies:** none expected.
- **Documentation:** `docs/architecture.md` describes the shared-device
  rendering as the only mode today; it gains the split mode. A new ADR records
  the two-mode device architecture, because the rationales of ADR-003 and
  ADR-004 name zero-copy textures as a benefit.
- **Non-destructive guarantee:** unchanged. Adapter selection changes no
  photo, edit, catalog entry, or original file.

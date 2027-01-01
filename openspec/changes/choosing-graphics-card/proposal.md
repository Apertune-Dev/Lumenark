# Proposal: Choosing the Graphics Card

**Status: draft**

## Why

On a computer with integrated and discrete graphics, or with more than one
discrete card, automatic selection can choose a card that the user does not
want Lumenark to use. The user may want a particular discrete card for photo
processing, or may want to leave it free for another application. The
`gpu-compute` spec already says that the user can select a specific GPU in
settings, but the desktop has no such control: window creation by default
requests a high-performance adapter, and the image renderer shares that
adapter's device.

## What Changes

1. **Automatic remains the default** — the General page of Settings gains a
   graphics-card choice with **Automatic** and the hardware adapters reported
   by `wgpu`. Entries show the card name and enough backend and device
   information to distinguish similar names. Software CPU adapters are not manual choices.
2. **The user can choose a card** — the choice is saved on this computer and
   applies at the next start. Settings shows which card is active now and says
   when a new choice is waiting for a restart.
3. **One choice covers the desktop renderer** — because the window and the
   image renderer share one device, the selected adapter draws the window and
   performs previews, histograms, and exports. Changing the choice does not
   replace the device of a running session.
4. **A missing card never prevents startup** — if the saved card is
   unavailable, cannot drive the window, or cannot be identified uniquely,
   Lumenark uses automatic selection and tells the user. The saved choice is
   kept, so reconnecting the card and restarting can select it again.
5. **The choice stays local** — settings profiles and `.lumprofile` files do
   not capture, import, or apply it.

## Out of Scope

- Switching adapters while the app is running, or using different adapters for
  the window and for image processing. Textures cannot be shared between
  independent `wgpu` devices without a new copy path.
- A separate backend-only setting. Each adapter entry includes its backend, so
  choosing an entry chooses both the card and that backend.
- The headless MCP renderer and the independent ONNX AI runtime; their device
  selection remains unchanged in this change.
- Offering software CPU adapters as explicit graphics-card choices. Automatic
  selection and the existing CPU fallback are unchanged.

## Impact

- **Specs:** modifies "Automatic Backend Selection" in `gpu-compute` with the
  Settings workflow, restart behavior, stable identity, local persistence, and
  fallback scenarios. No second GPU-selection requirement is added.
- **Code:** `lumenark-app` (`main.rs`, `settings.rs`, `settings/window.rs`, and
  `settings/profiles.rs`) gains the saved choice, adapter inventory, Settings
  control, and startup selector. Existing `wgpu` enumeration and the native
  adapter selector of `vendor/egui-wgpu` should be sufficient; no change to
  `lumenark-image` is expected for the desktop renderer.
- **Settings:** older settings default to **Automatic**. The saved identity
  belongs to this computer, not to a settings profile.
- **Localization:** new texts in `en.ftl` and `de.ftl` for the choice, restart
  hint, active card, and fallback notice.
- **Dependencies:** none expected.
- **Non-destructive guarantee:** unchanged. Adapter selection changes no photo,
  edit, catalog entry, or original file.

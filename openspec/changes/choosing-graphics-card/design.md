# Design: Choosing the Graphics Card

## The current startup and rendering path

- `Startup::load` in `crates/lumenark-app/src/app.rs` reads the settings before
  `eframe::run_native`, so the saved card can be passed to
  `graphics_setup()` in `crates/lumenark-app/src/main.rs` without a second
  settings load.
- The default `WgpuSetupCreateNew` currently reads
  `wgpu::PowerPreference::from_env()` and falls back to
  `wgpu::PowerPreference::HighPerformance`. Its
  `native_adapter_selector` receives the enumerated adapters and the
  compatible window surface, which is the existing extension point for an
  explicit choice.
- `RenderState::available_adapters` contains the adapters enumerated with the
  same instance and backend configuration. Settings can use this inventory
  instead of creating an unrelated instance whose choices might differ.
- `create_renderer()` in `app.rs` passes the window's device and queue to
  `Renderer::for_window`. GPU textures are then displayed without a copy.
  `GpuRenderer::headless()` is a separate path used without a window.

## One adapter for the desktop session

The choice applies to the whole desktop `wgpu` device: the egui window and all
image rendering that shares it. A design with one card for the window and
another for compute was considered and rejected for this change. Independent
adapters cannot consume each other's textures directly; every preview would
need a cross-device copy, and the existing preview, loupe, second-window, and
thumbnail paths would all have to participate.

The new choice is therefore saved immediately but applied only during the next
window creation. The running session keeps its current adapter, and Settings
explains that a restart is required. It also shows the active adapter so the
result after a restart is visible rather than inferred from the saved choice.

Automatic mode leaves the existing high-performance request path unchanged.
Headless MCP rendering and ONNX inference have their own runtimes and are not
silently included in this desktop setting.

## Adapter inventory and labels

The General page of Settings lists hardware adapters from
`RenderState::available_adapters`, not software adapters whose `device_type`
is `Cpu`. Each entry shows:

- the adapter name supplied by the driver;
- the backend (`Vulkan`, `Metal`, `Dx12`, or `Gl`), because the same physical
  card can appear once per backend;
- the device type, such as discrete or integrated, and the PCI bus ID when
  available, to distinguish equal or similar names.

The backend is technical information, not a second setting. Selecting an entry
selects that exact card/backend pair. Surface compatibility is checked again by
the startup selector, because an enumerated adapter is not necessarily able to
drive every window surface. An incompatible saved choice follows the fallback
below instead of preventing startup.

## Stable saved identity

A display name alone is not a safe persisted identity: two cards can have the
same name, and a driver update can change the name. The settings value stores
the display name for the UI together with the identity exposed by
`wgpu::AdapterInfo`:

- backend, vendor ID, and device ID;
- PCI bus ID when the backend supplies one;
- the adapter name as an additional discriminator when no PCI bus ID exists.

Driver name and driver info are deliberately not part of the identity. Matching
requires exactly one compatible adapter. Zero matches means that the card is
unavailable; more than one means that `wgpu` did not expose enough information
to distinguish identical cards. Both cases fall back rather than guessing.
This is a known limit for identical adapters on platforms without a unique bus
or device identifier. Without a PCI bus ID, a driver update that changes the
adapter name also causes a safe fallback rather than a risky match.

Missing settings mean **Automatic**. A damaged graphics-card section also
means **Automatic** without discarding unrelated settings.

## Selection and fallback at startup

For an explicit choice, `native_adapter_selector` filters the enumerated
adapters by the saved identity and by support for the compatible surface. A
single match is cloned and returned to `egui-wgpu`, which then creates the
device with the existing Lumenark descriptor and limits.

If there is no unique usable match, the selector uses the automatic preference
rules on the usable adapters and records that fallback occurred. Startup must
not return an adapter-selection error for a disconnected or incompatible saved
card. The app reads the selection outcome after window creation, reports the
fallback once through the existing status-message path, and keeps the saved
preference unchanged. If the card returns, the next restart tries it again.

With **Automatic**, no custom selector is installed and current behavior is
preserved, including the existing CPU fallback when no hardware adapter is
usable.

## Settings scope and restoration

The choice belongs to the computer. New settings profiles exclude it, and the
profile apply/check paths remove legacy or hand-edited copies from the settings
map before deserializing that map into `Settings`, as they already do for the
local language preference. Undo of
a profile switch preserves the current card choice. Profile import and
export therefore cannot move a hardware choice to another computer.

Changing profiles or restoring settings never replaces the device of the
running session in any case. Backup restoration otherwise keeps its existing
settings behavior; a restored but unusable card choice is handled by the same
startup fallback.

## Localization and tests

New user text goes into `en.ftl` and `de.ftl` and the typed message registry,
following `docs/translating.md`. Adapter names, backend names, and PCI IDs are
values supplied by the system, not translated fragments.

Unit tests factor identity matching and fallback decisions away from real
hardware: old and damaged settings, persistence, equal names on different
backends, driver-information changes, missing PCI IDs, duplicate identities,
missing cards, and surface-incompatible cards. Profile tests prove that new and legacy
profiles cannot change the choice.

A try-app pass needs a real multi-GPU system: choose each card, restart, and
verify the active adapter in Settings and in the graphics log while rendering a
photo. Also check that a pending choice does not switch the running session,
and disconnect an external card if available to prove automatic fallback. If
that hardware is unavailable, the pull request must say that multi-GPU behavior
was not tried and add the manual check to `docs/release-checklist.md`.

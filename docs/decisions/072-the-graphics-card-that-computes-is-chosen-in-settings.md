# ADR-072: The Graphics Card That Computes Is Chosen in Settings

**Status:** Accepted
**Date:** 2027-01

## Context
On a computer with several graphics cards, automatic selection can choose a card that the user does not want
Lumenark to compute on. The `gpu-compute` spec already allowed a manual choice, but the desktop had no control
for it. The rationales of ADR-003 and ADR-004 name zero-copy textures between the window and the image
pipeline as a benefit of the shared stack, so a change here needs a decision of its own.

## Decision
1. **The window keeps its automatically selected adapter.** Settings → General offers **Automatic** and the
   hardware adapters that `wgpu` reports, with name, backend, device type, and PCI bus ID when available.
   Software adapters are not choices
2. **The choice selects only the device that renders photos.** It is saved on this computer, excluded from
   settings profiles and `.lumprofile` files, and applies at the next start. A running session never changes
   its device
3. **The same card shares the window's device.** When the choice is Automatic or names the window's own card,
   the renderer keeps the window's device, and previews are shown without copies, as ADR-003 and ADR-004
   describe
4. **A different card gets a second device, and previews cross through the CPU.** `wgpu` cannot copy textures
   between devices, so displayed results are read back and uploaded to the window's device. Exports,
   histograms, and thumbnails already read back today. Interactive previews on a different-card choice may
   update more slowly than the performance targets
5. **A saved card is identified by backend, vendor ID, device ID, and PCI bus ID when the backend supplies
   one, otherwise by name.** Driver name and info are not part of the identity. No unique match means
   automatic selection with a notice, never a guess; the saved choice is kept
6. **The headless MCP renderer and the ONNX AI runtime keep their own device selection**

## Alternatives Considered
- **One choice for the window and compute:** Rejected in review. The user wants the choice to govern image
  processing only, and the window to stay on the automatic adapter
- **Separate adapters for window and compute with GPU-to-GPU copies:** `wgpu` exposes no cross-device texture
  copy; the CPU readback is the only portable bridge
- **Guessing between identical adapters:** Two identical cards without a unique bus ID cannot be told apart,
  so the app falls back instead

## Consequences
- `docs/architecture.md` describes both rendering modes
- Interactive previews on a different-card choice pay a CPU readback per displayed frame
- The `gpu-compute` spec scopes its zero-copy and performance scenarios to shared-device rendering

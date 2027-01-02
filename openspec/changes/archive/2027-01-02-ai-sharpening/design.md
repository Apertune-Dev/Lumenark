# Design: AI Sharpening

See ADR-073 for the reasons.

- **Core:** `Sharpening::ai` has the amount and the number of the network, so it is a part of the adjustments of the background and of layers.
  The version of the edit format is 29
- **Image:** `Photo::sharpened` makes a sharp version of the photo, and `Photo::with_sharper` attaches it. `Step::AiSharpen` is the first step of
  a group of adjustments. It compares the light of both versions at the same place, with the same lens, crop, repairs, and size, and multiplies
  the edited color by the difference. Without a sharp version, the step is left out
- **Services:** `develop/ai_sharpen.rs` runs the network and keeps what it found as long as the photo is open. `PhotoNetworks` is what exports,
  prints, and pictures for assistants wait for: first the noise, then the sharpness
- **App:** `develop/sharpen_tool.rs` starts and stops the job for the open photo, the compared one, and the latest capture
- **Noise removal:** The network looks at the photo without any of its noise, also if only a part of it is removed. Its result does not depend on
  that amount then

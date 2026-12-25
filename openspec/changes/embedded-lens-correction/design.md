# Design: Lens Correction from RAW Photos

See ADR-042 for the reasons.

- `lens/embedded.rs` in `lumenark-image` compares positions on eight lines from the center to the
  border, and finds the factors of `LensProfile` with the smallest error
- `LensProfile::is_embedded` tells where the values are from. `EditGraph::start_lens` is the profile
  that a photo started with
- `Metadata::lens_profile` has it for an open photo, `PhotoInfo::lens_profile` for an import
- If the app can only show the preview of a RAW photo, there is no profile, because the camera may have
  corrected the preview

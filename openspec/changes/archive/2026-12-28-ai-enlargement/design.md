# Design: AI Enlargement

See ADR-060 for the reasons.

- **Core:** `ResizeTarget::enlarged` returns the size of a photo that is smaller than the target. Percentages go above 100
- **Image:** `enlarge.rs` enlarges with the usual interpolation in encoded colors, gives the network its squares, and adds what it
  returns. `resize_to` makes any size
- **Services:** `develop/network.rs` runs a network in squares that overlap, for this and for the noise removal. `export/enlarge.rs` uses
  it once or twice in `ExportJob::finish`. `ExportProgress::part` is the progress inside of a photo
- **App:** the switch is in the size section of the export settings, and a part of the export presets

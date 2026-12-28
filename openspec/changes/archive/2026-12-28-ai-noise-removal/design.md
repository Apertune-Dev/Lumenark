# Design: AI Noise Removal

See ADR-057 for the reasons.

- **Core:** `EditGraph::ai_denoise` has the amount and the number of the network. The version of the format is 22
- **Image:** `Photo::noise_square` gives the network a square of encoded colors, and `Photo::without_noise` returns a photo
  with other pixels, and the same look and gain map
- **Services:** `DenoiseJob` runs the network in squares that overlap, and `ImageSession::show_denoised` replaces the
  photo of the session. So every renderer, histogram, and search uses it without knowing about it. The original stays for
  comparisons. What the network found is kept, so another amount is fast
- **Exports:** `ExportJob` takes the job of the session along if it was not finished
- **App:** `denoise_tool.rs` starts what the open photo and the one next to it need, one at a time
- **Other noise reduction:** What a RAW photo starts with is turned off together with turning this on, because it would only cost details.
  It comes back afterwards. Values that the user chose stay

# Design: AI Enlargement in Develop

See ADR-072 for the reasons.

- **Core:** `EditGraph::enlargement` has the factor and the number of the network. The version of the format is 28
- **Image:** `Renderer::render_for_preview` renders a part in linear light, and `preview_finished` shows a picture that has all edits, with
  the soft proof and the colors of the screen. So both are applied after the network, as in an export
- **Services:** `develop/enlarge_view.rs` renders the visible part with one pixel for each of the photo and what the network sees around it,
  enlarges it, and returns the view. Up to a zoom of two screen pixels for each pixel of the photo, one run is enough, also for 3 and 4
  times. `export/enlarge.rs` has the sizes for exports
- **App:** `PreviewTexture` starts the job after its normal preview is finished and nothing changed for 150 ms. Any change drops the job, which
  stops the network. The zoom in percent counts pixels of the enlarged photo,
  and the closest zoom is at least 200% of it
- **Noise removal** comes first. Until it is finished, the photo is not enlarged

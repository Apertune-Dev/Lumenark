# Design: Fix Review Findings

## Export safety

- `encode_image` writes to a temporary file next to the destination and renames
  it when it is complete. The destination is either the old or the new file,
  never a part of one. It also means that a hard link to an original is
  replaced, not written through.
- The check for originals compares file identity (`same-file`), not paths, with
  every cataloged file. This reads the metadata of each of them, but only when
  the destination already exists.

## Orientation

The image is turned when decoding, so everything after that (masks, preview,
export, stored size) only knows the upright image.

## Releases

`dist plan` lists the build jobs, and the workflow takes them from there. Targets
are therefore only defined in `Cargo.toml`. The plan also lists every file of the
release. The last job compares that with the files it got. CI runs `dist plan`
for every pull request.

## Layers

- **Lookup:** `EditGraph::list_with` returns the list that contains a layer and
  its position there. All operations in `services::layers` use it, so there is
  one implementation for the stack and for groups.
- **Undo** keeps copies of the edit graph (up to 100 steps). Graphs are small,
  and copies cannot get out of step with new kinds of edits. The app ends a step
  when no mouse button is pressed, which is also when it saves. Steps are not
  stored in the catalog.
- **Brush:** strokes are cut into pieces of 16 segments with a bounding box, once
  per rendering. A pixel only looks at pieces near it. A stroke covers with the
  strongest of its pieces, so overlaps within it are not darker.
- **Mask overlay:** the last step of the render plan. It uses the same mask
  code as the edits, so the two cannot differ.
- **Tools on the canvas** (`mask_tools.rs`) are ordinary egui widgets on top of
  the photo. egui decides which one gets a drag, and the photo gets the rest. The
  brush reads every pointer event, since a slow frame can contain several.

## Reliability

- **Background work:** opening and exporting are split into a fast part that uses
  the catalog, on the UI thread, and a slow part without it (`load_photo`,
  `ExportJob::run`). The catalog connection therefore stays on one thread. A
  number identifies the latest request to open a photo, and older results are
  dropped. The runtime waits for running tasks when the app closes.
- **GPU:** both threads share one renderer. It is locked for one export tile at a
  time, so the preview waits for a tile at most.
- **GPU tests:** some Vulkan drivers (seen with Mesa 26.2) crash when one thread
  creates or drops an instance while another one uses the loader. All tests share
  one instance that is never dropped. The app only ever has one.
- **Metadata:** copied as it is, except for the orientation and the link to the
  embedded preview. EXIF data that is too large for a JPEG file is left out,
  because the encoder would write a damaged file. Profiles that are not RGB do
  not apply to the decoded pixels and are left out as well.
- **Settings:** a JSON file in the configuration directory, not the catalog,
  since it does not depend on photos. A layout that lacks a panel is ignored.

### Known limits

- Images with 16 bits per channel are still reduced to 8 bits when opened.
- Colors are treated as sRGB when editing and displaying, whatever the profile.
- Without a graphics card, previews are rendered on the UI thread.

# Tasks: Fix Review Findings

## 1. Fix first

- [x] Windows compiles
- [x] Refuse exports to originals reached through hard links and linked folders
- [x] Failed exports keep the existing file
- [x] "Skip" keeps the existing file
- [x] Turn photos upright by their EXIF orientation
- [x] Valid `dist` configuration, checked in CI
- [x] Release workflow stops at errors and checks that no file is missing
- [x] macOS `.app` bundle in releases
- [ ] Start the release workflow by hand once (builds everything, publishes nothing)

## 2. Layers (milestones 4 to 6)

- [x] Render brush strokes on the CPU and the GPU
- [x] Every layer operation works inside groups; copies get their own IDs
- [x] Groups can be collapsed
- [x] Undo and redo
- [x] Gradient handles: stay grabbed, work beyond the edges, rotation, every component
- [x] Paint with live preview, for the selected component only
- [x] Controls and picker for luminance range masks
- [x] Exact mask overlay instead of an approximation
- [x] Panels cannot be lost; modules show their own tools
- [x] Rename field gets the focus; shortcuts work unless text is typed
- [ ] Try handles and brush on a real graphics card, on Windows, and on macOS

## 3. Reliability

- [x] GPU tests do not crash with new Vulkan drivers
- [x] Layer tests check the real functions
- [x] Photos are opened and exported in the background
- [x] Failed saving is repeated; no edits are lost silently
- [x] Switching variants does not load the photo again
- [x] No database queries in every frame
- [x] Exports keep EXIF data and the color profile
- [x] Theme, JPEG quality, and panel layout persist
- [x] Histogram is readable in the light theme

## 4. Roadmap corrections

- [x] Status of milestones 4 to 6
- [x] Known gaps that were marked as fixed but were not, or only partly
- [x] Task lists for milestones 4 to 6

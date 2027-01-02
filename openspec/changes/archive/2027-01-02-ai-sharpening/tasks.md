# Tasks

## 1. Network
- [x] 1.1 Training script, network, and measurements
- [x] 1.2 Comparison with real RAW photos

## 2. Edits and rendering
- [x] 2.1 Amount and number of the network in the edit graph, with version 29
- [x] 2.2 The same result on the graphics card and the processor, with masks, repairs, crop, and reduced views
- [x] 2.3 Background job, also together with noise removal
- [x] 2.4 Exports, prints, and previews for assistants wait for it

## 3. App and assistants
- [x] 3.1 Switch, amount, and progress for the photo and for layers
- [x] 3.2 Tool `ai_sharpen`, and its entry in the log

## 4. Documents
- [x] 4.1 ADR-073, specs, roadmap, feature map, and release checklist

## Decisions
- "Such as whole picture (non-destructive)" was understood as: the whole photo or a part of it, as an edit that can be changed and undone
- The specs had planned sharpening as layers only. It is an adjustment now, which the background has as well
- Thumbnails do not wait for it, as for noise removal, because it is not visible in their size

Checks by hand, mainly with graphics cards, are in `docs/release-checklist.md`.

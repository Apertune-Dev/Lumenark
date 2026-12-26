# ADR-045: Small Models Find People, and Are Part of the App

**Status:** Accepted
**Date:** 2026-12

## Context
The project owner asked for masks of eyes, heads, hair, and skin. The subject tool goes by color and cannot
tell them apart (ADR-020). Runtimes for models exist (`tract`), but the app had no model, and downloading
models is not ready for users.

## Decision
1. **Three models of MediaPipe:** one finds faces, one their eyes and mouth, and one tells hair, skin, and
   clothes apart. All have the Apache-2.0 license
2. **They are part of the app,** converted to ONNX, with 11.7 MB. Nothing is downloaded or configured, and photos
   never leave the computer. This is why there is no choice of a provider for it
3. **An own crate, `lumenark-people`,** has the models and turns their results into masks. It runs on the processor.
   One search takes one to three seconds, and its result is kept while the photo is open
4. **The models look several times:** at the whole photo, at each upper body, and at each head. Edges then follow
   the photo with the same filter as for subjects
5. **The mask is saved as a picture** with the parts and people that were chosen. It looks the same with later models

## Alternatives Considered
- **Face parsing networks:** Find more parts, but were trained with photos that only allow research, or have
  50 MB and more
- **Segment Anything:** Very exact, but large, slow without a graphics card, and does not know what hair is
- **Downloading on first use:** Keeps the app smaller, but fails offline, and needs consent and a server
- **ONNX Runtime:** Faster, but a large C++ library (see also ADR-010)

## Consequences
- The edit graph has version 17. Older versions of the app cannot read it
- The repository and each download grow by about 11 MB
- Single hairs are not exact, because the models see 256 × 256 pixels at a time. Users can improve a mask with
  the brush
- The app finds people, but never recognizes who they are

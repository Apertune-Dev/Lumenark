# Proposal: Masks of People

## Why

- Portraits need different changes for eyes, hair, and skin, and painting these masks takes long
- The subject tool goes by color, so it cannot tell hair from a dark background, or skin from lips

## What Changes

- A **People** button in the tool bar and in the "+ Area" menu, with the whole person, head, hair, clothes, face
  skin, body skin, eyes, irises, eyebrows, lips, and teeth
- The mask can have several parts, and can be limited to some people by clicking on their faces
- Layer templates find the same parts again in other photos
- Everything runs on this computer, without setup or a download

## Impact

- The edit graph gets version 17
- New crate `lumenark-people`, and three models of MediaPipe (Apache-2.0, 11.7 MB) in `assets/people/`
- No new library. `tract-onnx` is used already

# Proposal: Prefer Photos With Sharp Faces and Open Eyes

**Status:** requirements only. Nothing is implemented. Work starts after users tried the simple hint about sharpness
with their own bursts, because that shows how much is still missing.

## Why

- In a series with people, the best photo is mostly the one with sharp faces and open eyes. Users zoom into each face
  of each photo to find it.
- The hint about sharpness looks at the whole photo. If the camera focused on the background, a photo with a blurred
  face can count as the sharper one. In its evaluation, a blurred subject was noticed in only 6% of the bursts.

## What changes

1. **Sharp faces:** if similar photos show the same faces, their sharpness is compared there and not in the whole photo
2. **Closed eyes:** photos in which somebody has closed eyes are marked, with the number of people
3. **A better start:** the comparison starts with a photo that has sharp faces and open eyes
4. **Faces at a large size:** the comparison shows the faces of both photos next to each other

These are only hints, like similar photos themselves. The user decides about each photo.

## Out of scope

- Recognizing who somebody is, or finding a person in other photos
- Judging smiles, expressions, age, or beauty
- Animals
- Skipping, rating, or deleting photos automatically
- Replacing closed eyes with those of another photo
- Photos on a USB camera, whose previews are too small

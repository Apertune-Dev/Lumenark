# Design: Prefer Photos With Sharp Faces and Open Eyes

## What exists already

- `lumenark-people` finds faces and 478 points of each one, with the outlines of the eyelids and the irises (ADR-045). It
  runs on the processor, and one search takes one to three seconds
- The hint about sharpness compares the same regions of similar photos
- New photos are grouped before an import, and the Library finds groups in the same way

So a further model may not be needed. This has to be measured first.

## Closed eyes: candidates in this order

| Candidate | For it | Open question |
|---|---|---|
| Distance between the eyelids, from the points of a face | No new model, no larger download | Are the points exact enough for closed eyes, narrow eyes, glasses, and faces that look down or to the side? |
| The small MediaPipe network that turns these points into expressions, with values for closed eyes | Small, and made for these points | License and training data of this file, and whether it is better than the distance |
| An own small network for pictures of eyes | Can be made for this purpose | Needs photos that allow commercial use and changes (see ADR-050), and the most work |

A new model needs an ADR, an entry in `docs/dependencies.md` and `packaging/notices.toml`, and a license that lets users sell
what they make.

**The shape of an eye differs between people.** A fixed limit for the distance would call narrow eyes closed. The same
person is therefore compared between the photos of a group: eyes count as closed if they are much more closed than in
another photo. If there is no such photo, there is only a hint if the eyes are certainly closed.

## The same person in similar photos

Faces are matched by their place and size only, because photos of a group show nearly the same. There is no recognition of
faces, and nothing about them is stored. A face without a match in the other photo is not compared.

## Which faces count

- Faces must be large enough to judge. The limit comes from the measurements
- With several people, large faces near the middle count more than people in the background
- For a crowd there is no hint about eyes
- Without a face, the hint about the sharpness of the whole photo stays

## Order of the hints

1. Open eyes of the people that count
2. Sharpness of their faces
3. Sharpness of the whole photo

Photos that are about as good all have the mark, as with sharpness. The app says why a photo is marked.

## Time

One to three seconds for each photo is too slow for all photos of a memory card. Only groups with several photos are
searched, after the grid is ready, and in the background. Photos that the user looks at come first. Closing the import view
stops the search.

## Privacy

Everything runs on the computer. Photos and results are not sent anywhere, also not to a configured AI provider, and the
results are forgotten when the view closes.

## Risks

- **Unfair results:** eyes, glasses, skin, and age differ. The measurements must cover them, and results have to be given
  for each kind and not only as an average
- **Wrong trust:** a photo without a mark can still be the best one. The texts must say "seems", and nothing happens
  without the user

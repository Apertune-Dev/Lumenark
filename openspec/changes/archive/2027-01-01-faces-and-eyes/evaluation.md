# Evaluation: Closed Eyes and Sharp Faces

Repeat it with `crates/lumenark-people/examples/faces`. `fetch.py` downloads the photos, `eyes.tsv` has the eyes as they
were judged by eye, and `main.rs` measures. The photos are not in the repository.

| Photos | License | Used for |
|---|---|---|
| Open Images, with faces | CC BY 2.0 | 329 faces: open, closed, or unclear eyes |
| HDR+ bursts, DNG files of phones | CC BY-SA 4.0 | 25 faces in 21 bursts: sharpness, and eyes that stay open |

## Closed eyes

The eyes are judged by the distance between the eyelids, compared with the width of the eye. The limits were chosen with
the first set. The second one was only used to check them.

| Set | Eyes | Judged | Closed, without another photo | Closed, next to one with open eyes |
|---|---|---:|---:|---:|
| First | closed | 32 | 17 | 75% |
| First | open | 140 | 0 | 2% |
| First | unclear | 37 | 5 | 31% |
| Second | closed | 16 | 6 | 86% |
| Second | open | 71 | 0 | 1% |
| Second | unclear | 33 | 3 | 22% |

No photo of a burst had closed eyes, and no public burst with them was found. So for the last column, each face was
compared with the eyes of every open face instead of the same person, which is harder. Within the bursts, the least open
eyes of a person had 68% of the most open ones once, and 90% or more otherwise. The limit is 55%.

**No new network.** The MediaPipe network for expressions was compared, too. It separates open and closed eyes about as
well (area under the curve 0.980, and 0.977 for the distance), so it is not worth another model.

**Blurred faces.** Open eyes often look closed in a blurred face: 18 faces got five strengths of
blur, and of the 83 results in which the face was still found, 10 were wrong. In 9 of them, the face was at least 0.6
less sharp than before, so eyes are not judged from this difference on. Such a face counts as unclear when the start of a
comparison is chosen.

## Sharp faces

Each of the 25 faces was compared with itself in a later photo of the burst, which was blurred or changed.

| Later photo | Face less sharp | Face sharper | Cannot be compared | Whole photo less sharp |
|---|---:|---:|---:|---:|
| As it is | 0% | 0% | 8% | 0% |
| Blur of 0.7 pixels | 84% | 0% | 8% | 0% |
| 1 pixel | 92% | 0% | 8% | 0% |
| 1.5 pixels | 92% | 0% | 8% | 0% |
| 2.5 pixels | 88% | 0% | 12% | 0% |
| 5 pixels | 68% | 0% | 32% | 0% |
| 20% darker or brighter | 0% | 0% | 8% | 0% |
| Face found 4% too small or large, or 6% and 10% smaller | 0% | 0% | 8% | 0% |

**A sharp background does not count.** In 188 faces, everything around the face was blurred by 4 pixels. The face stayed
about as sharp in 181 of them (96%). Photos in which nearly every place has details are the exception, because noise is
estimated from places without them.

## Time

About 1.3 seconds for each photo on 4 processor cores, after decoding it. So only photos in groups are searched.

## What this does not show

- One person judged the eyes, by eye. Faces whose eyes are clearly open were only checked by sample
- There are glasses, babies, and narrow eyes among the photos, but too few for a result of each kind, which the design
  asked for. Skin and age were not counted
- Real bursts with blinks, sunglasses, and photos of large cameras are missing. `docs/release-checklist.md` has them
- Carved pumpkins were found as faces once

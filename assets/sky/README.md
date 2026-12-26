# Model that finds the sky

A small neural network that was made for this project (ADR-050). It is built into the app, and runs
only on the computer of the user (`crates/lumenark-people`).

| File | What it does |
|---|---|
| `sky.onnx` | Gets a photo as a square of 256×256 pixels, and returns how likely each of 128×128 places is sky |
| `prepare.py` | Chooses and downloads the photos for the training |
| `train.py` | Has the structure of the network, trains it, and writes `sky.onnx` with half precision |

- **License:** Apache-2.0, like the rest of the project. It does not restrict what users do with
  their photos
- **Photos:** 19,935 of the 118,287 photos of [COCO 2017](https://cocodataset.org), 7,189 of them with
  sky. These are all with the licenses "Attribution" (CC BY 2.0), "No known copyright restrictions", and
  "United States Government Work". Neither the photos nor parts of them are in the app or in the
  repository
- **Annotations:** which parts are sky, water, snow, walls, and so on comes from the panoptic annotations by the COCO Consortium,
  licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- **Nothing else:** the training starts with random values, not with another model

## Quality

Measured on 2026-12-26 with 492 photos of the COCO validation set that were not used in the training. They are
photos with the same licenses. The whole search in `crates/lumenark-people` was measured, not only the network.

| Measurement | Result |
|---|---|
| Overlap with the labeled sky (IoU), 234 photos with more than 5% sky | 0.85 on average, median 0.93 |
| Photos of these with less than 0.7 | 33, of them 8 where no sky was found |
| Photos without sky where some was found (more than 0.3% of the photo) | 18 of 200 |
| Only photos with sky and water (34) | median 0.97 |
| Every fourth photo, turned by 90 degrees | 0.85 on average, as upright |
| 142 photos with an artificial reflection below the horizon, where only the sky above counts | 0.89 on average, median 0.94 |
| The lower parts of these alone, which show only the reflection | some sky found in 8 of 142 |
| Time for a photo on 4 processor cores | 0.3 to 0.6 seconds |

- **Often missed:** black skies at night, and small bright gaps under roofs and between trees
- **Taken for sky:** smooth walls and ceilings, snow without a horizon, fog, and pictures with only one color
- The labels are not perfect either. Many leave out the sky between branches and around masts. Comparing the colors
  there makes the masks better, but the overlap with the labels a little smaller (median 0.94 without it)
- White or dark things that have the color of the sky behind them can lose parts of their edges
- The validation photos were also used to follow the training, but not to choose between its rounds

## Make it again

```bash
pip install numpy pillow torch onnx
python3 assets/sky/prepare.py train 20000 annotations data
python3 assets/sky/prepare.py val 600 annotations data
python3 assets/sky/train.py data 14 assets/sky/sky.onnx
```

The heads of the scripts say where the annotations are. The training takes about two hours without a graphics
card. The values differ a little every time, so run the tests of `lumenark-people` afterwards, and
update the expected values there.

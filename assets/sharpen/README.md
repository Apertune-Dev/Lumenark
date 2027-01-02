# Network that sharpens

A small neural network that was made for this project (ADR-073). It is built into the app, and runs
only on the computer of the user (`crates/lumenark-services/src/develop/ai_sharpen.rs`).

| File | What it does |
|---|---|
| `sharpen.onnx` | Gets a part of a photo with sRGB values (light below black and above white is cut off), and returns by how many stops the light of each pixel changes, three times the same number. The sides must be divisible by 8 |
| `train.py` | Has the structure of the network, trains it, and writes `sharpen.onnx` with half precision |

- **License:** Apache-2.0, like the rest of the project. It does not restrict what users do with
  their photos
- **Photos:** parts of 3,424 photos of [Open Images V4](https://storage.googleapis.com/openimages/web/index.html), all
  listed with the license [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/). They are the same as for the network that
  removes noise, 89 of them only for measuring. The project says that it did not check every license. Neither
  the photos nor parts of them are in the app or in the repository
- **Nothing else:** the training starts with random values, not with another model
- **Soft photos:** calculated in linear light, with the blur of a lens, a wrong focus, or a movement of random strength. A tenth stays
  sharp, so that the network learns to leave sharp photos alone. Some were saved as a JPEG
- **Noise** is in the soft photo and in the goal, so the network learns neither to remove it nor to make it stronger
- **Goal:** the smallest difference to the real photo. The network does not invent structures

## Quality

TODO

## Make it again

```bash
pip install numpy pillow torch onnx
python3 assets/denoise/prepare.py train 4000 data
python3 assets/denoise/prepare.py validation 100 data
python3 assets/sharpen/train.py data 150 assets/sharpen/sharpen.onnx
```

The training takes as many minutes as the number says, on four processor cores and without a graphics card. The values differ a
little every time, so run the tests of `lumenark-services` afterwards. A network that looks
different needs a new number (`AiSharpening::NETWORK`), and the old file must stay for photos that use it.

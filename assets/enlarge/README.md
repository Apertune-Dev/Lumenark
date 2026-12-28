# Network that enlarges photos

A small neural network that was made for this project (ADR-060). It is built into the app, and runs
only on the computer of the user (`crates/lumenark-services/src/export/enlarge.rs`).

| File | What it does |
|---|---|
| `enlarge.onnx` | Gets a part of a photo with sRGB values (light below black and above white is cut off), and returns what to add to it after it was enlarged to twice the width and height with cubic curves (Catmull-Rom) |
| `train.py` | Has the structure of the network, trains it, and writes `enlarge.onnx` with half precision |

- **License:** Apache-2.0, like the rest of the project. It does not restrict what users do with
  their photos
- **Photos:** parts of 3,424 photos of [Open Images V4](https://storage.googleapis.com/openimages/web/index.html), all
  listed with the license [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/). They are the same as for the network that
  removes noise, 89 of them only for measuring. The project says that it did not check every license. Neither
  the photos nor parts of them are in the app or in the repository
- **Nothing else:** the training starts with random values, not with another model
- **Small photos:** the average of 2 × 2 pixels in linear light, after making the photo softer by a random strength like a lens
  does. Some have weak noise or were saved as a JPEG, so that neither gets stronger
- **Goal:** the smallest difference to the real photo. The network does not invent structures

## Quality

Measured with the 89 photos that were not used for training. They were made smaller, enlarged again, and compared with the
real photo (PSNR in dB, higher is better). The other method is the usual interpolation (Lanczos):

| Small photo | Interpolation | Network | Worst photo | Photos where interpolation is better |
|---|---|---|---|---|
| Very sharp | 28.9 | 31.0 | −2.8 | 3 of 89 |
| Like from a camera | 27.8 | 30.9 | 0.0 | 1 of 89 |
| Like from a camera, weak noise | 27.4 | 29.7 | +0.2 | 0 |
| Like from a camera, JPEG with quality 85 | 26.6 | 27.9 | +0.1 | 0 |
| Soft | 26.0 | 30.9 | +1.6 | 0 |
| Four times the width and height | 23.9 | 25.8 | −2.5 | 2 of 89 |

- **By eye:** letters, edges, and the veins of leaves are clearer than with interpolation, also in a RAW photo. Blurred
  backgrounds stay blurred
- **Soft photos** can get sharper than the real one was. That is where interpolation measured better
- **At four times the size,** fine parallel edges can become wavy, and small letters stay unreadable
- **Time:** about 15 seconds for each megapixel of the original on four processor cores at twice the size, so about 6 minutes for
  24 megapixels. Four times the size takes about five times as long. Graphics cards were not measured

## Make it again

```bash
pip install numpy pillow torch onnx
python3 assets/denoise/prepare.py train 4000 data
python3 assets/denoise/prepare.py validation 100 data
python3 assets/enlarge/train.py data 80 assets/enlarge/enlarge.onnx
```

The training takes as many minutes as the number says, on four processor cores and without a graphics card. The values differ a
little every time, so run the tests of `lumenark-services` afterwards.

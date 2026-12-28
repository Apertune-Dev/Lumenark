# Network that removes noise

A small neural network that was made for this project (ADR-057). It is built into the app, and runs
only on the computer of the user (`crates/lumenark-services/src/develop/ai_denoise.rs`).

| File | What it does |
|---|---|
| `denoise.onnx` | Gets a part of a photo with sRGB values (light below black and above white is cut off), and returns what to add to them. The sides must be divisible by 8 |
| `prepare.py` | Chooses and downloads the photos for the training, and makes them smaller, so that their own noise disappears |
| `noise.py` | Makes RAW files with these photos and the noise of a sensor, and develops them with the decoder of the app |
| `train.py` | Has the structure of the network, trains it, and writes `denoise.onnx` with half precision |

- **License:** Apache-2.0, like the rest of the project. It does not restrict what users do with
  their photos
- **Photos:** parts of 3,424 photos of [Open Images V4](https://storage.googleapis.com/openimages/web/index.html), all
  listed with the license [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/). The project says that it did not check
  every license. Neither the photos nor parts of them are in the app or in the repository
- **Nothing else:** the training starts with random values, not with another model
- **Noise:** random light and the noise of electronics, with random strength, white balance, and the colors of six
  cameras. Because the app develops the files, the noise has the same spots as in real photos. A part of the training
  has noise that was saved in a JPEG, and a part has none, so that clean photos stay as they are

## Quality

Measured with 36 photos that were not part of the training, as RAW files with the noise of a camera, developed and changed
by the app. The numbers are the signal to noise ratio in decibels against the real photo, so more is better:

| Noise | Nothing removed | Best setting of the noise reduction sliders | Network, amount 85 | Network, amount 100 |
|---|---|---|---|---|
| None | 33.8 | – | – | 37.5 |
| Very weak | 32.0 | 33.9 | 36.0 | 36.3 |
| Weak | 27.4 | 31.5 | 33.3 | 33.6 |
| Strong | 22.6 | 28.2 | 30.3 | 30.9 |
| Very strong | 18.1 | 24.7 | 27.1 | 28.3 |

- "Best" is the best of three settings that were tried for each noise. Photos without noise become better too, because the
  network removes wrong colors from the interpolation of the sensor. No photo became worse at any noise
- Real RAW photos from ISO 100 to 6400 (Canon and Nikon) were only compared by eye: the noise disappears, and edges,
  letters, and coarse structures stay. The finest structure of rough surfaces becomes smoother
- **Colors:** in real photos, the average light of parts changed by up to 2% in normal tones, and by more in
  channels that are almost black
- **Edges of the squares** that the app calculates one by one are not visible: the values there differ no more than elsewhere
- **Time:** 32 seconds for 21 megapixels on four processor cores. Graphics cards were not measured

Known limits: hot pixels and single bright dots stay, as the network cannot know that they are not stars. Extremely strong noise
can leave soft spots. X-Trans sensors, and photos that a camera already smoothed a lot, were not checked with real files.

## Make it again

```bash
pip install numpy pillow torch onnx
cargo build --release -p lumenark-image --example linear_pixels
python3 assets/denoise/prepare.py train 4000 data
python3 assets/denoise/prepare.py validation 100 data
python3 assets/denoise/train.py data target/release/examples/linear_pixels 80 assets/denoise/denoise.onnx
```

The training takes as many minutes as the number says, on four processor cores and without a graphics card. The values differ a
little every time, so run the tests of `lumenark-services` afterwards. A network that looks
different needs a new number (`AiDenoise::NETWORK`), and the old file must stay for photos that use it.

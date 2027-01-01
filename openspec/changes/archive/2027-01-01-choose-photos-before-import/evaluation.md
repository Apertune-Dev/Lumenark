# Evaluation of the Previews of Cameras

Whether previews of 160 × 120 pixels, which nearly all cameras have, are enough to find similar photos. The photos are
2,500 different ones and 50 bursts of the [earlier evaluation](../2026-12-26-similar-photos/evaluation.md). Their previews
were made like those of cameras: with black bars, and as JPEG with quality 70.

```sh
python3 crates/lumenark-image/examples/similar_photos/fetch.py FOLDER --photos 2500 --bursts 50
cargo run --release -p lumenark-image --example camera_previews -- FOLDER
```

| Threshold | 32 | 40 | 48 | 56 | 64 | 72 | 80 | 88 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Wrong pairs, thumbnails | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 7 |
| Wrong pairs, previews | 0 | 0 | 0 | 0 | 0 | 1 | 5 | 34 |
| Wrong pairs, previews without bars | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 9 |
| Found bursts, thumbnails | 46 | 48 | 48 | 49 | 49 | 49 | 49 | 49 |
| Found bursts, previews | 46 | 48 | 49 | 49 | 49 | 49 | 49 | 49 |
| Found bursts, previews without bars | 44 | 46 | 49 | 49 | 49 | 49 | 49 | 49 |
| Wrong pairs, preview without bars and thumbnail | 0 | 0 | 0 | 0 | 1 | 1 | 2 | 23 |
| Preview without bars and thumbnail of the same photo | 1747 | 1835 | 1910 | 2028 | 2157 | 2268 | 2339 | 2402 |

- With the limit of the app (72), previews find as many bursts as thumbnails, with one wrong pair in 3.1 million
- A preview finds 91% of its photos in the library, so a photo on a camera that the library has in another file can be missed
- Bars make different photos more similar, which shows above the limit

The previews were not made by real cameras. Those of a camera can be older, smaller, or missing.

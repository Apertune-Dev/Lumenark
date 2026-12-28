# Evaluation of the Sharpness Measure

50 bursts of phones from the [HDR+ dataset](https://hdrplusdata.org) (CC BY-SA 4.0), which are not in the repository. To repeat it (1 GB, about 2 minutes):

```sh
python3 crates/lumenark-image/examples/similar_photos/fetch.py FOLDER --photos 0 --bursts 50
cargo run --release -p lumenark-image --example sharpness -- FOLDER
```

The first frame of each burst was changed, and compared with itself. Pixels are those of the decoded photo, which has half the size of the RAW file or less.

| Change | Clearly less sharp | Clearly sharper | Not comparable |
|---|---:|---:|---:|
| Out of focus, 0.7 pixels | 66% | 0% | 0% |
| Out of focus, 1 pixel | 78% | 0% | 0% |
| Out of focus, 1.5 pixels | 98% | 0% | 0% |
| Out of focus, 2.5 pixels | 98% | 0% | 2% |
| Moved by 5 pixels | 52% | 0% | 0% |
| Moved by 9 pixels | 80% | 0% | 0% |
| Out of focus, 1.5 pixels, and more noise | 94% | 0% | 2% |
| Only the subject is out of focus, 2.5 pixels | 6% | 0% | 0% |
| *Must not matter:* | | | |
| Darker | 0% | 0% | 0% |
| Brighter | 0% | 0% | 0% |
| More noise | 0% | 0% | 0% |
| Much more noise | 0% | 2% | 0% |
| Camera moved by 8 pixels | 0% | 0% | 0% |
| Camera moved by 5% | 6% | 0% | 4% |
| Camera moved by 3%, darker, and more noise | 8% | 0% | 4% |

- **Real bursts:** the difference between the first and the last frame was 0.01 in the median, below 0.05 for 90% of the bursts, and at most 0.30. None got a mark. They have no labels, so nobody checked by eye which frame is sharper
- **Strong blur** is found nearly always. Slight blur is often found, and movement in one direction less often
- **The wrong photo** was only called sharper with much more noise, in one burst
- **Moving the camera** by some percent made photos seem less sharp in up to 8% of the bursts. Then all other photos of the group are marked, and the user decides
- **A blurred subject** in front of a sharp background is rarely noticed. This needs to know where the subject is

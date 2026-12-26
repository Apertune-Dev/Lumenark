# Evaluation of Perceptual Hashes

## Photos

| Photos | Source | Used for |
|---|---|---|
| 4,000 | Open Images, validation set | Different photos. 400 of them were also changed in 18 ways |
| 100 bursts | HDR+ dataset of phones | Two RAW files of a burst, up to a second apart, and the finished JPEG |

The photos are not in the repository. To repeat the evaluation (6 GB, about 5 minutes):

```sh
python3 crates/lumenark-image/examples/similar_photos/fetch.py FOLDER
cargo run --release -p lumenark-image --example similar_photos -- FOLDER
```

All photos were reduced to 384 pixels before, like thumbnails. RAW files got the look that they have in the
application. All 8.4 million pairs of different photos were compared.

**Labels:** Different files count as different photos. After looking at the most similar pairs, eight pairs
of the phones were labelled as the same scene, taken by another phone or minutes later
([list](../../../../crates/lumenark-image/examples/similar_photos/same_scene.txt)). They are neither right nor wrong.

## Comparison

How many changed photos each hash finds, with a limit that suggests at most one wrong pair in a million. Photos were
not turned.

| Hash | Limit | Quarter size | Darker | Tilted 1° | Crop 5% | Crop 10% | Burst | RAW and JPEG |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| aHash (64 bits) | – | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |
| dHash (64 bits) | 2 | 91.0% | 62.5% | 33.0% | 6.5% | 0.5% | 82.0% | 7.0% |
| dHash, both directions (128 bits) | 17 | 100.0% | 100.0% | 99.8% | 87.0% | 18.5% | 100.0% | 59.0% |
| dHash, both directions, large (242 bits) | 41 | 100.0% | 100.0% | 99.5% | 93.5% | 14.0% | 100.0% | 87.0% |
| pHash (64 bits) | 11 | 100.0% | 99.8% | 99.8% | 89.5% | 33.8% | 95.0% | 82.0% |
| Signs of 8 × 8 waves (63 bits) | 11 | 100.0% | 100.0% | 99.0% | 93.5% | 36.2% | 97.0% | 88.0% |
| Signs of 11 × 11 waves (120 bits) | 31 | 100.0% | 100.0% | 100.0% | 99.5% | 49.5% | 99.0% | 97.0% |
| Signs of a triangle of waves (119 bits) | 31 | 100.0% | 100.0% | 99.5% | 99.5% | 47.8% | 99.0% | 97.0% |
| Signs of 16 × 16 waves (255 bits) | 84 | 100.0% | 100.0% | 100.0% | 99.8% | 34.2% | 99.0% | 97.0% |

- aHash has no such limit: too many different photos have exactly the same hash
- 16 × 16 waves are the best or within one photo of the best for everything except stronger crops, which no
  hash finds reliably
- Twice as many bits as with 11 × 11 waves are worth it for the distance between similar and different photos:
  the limit without any wrong pair still finds 98.2% of the photos with a crop of 5%, instead of 91.2%

## The limits

The hash of the application, which has the signs of 16 × 16 waves. One of the changed photos shows too little for a
hash, so 99.8% is the best possible value.

### Photos in the same orientation: 72

| Threshold | 40 | 48 | 56 | 64 | 72 | 80 | 88 | 96 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Wrong pairs, first half of the photos | 0 | 0 | 0 | 0 | 0 | 1 | 6 | 281 |
| Wrong pairs, second half of the photos | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 270 |
| Wrong pairs, all photos | 0 | 0 | 0 | 0 | 0 | 2 | 27 | 1036 |
| JPEG quality 80 | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| JPEG quality 30 | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| Half the size, JPEG quality 80 | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| Quarter of the size, JPEG quality 60 | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| Brighter | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| Darker | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| More contrast | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| Black and white | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| Tilted by 1° | 96.8% | 99.0% | 99.5% | 99.5% | 99.8% | 99.8% | 99.8% | 99.8% |
| Tilted by 3° | 1.8% | 4.8% | 18.2% | 38.0% | 63.5% | 84.0% | 94.5% | 98.2% |
| Crop, 2% removed | 99.5% | 99.5% | 99.5% | 99.5% | 99.8% | 99.8% | 99.8% | 99.8% |
| Crop, 5% removed | 18.0% | 43.2% | 70.0% | 90.5% | 98.2% | 99.5% | 99.8% | 99.8% |
| Crop, 10% removed | 0.0% | 0.0% | 0.0% | 2.5% | 9.0% | 24.5% | 45.0% | 69.2% |
| Crop, 20% removed | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.2% | 0.8% | 2.0% |
| Crop, 15% of the height removed | 0.5% | 1.8% | 4.0% | 9.8% | 21.8% | 38.5% | 59.0% | 80.5% |
| Burst | 96.0% | 96.0% | 99.0% | 99.0% | 99.0% | 99.0% | 99.0% | 99.0% |
| RAW and JPEG | 82.0% | 87.0% | 92.0% | 96.0% | 96.0% | 96.0% | 96.0% | 96.0% |
| Same scene, other photo | 0.0% | 12.5% | 12.5% | 12.5% | 12.5% | 37.5% | 50.0% | 75.0% |

At 72, no pair of the 8.4 million was wrong. The first one is at 73: two pairs of shoes in front of white, in the same
position. The number of wrong pairs grows about 10 to 40 times with every step of 8.

### Turned and mirrored photos: 40

| Threshold | 8 | 16 | 24 | 32 | 40 | 48 | 56 | 64 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Wrong pairs, first half of the photos | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Wrong pairs, second half of the photos | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 |
| Wrong pairs, all photos | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 3 |
| Turned by 90° | 99.5% | 99.5% | 99.5% | 99.5% | 99.8% | 99.8% | 99.8% | 99.8% |
| Turned by 180° | 99.2% | 99.5% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% | 99.8% |
| Mirrored | 99.5% | 99.5% | 99.5% | 99.5% | 99.8% | 99.8% | 99.8% | 99.8% |

There are seven more orientations, so different photos have smaller distances, for example two photos of the moon (55),
or a round pie and a plate (64). Copies are nearly the same, so a lower limit loses nothing.

## Photos without a hash

Eight photos have fewer than 96 strong waves: three black frames, two plain surfaces, two of a clear sky with a
bird or an airplane, and one of a dune. Generated gradients and skies have about 20, a chessboard 61.

## Time and memory

Measured on one core of a cloud server, in a release build. The memory is calculated:

| | |
|---|---:|
| Hash of a photo with 384 × 256 pixels | 2.08ms |
| Comparing a photo with 100,000 others in all orientations | 2.42ms |
| Memory for calculating a hash, besides the small photo | about 60 KB |
| Memory for each photo of a library | 32 bytes |

Decoding the photo takes much longer than the hash. Comparing all photos of a library with each other takes about
one second for 10,000 photos, and two minutes for 100,000 on one core.

## What the numbers do not tell

- The limits were chosen with the same photos. Both halves of the photos agree, but a library with many photos of one
  place or studio will have more wrong suggestions than random photos of the internet
- All RAW files are from Android phones with the same camera software, whose JPEG files are strongly processed.
  Other cameras were not measured
- Bursts are found as often as copies. The hash cannot tell them apart

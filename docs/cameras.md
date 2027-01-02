# Tested cameras

Lumenark opens the RAW formats CR2, CR3, NEF, NRW, ARW, SRW, RAF, DNG, ORF, RW2, and PEF. These 103 cameras were tested
with real photos. Each photo was compared with the finished picture that the camera stored in the same file: which side is
up, colors, brightness, and size. Many cameras store only a smaller picture, and then only the shape was compared. Camera, time, ISO value, and shutter speed were read from all of them that contain these.

**Your camera is not here?** It probably works, because many cameras store their photos in the same way. Please
[tell us](../.github/CONTRIBUTING.md) if it does not, or if the colors are wrong.

Usually, one photo of each camera was tested. Many cameras have several kinds of compression. The list names the tested
one where the file says it, and others can behave differently.

¹ Only the size was compared, and the rest was looked at, because the check cannot read the picture of the camera. That of
the EOS 6D is black and white, so only its colors were not compared.

| Camera | Tested format |
|---|---|
| **Apple** | |
| iPhone 12 Pro | DNG |
| iPhone 14 Pro | DNG |
| iPhone 16 Pro Max ¹ | DNG (lossless JPEG) |
| **Canon** | |
| EOS 5D Mark II | CR2 |
| EOS 5D Mark IV | CR2 |
| EOS 6D ¹ | CR2 |
| EOS 80D | CR2 |
| EOS 90D | CR3 |
| EOS 350D | CR2 |
| EOS 2000D (Rebel T7) | CR2 |
| EOS M50 | CR3 |
| EOS R | CR3 (C-RAW) |
| EOS R5 | CR3 |
| EOS R5 Mark II ¹ | CR3 |
| EOS R6 Mark II | CR3 |
| EOS R7 | CR3 |
| EOS R8 ¹ | CR3 |
| EOS R10 | CR3 |
| EOS R50 ¹ | CR3 |
| PowerShot G7 X Mark II | CR2 |
| PowerShot S95 | CR2 |
| **DJI** | |
| Air 3S | DNG |
| Mini 3 Pro | DNG |
| **Fujifilm** | |
| GFX100S II | RAF (lossy) |
| GFX 50S | RAF |
| X100 | RAF |
| X100VI | RAF (lossless) |
| X-A5 | RAF |
| X-E5 | RAF (lossless) |
| X-S20 | RAF (uncompressed) |
| X-T1 | RAF |
| X-T2 | RAF |
| X-T3 | RAF |
| X-T5 | RAF (lossless) |
| X-T6 | RAF (lossless) |
| X-T30 III | RAF (uncompressed) |
| **Google** | |
| Pixel 4a | DNG |
| Pixel 8 Pro | DNG |
| **Leica** | |
| M10 | DNG (uncompressed) |
| Q2 | DNG (uncompressed) |
| SL2 | DNG (uncompressed) |
| **Nikon** | |
| 1 J5 | NEF (lossy) |
| COOLPIX A | NEF (lossy) |
| COOLPIX A1000 | NRW (uncompressed) |
| COOLPIX P1000 | NRW (uncompressed) |
| D40 | NEF (lossy) |
| D90 | NEF (lossy) |
| D750 | NEF (lossless) |
| D850 | NEF (lossless) |
| D3500 | NEF (lossy) |
| D5600 | NEF (lossy) |
| D7200 | NEF (lossless) |
| Z5 II | NEF (lossless) |
| Z6 III | NEF (High Efficiency★), NEF (lossless) |
| Z50 II | NEF (lossless) |
| Z 6 | NEF (uncompressed) |
| Z 8 | NEF (High Efficiency), NEF (lossless) |
| Z 9 | NEF (lossless) |
| Z 30 | NEF (lossless) |
| Z f | NEF (High Efficiency★) |
| **Olympus, OM System** | |
| E-M1 | ORF |
| E-M5 Mark III | ORF |
| E-M10 Mark II | ORF |
| E-PL9 | ORF |
| OM-1 | ORF |
| OM-5 Mark II | ORF |
| PEN-F | ORF |
| TG-6 | ORF |
| **Panasonic** | |
| FZ1000 | RW2 |
| G7 | RW2 |
| G9 | RW2 |
| G9 II | RW2 |
| GH5 | RW2 |
| LX100 | RW2 |
| S1R II | RW2 |
| S5 II | RW2 |
| TZ100 (ZS100) | RW2 |
| **Pentax, Ricoh** | |
| GR IV Monochrome | DNG |
| K10D | DNG |
| K-1 | DNG, PEF |
| K-3 Mark III | PEF |
| K-5 | DNG, PEF |
| K-70 | DNG, PEF |
| KP | DNG, PEF |
| **Samsung** | |
| Galaxy S25 | DNG |
| NX1 | SRW |
| NX30 | SRW |
| NX300 | SRW |
| NX500 | SRW (lossless) |
| **Sony** | |
| A7 III | ARW (uncompressed) |
| A7 IV | ARW (uncompressed) |
| A7 V | ARW |
| A7C II | ARW |
| A7R V | ARW (lossless) |
| A7R VI | ARW (compressed HQ) |
| A9 III | ARW (uncompressed) |
| A77 | ARW (lossy) |
| A6000 | ARW (lossy) |
| A6400 | ARW (lossy) |
| A6700 | ARW |
| RX100 III | ARW (lossy) |
| RX100 VII | ARW |
| ZV-E10 | ARW (lossy) |

## Known problems

- **Very high ISO values:** dark areas look purple, for example with the Canon EOS M50 at ISO 51200, the EOS R10 at
  ISO 32000, and the Nikon D5600 at ISO 12800. Thumbnails show it more than the large photo. The RAW
  library cuts off noise that is darker than black
- **Brightness:** the photo of the Fujifilm X-T30 III is much brighter than in the camera. Why is not known
- **Lenses:** Lumenark does not know the name of the lens in photos of Pentax and older Samsung cameras, and of some Canon
  cameras. You can still choose the lens in Develop
- **Compact cameras** rely on a correction of the lens. Without it, straight lines are bent and the corners can be black.
  The Nikon COOLPIX A1000 does not say how to correct them, so crop the photo or choose the lens yourself
- **Leica RWL files** cannot be imported. Leica cameras that store DNG files work
- **Colors are not the same as in the camera.** Lumenark does not copy the styles of cameras, such as the film simulations of
  Fujifilm or a vivid style. Blue skies are often a little more violet

## Repeating the test

Developers can download the public photos, about 4 GB, and run the check after an update of the RAW library:

```bash
python3 crates/lumenark-image/examples/camera_check/fetch.py FOLDER
cargo run --release -p lumenark-image --example camera_check -- FOLDER PICTURES
```

It lists each photo and what is wrong with it. `PICTURES` is a folder for comparisons to look at. Six photos are
always reported: those of the EOS M50, the EOS R10, and the X-T30 III for the reasons above, and those of the Leica SL2, the Nikon Z5 II,
and the Olympus E-PL9 because of a style that was chosen in the camera. LibRaw, another RAW library, shows the same colors
as Lumenark for these three.

The public photos are from [RawDB](https://rawdb.dnglab.org), where they are in the public domain (CC0). Five more are from
a [collection of test photos](https://github.com/RapidRoom/test-photos), also CC0, and a contributor took ten
photos with three cameras. So the Apple iPhone 14 Pro and the Sony A6700, A7 V, A7C II, and RX100 VII are not part of the download.

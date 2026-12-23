# App icons

The logo mark from `assets/logo/` on a dark tile, so it stays readable on light
and dark backgrounds.

| File | Used for |
|---|---|
| `windows/lumenark.ico` | Embedded in `lumenark.exe` by `crates/lumenark-app/build.rs`. 16 to 256 px |
| `macos/lumenark.icns` | Used in the `.app` bundle (`packaging/macos/bundle.sh`). 16 to 512 pt, with Retina sizes |
| `macos/lumenark-512.png` | Dock icon while the app runs on macOS |
| `linux/hicolor/` | Icon theme sizes, 16 to 512 px. The 256 px file is also the window icon on Linux and Windows |
| `linux/lumenark.desktop` | Application menu entry. Its name must match the app ID in `main.rs` |

## Masters

Edit these, then export every size again:

- `lumenark.svg`: Windows and Linux, 40 px and up. Also the scalable Linux icon
- `lumenark-small.svg`: Windows and Linux, 32 px and below. Bolder, without gaps
- `lumenark-macos.svg`: macOS. The tile is 824 px on a 1024 px canvas with a shadow, following Apple's icon grid

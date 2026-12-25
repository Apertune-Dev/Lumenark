# Design: High Dynamic Range

| Part | File |
|---|---|
| Curves above white, limiting highlights | `lumenark-image/src/{hdr,look,color_table,plan}.rs`, `display.wgsl` |
| Files | `lumenark-image/src/hdr_file.rs`, `encode_hdr_image` |
| Windows | `vendor/egui-wgpu/src/hdr.{rs,wgsl}` and changes marked with "Lumenark" |
| Whether HDR is on | `lumenark-screen/src/wayland.rs`, `lumenark-app/src/screen_hdr.rs` |

## Rendering

The plan of a photo gets a second version (`Plan::brighten`). The curve of RAW photos goes on above
its last bright part instead of ending at white, and looks with color tables keep how much brighter
than white the light was. Everything else already works above white (ADR-019). The last step limits
light to the headroom of the screen, softly and without changing the hue.

Parts of a photo that are not bright are the same with and without HDR.

## Windows

`egui` draws into `Rgba16Float`, encoded like sRGB. Values above 1 are brighter than white, and
negative ones are outside of sRGB. A last pass writes what the window contains:

| System | Window | White |
|---|---|---|
| Linux with Wayland | HDR10 (`Rgb10a2Unorm`, PQ, Rec. 2020) | 203 cd/m², which the desktop maps to its own white |
| Windows | Linear light (`Rgba16Float`) | The brightness that is set in Windows for ordinary content |
| macOS | Linear light (`Rgba16Float`) | 1 |

Screenshots stay ordinary.

## Is HDR on?

Mesa offers HDR windows on every screen, also if HDR is off. So the app asks the desktop for the
color description of each screen every two seconds, in the background. HDR is on if the curve is PQ
or HLG. Wayland does not tell which screen shows a window, but `winit` knows its size.

The headroom is how many times brighter than white the screen gets:

1. The highest brightness, if the desktop knows it (KDE)
2. Otherwise the choice of the user in the settings
3. Otherwise 4

## Linux distributions

| | Desktop | HDR |
|---|---|---|
| Fedora 42 and later | GNOME 48 or later, KDE Plasma 6.3 or later | Yes |
| Ubuntu 25.10 and 26.04 | GNOME 49 and 50 | Yes |
| Ubuntu 25.04 | GNOME 48 | Its Mesa 25.0 is too old |
| Ubuntu 24.04 | GNOME 46 | No |

This was tried with GNOME's window manager (Mutter 50.1) and Mesa 26.2 of Ubuntu 26.04, without a
real screen: the window changes to HDR10 if HDR is on, and stays ordinary if it is off. Fedora 44
has the same version of GNOME. The other rows follow from the versions. KDE was not tried.

## Files

| | JPEG | AVIF |
|---|---|---|
| Contains | The usual photo, and a gain map with half the size | Only the brighter photo |
| Format | Ultra HDR (XMP) and ISO 21496-1 | HDR10, Rec. 2020, 10 bits, with its light level |
| Without HDR | Looks like an ordinary export | Depends on the app |

Highlights are at most 1000 cd/m² with white at 203. The same steps (resize, sharpening, watermark)
are applied to both versions of the photo.

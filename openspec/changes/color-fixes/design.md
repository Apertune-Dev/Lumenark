# Design: Color Fixes

| Part | File |
|---|---|
| Profile in AVIF files | `lumenark-image/src/embed_xmp.rs` |
| Soft proof, and correcting the profiles of `moxcms` | `lumenark-image/src/profile.rs` |
| Asking Windows | `lumenark-screen/src/windows.rs` |
| Regular check, and what the settings show | `lumenark-app/src/screen_colors.rs`, `settings.rs` |

## AVIF

The encoder cannot store a profile, so it is added to the finished file, like XMP. It becomes one
more property (`colr` box of type `prof`) of the image. The file already has another `colr` box,
which says how brightness and color are separated. Readers use both.

## Soft proof

The photo is converted to ProPhoto RGB, then to the numbers of the printer, and back. ProPhoto RGB
contains almost all real colors. Whether a color changed visibly is still decided with values that
are encoded like sRGB, so that colors within sRGB are marked as before.

## Who converts colors

| System | Answer |
|---|---|
| macOS | Always the system, because `wgpu` marks the window as sRGB |
| Windows | The system if "Advanced Color" is on for the screen that shows most of the window. That is the case with HDR and with automatic color management |
| Linux | Unknown. There is no common way to ask, so the settings say when to choose sRGB |

Windows is asked in the background, at most every two seconds while the window is drawn. The answer
changes when the user turns on HDR or moves the window to another screen.

Windows has a compatibility option for single apps, "Use legacy display ICC color management".
It is not noticed. With it, the app is limited to sRGB although it would not have to be.

## Measured

An export in each color space, opened with libheif and converted with LittleCMS, differs from the
sRGB export by at most 2 of 255. ProPhoto RGB differs by up to 7 in dark channels, because AVIF
files have 8 bits.

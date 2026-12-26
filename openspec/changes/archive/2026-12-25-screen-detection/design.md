# Design: Screen Detection

| Part | File |
|---|---|
| Asking the system | `lumenark-screen/src/{windows,x11,macos}.rs` |
| Which screen shows a window, and regular checks | `lumenark-app/src/screen_colors.rs` |
| Choices for each screen | `lumenark-app/src/screen_settings.rs` |
| Previews for another screen than that of the main window | `RenderJob::on`, `Renderer::preview_on` |

## Where the profile comes from

| System | Screen | Colors |
|---|---|---|
| Windows, usually | The one with the middle of the window (`MonitorFromPoint`) | `GetICMProfileW` for this screen. "sRGB Color Space Profile.icm" means that none is set |
| Windows with HDR or automatic color management | The same | Windows expects sRGB |
| macOS | All | macOS expects the color space of the window, which is now Display P3 |
| Linux with X11 | The same, from RandR | The properties `_ICC_PROFILE` and `_ICC_PROFILE_1` and so on of the root window |
| Linux with Wayland | Unknown | Desktops expect sRGB unless a window says something else. The user can choose, in case the desktop does not convert colors |

If there is no profile, or if it cannot be used, sRGB is used and the settings say why.

## Display P3 on macOS

`wgpu` can mark a window as Display P3, but `egui` configures the window and has no option for it.
So the app changes the color space of the layer that `wgpu` draws on. `wgpu` resets it whenever the
size of the window changes. This happens before a frame is calculated, so the app sets it again at
the start of every frame. If no such layer is found, the app uses sRGB as before.

Everything in the window is Display P3 then. Photos and thumbnails are converted. Buttons are not,
so their colors are slightly more saturated.

## Checks

The system is asked in the background, at most every two seconds, or four times a second while the
window is moved. This only happens while the window is drawn. `egui` does not draw a new frame when
a window is moved, so the colors change once the pointer is over the window again.

## Choices

`screens` contains the choices by the ID of the screen: the device path on Windows, and the name of
the connection on X11, such as `DP-1`. They make no sense on another computer, so files with a
settings profile do not contain them.

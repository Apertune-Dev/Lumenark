# Tasks: Drawing Tablets

## 1. Find out with the Artist Ultra 16
- [ ] Linux (Fedora, Wayland): how the pen, touch, and the ACK05 remote appear, with and without the driver of XPPen
- [x] Small trial that reads `tablet-v2` in both windows of Lumenark

## 2. Pen input
- [x] Crate `lumenark-pen` with Wayland, so that the pen works like a mouse in the whole app
- [x] Pressure, eraser, buttons, and tilt on Wayland (the app does not use tilt yet)
- [x] Move the zoomed photo in the main window with the lower button of the pen or the middle mouse button
- [ ] Title bars that the app draws itself, which GNOME needs
- [ ] X11, Windows, and macOS (pressure on Windows is used already, as `winit` passes it on)

## 3. Brush
- [x] Factors for size and strength in strokes, with an upgrade of the edit graph
- [x] Rendering on CPU and GPU, compared by tests
- [x] Pressure curve and smoothing in `lumenark-services`

## 4. Tablet window
- [x] Tools and bar in the second window
- [x] Pen, mask, and strokes shown in both windows
- [x] Choose the screen, open there with the app, close when it is unplugged, and open again when it is back
- [x] Touch for moving and zooming, without the palm
- [ ] Measure the delay with two windows at 4K

## 5. Settings
- [x] Page "Pen and tablet" with the settings of the brush and a field to try the pen
- [x] Second window and touch on this page
- [x] Found tablets, eraser and buttons of the pen on this page
- [x] Pressure choice in the Mask tab, after a pen with pressure was used
- [x] Keys, dials, rings, and strips of tablets on Wayland

## 6. Check by hand
- [ ] Artist Ultra 16 on Fedora (GNOME and KDE), Ubuntu, Windows, and macOS
- [ ] A Wacom or Huion tablet, and one without a screen
- [x] Guide for users with drivers and known problems — `docs/tablets.md`

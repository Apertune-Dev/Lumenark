# Tasks: Drawing Tablets

## 1. Find out with the Artist Ultra 16
- [ ] Linux (Fedora, Wayland): how the pen, touch, and the ACK05 remote appear, with and without the driver of XPPen
- [x] Small trial that reads `tablet-v2` in both windows of Lumenark

## 2. Pen input
- [x] Crate `lumenark-pen` with Wayland, so that the pen works like a mouse in the whole app
- [x] Pressure, eraser, buttons, and tilt on Wayland (the app uses all but pressure and tilt so far)
- [x] Move the zoomed photo in the main window with the lower button of the pen or the middle mouse button
- [ ] Title bars that the app draws itself, which GNOME needs
- [ ] X11, Windows, and macOS

## 3. Brush
- [ ] Factors for size and strength in strokes, with an upgrade of the edit graph
- [ ] Rendering on CPU and GPU, compared by tests
- [ ] Pressure curve and smoothing in `lumenark-services`

## 4. Tablet window
- [ ] Tools and bar in the second window
- [ ] Pen, mask, and strokes shown in both windows
- [ ] Remember the screen, open again, and close when it is unplugged
- [ ] Touch for moving and zooming, without the palm
- [ ] Measure the delay with two windows at 4K

## 5. Settings
- [ ] Page "Pen and tablet" with a field to try the pen
- [ ] Pressure choice in the Mask tab
- [ ] Keys and dial of tablets on Wayland

## 6. Check by hand
- [ ] Artist Ultra 16 on Fedora (GNOME and KDE), Ubuntu, Windows, and macOS
- [ ] A Wacom or Huion tablet, and one without a screen
- [ ] Guide for users with drivers and known problems

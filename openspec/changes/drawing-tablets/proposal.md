# Proposal: Drawing Tablets

## Summary

Edit with a pen on a drawing tablet: the photo is on the tablet and on the main screen at the same time,
the pen works in both, and its pressure changes the brush.

## Why

- Painting masks and repairing spots is what a pen does better than a mouse. The masking spec asks for
  pressure already, but it was never built.
- **On Linux with Wayland, a pen most likely does nothing in Lumenark but move the cursor.** Desktops send pens only
  to programs that support the protocol for tablets. The window library (`winit` 0.30) does not. KWin
  has turned off its substitute (a pen that acts as a mouse), and Mutter has none. Fedora, the most
  important system for Lumenark, uses these desktops.
- The second window shows the photo on another screen, but nothing can be edited in it.

## What changes

1. **Pen input** on Linux, Windows, and macOS: position, pressure, tilt, eraser, and pen buttons
2. **Tablet window:** the second window gets the tools, so that the user can paint in it while the main
   window shows the same photo, the same edits, and where the pen is
3. **Brush:** pressure changes size, strength, or both
4. **Settings:** a new page, "Pen and tablet"

## Supported tablets

Lumenark uses the pen as the operating system reports it, and has no list of models. What a tablet can do
is asked when it is used.

| Kind | Examples | How it is used |
|---|---|---|
| Pen display | **XPPen Artist Ultra 16 (reference device)**, other XPPen Artist, Wacom Cintiq and One, Huion Kamvas | Second screen with the tablet window |
| Tablet without a screen | Wacom Intuos, XPPen Deco, Huion Inspiroy | Pen in the main window. The tablet window is not needed |
| Computer with a pen | Surface, Wacom-compatible laptops | Pen in the main window |

### Reference device

XPPen Artist Ultra 16, as far as shops and reviews describe it: 15.6-inch OLED screen with 3840 × 2160 pixels, 16,384 levels of
pressure, 60° tilt, multi-touch, two pens (X3 Pro), and the wireless ACK05 remote with keys and a dial.

- **Linux:** The kernel and `libwacom` do not list this model (checked in December 2026). They do list the
  ACK05 remote and, in the kernel, the similar Artist Pro 16 (Gen 2). It may need the driver of XPPen,
  which exists for Linux. How that driver presents the pen on Wayland is not known, and is the first
  thing to find out with the device.
- **Windows and macOS:** Needs the driver of XPPen. On Windows, "Windows Ink" must be on in it.

## Out of scope

- Wintab, the older interface on Windows
- Calibrating the pen, and choosing the screen it belongs to. The system or the driver does this
- Reading tablets directly by USB
- Rotation of the pen, wheels on pens, and brushes that change with tilt
- Pressure for repairs, which have one size each
- Tablets that show another computer's screen by network, like an iPad. They work as far as the
  system presents them as a screen and a pen

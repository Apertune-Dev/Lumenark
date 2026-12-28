# Drawing Tablets: Drivers and Known Problems

How to set up a drawing tablet with Lumenark, and what to do when something does not work.

## Supported Tablets

Lumenark uses the pen as the operating system reports it, and has no list of models. What a tablet can do is asked when it is used.

| Kind | Examples | How it is used |
|---|---|---|
| Pen display | XPPen Artist, Wacom Cintiq and One, Huion Kamvas | Second screen with the tablet window |
| Tablet without a screen | Wacom Intuos, XPPen Deco, Huion Inspiroy | Pen in the main window |
| Computer with a pen | Surface, Wacom-compatible laptops | Pen in the main window |

## Platform Support

| Platform | Pen as mouse | Pressure | Tilt | Eraser | Pen buttons | Tablet keys/dials |
|---|---|---|---|---|---|---|
| Linux, Wayland | Yes | Yes | Yes | Yes | Yes | Yes |
| Linux, X11 | Yes | No | No | No | No | No |
| Windows | Yes | Yes | Not yet | Not yet | Not yet | No |
| macOS | Yes | No | No | No | No | No |

## Drivers

### Linux

Most tablets work without a driver. The kernel and `libwacom` support many models.

**XPPen tablets** may need the driver from XPPen. Whether the driver presents the pen with pressure on Wayland depends on the model. To check what the system sees:

```bash
libinput list-devices
libinput debug-tablet
```

If the pen works as a mouse but without pressure on Wayland, the driver may present it as a mouse. Try without the driver first, and compare.

**Wayland vs X11:** On Wayland, Lumenark reads the pen directly through the `tablet-v2` protocol. On X11, the pen works as a mouse only. To try Wayland if you are on X11:

```bash
env -u WAYLAND_DISPLAY lumenark
```

(This forces X11. To go from X11 to Wayland, select "Wayland" at the login screen.)

### Windows

Install the driver from the tablet manufacturer. In the driver settings, turn on **Windows Ink**. Without it, the pen works as a mouse but without pressure.

### macOS

Install the driver from the tablet manufacturer. The driver may need permission in **System Settings → Privacy & Security → Accessibility**. On macOS, Lumenark cannot read pressure yet; the pen works as a mouse.

## Known Problems

### The pen paints like a mouse (no pressure)

**Wayland:** The desktop must support the `tablet-v2` protocol. GNOME and KDE Plasma do. If the desktop shows no tablet in its settings, the driver may present the pen as a mouse. Check with `libinput list-devices`.

**Windows:** Turn on "Windows Ink" in the tablet driver settings.

**macOS:** Lumenark cannot read pressure on macOS yet.

**X11:** Lumenark cannot read pressure on X11 yet. Switch to Wayland.

### The pen does nothing on title bars (GNOME)

On GNOME, the window library draws the title bars, and only the mouse can move or close windows there. The pen works everywhere else. This will be fixed with app-drawn title bars.

### Touch paints instead of moving the photo

In **Settings → Pen and tablet → Touch**, turn on "Fingers move and zoom the photo". The palm is ignored while a pen is near the tablet.

### The eraser end does not erase

On Wayland, the eraser is detected automatically. In **Settings → Pen and tablet**, check that the eraser is listed under "Found tablets". On other platforms, the eraser works as the normal tip.

### Tablet keys and dial do nothing

On Wayland, the desktop must report the tablet pad. Open **Settings → Pen and tablet → Keys and dial of the tablet**. If the tablet is listed, press a key or turn the dial to find it, then assign an action. Keys that the desktop uses itself are not in the list.

On other platforms, tablet keys usually send keyboard shortcuts, which work without configuration.

### The tablet window does not open on the tablet

In **Settings → Pen and tablet → Second window**, choose the screen. On Wayland, the window opens full screen on the chosen screen. If the tablet is unplugged, the window closes and opens again when the tablet is back.

### Two windows are slow at 4K

The window without the pen skips previews during a stroke and catches up within 200 ms after. A fast graphics card is recommended for two 4K windows.

## Getting Help

When asking for help, include:

- The tablet model
- The operating system and desktop (for Linux: GNOME, KDE, or other; Wayland or X11)
- Whether the pen works as a mouse
- Whether pressure works (draw in **Settings → Pen and tablet → Try the pen**)
- The output of `libinput list-devices` (Linux only)

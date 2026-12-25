# Design: Drawing Tablets

## Two screens

```
 Main screen                             Tablet
┌───────────────────────────┬────────┐  ┌──┬──────────────────────────┐
│                           │ Panels │  │B │                          │
│   Photo, own zoom         │ Layers │  │E │   Photo, zoomed in,      │
│        ◌ ← pen shown here │ Sliders│  │M │   painted with the pen   │
│                           │        │  │↶ │            ✎             │
├───────────────────────────┴────────┤  │↷ │                          │
│ Filmstrip                          │  │⋯ │                          │
└────────────────────────────────────┘  └──┴──────────────────────────┘
```

- The tablet window is the existing second window with tools, not a third kind of window. **Tools in the
  second window** turns them on. Without them, it stays a window for viewing.
- Both windows show the same session, tool, layer, and brush. There is one undo history.
- The outline of the brush, the red mask, and unfinished strokes appear in both. In the window without
  the pen, the outline is only a sign, and cannot be used.
- The bar has brush, eraser, repair, move, size, strength, show mask, undo, redo, and full screen. It can
  be on the left or the right, so the hand does not cover it. Targets are 44 points wide, which is about 9 mm
  with the usual scaling.
- The bar appears when a pen is used in the window for the first time, so that a window for viewing
  stays as it is. It can also be there always or never.
- If no brush mask is selected, painting creates a layer with one, like the button in the main window.
- Mask handles, crop, and color pickers stay in the main window at first.
- If the desktop mirrors the main screen on the tablet, no second window is needed. The settings say so
  and explain how to extend the desktop instead.

### Placing the window

The user chooses the screen in the settings. It is remembered by manufacturer and model on Wayland, also
if its cable moves to another connector, and by the name of the system elsewhere. This also closes the
known gap that the second window must be placed again after a restart. If two screens of the same model
are connected, only the connector tells them apart.
Programs cannot place windows on Wayland, but can fill a chosen screen. So there the window opens in full
screen, and leaving full screen lets the desktop decide where it goes. If the tablet is missing, the
window does not open, and it closes if the tablet is unplugged. It opens again when the tablet is back.
Unfinished strokes are kept. `egui` can only fill a screen, so the window opens in full screen on all
systems. The app asks for the list of screens every two seconds, because it is not told about changes.

### Speed

- Goal: a stroke appears on the tablet within 50 ms at 4K with a graphics card, and both windows together
  keep 30 frames per second. It is measured before and after.
- The window with the pen comes first. The other one may skip previews during a stroke, but is up to date
  within 200 ms after it.
- Both have the colors and HDR settings of their own screen, as they do now.

## Pen input

A new crate `lumenark-pen` reads pens and returns `PenEvent { window, position, pressure, tilt, tool,
buttons, phase }`. Like `lumenark-screen`, it keeps `unsafe` and the systems apart from the app.

| System | Source | State today |
|---|---|---|
| Linux, Wayland | `tablet-v2` on the connection of the window, with an own event queue | Was: no clicks, no pressure. Now implemented |
| Linux, X11 | XInput 2 | Works like a mouse, without pressure |
| Windows | Pointer messages. `winit` already passes on position and pressure. Eraser, buttons, and tilt need the messages themselves | Pressure arrives in `egui` and is used. Not tried |
| macOS | Tablet data of mouse events in AppKit | Works like a mouse, without pressure |

"State today" follows from the source code of `winit` and `egui`, and was not tried with a tablet.

- An `egui` plugin adds pen events to the input. Its `input_hook` is called for each window. The hook of
  `eframe` is called for the main window only.
- On Wayland, asking for tablets means that no mouse events arrive for the pen. So `lumenark-pen` must
  also produce them for the whole interface: hover, click, drag, and right click.
- Only one button of the pen counts at a time. So touching the tablet while moving the photo does not
  paint, and pressing a button by accident does not end a stroke.
- On GNOME, `winit` draws the title bars, and moves windows for the mouse only. The pen does nothing there.
- The cursor of the pen is chosen with the protocol for cursor shapes. Desktops without it may show none.
- On other systems, the mouse events of a pen stay as they are, and pressure is joined to them by time.
  No stroke may be painted twice.
- All positions between two frames are used, so that fast strokes have no corners.
- `winit` 0.31 supports pens on Wayland and Windows, but is a beta, and `eframe` uses 0.30. The interface of
  `lumenark-pen` is close to it, so that the crate can shrink later.
- The crate `octotablet` does something similar. It has one release (0.1.0) with older dependencies, and
  no X11 or macOS. It is a reference, not a dependency.

### Pen, touch, and mouse

- The eraser end removes from the mask, like Alt. Switching back restores the tool.
- Touch never paints, unless the user turns this off. One finger moves the photo and two zoom it. Touch is ignored while the pen is
  near the tablet and for 300 ms after, so that the palm does nothing.
- Pens without pressure paint like a mouse.

### Buttons of the tablet

Drivers usually send keys as shortcuts, which work already. If the desktop reports them as a tablet pad
(Wayland), they can be assigned to actions of Lumenark in the settings. The dial changes the brush size.

- Keys can have every action that has a keyboard shortcut, and work at the same places. At first they do
  nothing, because their places on the tablet are not known.
- Dials, rings, and strips change the size or strength of the brush, the zoom, the photo, or go through the
  history. Clockwise and up is more. A ring has 24 steps, and a strip 16. Dials need version 2 of the protocol.
- Holding a key for the brush size repeats it. Other actions happen once.
- While the settings page is open, using a key only shows it in the list, because keys have no names.
- Choices are stored by the name of the tablet. The desktop tells it only when a window has the keyboard.
- Keys that the desktop uses itself are not in the list.
- Actions are the same in all modes of a tablet, and the desktop is not told what they do, so it cannot
  show it on the screen.

## Pressure in strokes

- `BrushStroke` gets two optional lists with one value for each point: a factor for the radius and one for
  the strength. They are the result, not the pressure. So changing the settings later does not change
  finished strokes, and rendering needs no settings.
- Between points, values are interpolated. CPU and GPU use the same formula, and existing tests compare
  them. Empty lists mean 1 and give exactly the picture of today.
- Points are also kept if they are close but the pressure changed by more than 5%.
- If the pressure changes by more than about 3% from one point to the next, points are added between.
  Each point covers a circle, so quick strokes would have visible steps otherwise.
- A stroke that starts with exactly half of the pressure counts as one without pressure, because
  Windows reports this for touch screens that cannot measure it.
- The end of a stroke with pressure is smoothed. When the pen is lifted, the line ends where the pen was.
- The edit graph gets the next version. Older versions of the app cannot read it.
- The new lists are part of copies, layer templates, and XMP sidecars, like the strokes themselves. Following the
  lens correction moves the points. New points between them get values between theirs.

## Settings page "Pen and tablet"

| Setting | Choices | Default |
|---|---|---|
| Found tablets | Name, whether pressure, tilt, and eraser were seen, a field to try the pen, and help if there is no pressure | – |
| **Pen** | | |
| Pressure changes | Nothing, size, strength, both | Strength |
| Feel | Softer to firmer, with a curve. "Try" shows the result | Middle (linear) |
| Smallest size, smallest strength | 0 to 100% | 20%, 0% |
| Smooth strokes | 0 to 100% | 20% |
| Eraser end | Erases, does nothing | Erases |
| Lower button, upper button | Right click, move the photo, brush size, erase, undo, show mask, nothing | Move the photo, right click |
| **Tablet window** | | |
| Tools in the second window | When a pen is used there, always, never | When a pen is used there |
| Screen | List of screens, or where the desktop puts it | Where the desktop puts it |
| Open with the app if the tablet is connected | On, off | Off |
| Main window shows | Own part of the photo, same part as the tablet | Own part |
| Show the pen in the main window | On, off | On |
| Bar | Left, right | Left |
| **Touch** | | |
| Fingers move and zoom the photo | On, off | On |
| **Buttons of the tablet** | Action for each key and the dial. Only if the system reports them | Keys: nothing. Dial: brush size |

- The pressure choice is also next to the brush in the Mask tab, because it changes with the task.
- Screen and tablet buttons belong to the computer. They are not a part of settings profiles, and other
  settings are.
- Settings without effect on this system or tablet are grey and say why.
- Help without pressure names the likely reason: "Windows Ink" is off, the driver is missing, or on
  macOS a missing permission of the driver.

## Risks

| Risk | What to do |
|---|---|
| The driver of XPPen on Linux may present the pen as a mouse, which has no pressure | Find out first, with `libinput debug-tablet` and `libinput list-devices`. Document which driver to use |
| Reading `tablet-v2` on the connection of `winit` works with a simulated tablet in Weston, but was not tried with a real one | Check by hand. Until then, X11 is a way out (`env -u WAYLAND_DISPLAY lumenark`) |
| Two 4K previews may be too slow without a fast graphics card | The other window skips previews, see above |
| No tablet is available to the automatic tests | Simulated events for the logic, and by-hand checks for each system |

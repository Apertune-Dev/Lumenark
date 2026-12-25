## ADDED Requirements

### Requirement: Pen Input

The UI SHALL be usable with the pen of a drawing tablet on Linux (Wayland and X11), Windows, and macOS,
without support for single models. Pressure, tilt, eraser, and pen buttons SHALL be read as far as the
operating system reports them.

#### Scenario: Pen instead of a mouse
- **WHEN** a user points, taps, or drags with a pen anywhere in the app
- **THEN** it SHALL work like the mouse, also on a Wayland desktop that does not imitate a mouse

#### Scenario: Pen without pressure
- **WHEN** the system reports no pressure for a pen
- **THEN** it SHALL paint like a mouse
- **THEN** the settings SHALL say that there is no pressure, and name likely reasons

#### Scenario: Palm on the tablet
- **WHEN** the hand touches the tablet while the pen is near it
- **THEN** nothing SHALL be painted, moved, or zoomed by the touch

#### Scenario: Fingers
- **WHEN** a user moves one or two fingers on the photo while no pen is near
- **THEN** the photo SHALL be moved or zoomed, and nothing SHALL be painted

### Requirement: Tablet Window

The secondary window SHALL offer tools for painting masks and repairs, so that a photo can be edited on
a pen display while the main window shows it as well.

#### Scenario: Photo on both screens
- **WHEN** a user paints with the pen in the tablet window
- **THEN** both windows SHALL show the stroke while it is painted
- **THEN** the main window SHALL show where the pen is, unless the user turned this off
- **THEN** each window SHALL use the colors of its own screen

#### Scenario: Zoom
- **WHEN** a user zooms or moves the photo in the tablet window
- **THEN** the main window SHALL keep its own part of the photo, or follow if the user chose that

#### Scenario: One history
- **WHEN** a user undoes a step in one of the windows
- **THEN** it SHALL be undone in both

#### Scenario: Painting without a mask
- **WHEN** a user paints with the brush and no brush mask is selected
- **THEN** a layer with a brush mask SHALL be created for the stroke

#### Scenario: Tablet connected at the start
- **WHEN** the user chose to open the window with the app, and the tablet is connected
- **THEN** the window SHALL open on the screen that the user chose

#### Scenario: Tablet unplugged
- **WHEN** the screen of the tablet disappears
- **THEN** the window SHALL close, and all strokes SHALL be kept
- **THEN** the main window SHALL stay as it is
- **WHEN** the screen is connected again
- **THEN** the window SHALL open there again

### Requirement: Pen and Tablet Settings

The settings SHALL have a page for pens and tablets, with the found tablets, a field to try the pen,
pressure, pen buttons, touch, and the tablet window. It SHALL also be usable without a connected tablet.

#### Scenario: Try the pen
- **WHEN** a user draws in the field of this page
- **THEN** the line SHALL show the chosen pressure settings, and no photo SHALL be changed

#### Scenario: Pen buttons
- **WHEN** a user chooses an action for a pen button and presses it
- **THEN** this action SHALL happen in both windows

#### Scenario: Keys and dial of a tablet
- **WHEN** the system reports the keys or the dial of a tablet to the app
- **THEN** the user SHALL be able to choose an action for each of them
- **WHEN** a driver sends keyboard shortcuts instead
- **THEN** they SHALL work like those of a keyboard

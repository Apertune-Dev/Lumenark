# UI Framework Spec

UI toolkit selection and user interface requirements.

**Decision: `egui` / `eframe`** (confirmed by project owner). See
`docs/ui-framework-decision.md` for the full evaluation including GPUI, iced,
Tauri, Slint, and Dioxus.

## Requirements

### Requirement: UI Framework

The UI framework SHALL be `egui` with `eframe` as the application shell.
Supporting crates: `egui_dock` (dockable panels), `egui_extras` (extended
widgets), `rfd` (native file dialogs).

#### Scenario: Framework isolated to frontend crate
- **WHEN** the workspace is built
- **THEN** only the `lumenark-app` crate SHALL depend on `egui`/`eframe`
- **THEN** all core crates (`lumenark-core`, `lumenark-image`, `lumenark-catalog`,
  `lumenark-ai`, `lumenark-mcp`) SHALL remain UI-framework-agnostic

### Requirement: GPU-Accelerated Image Canvas

The image preview canvas SHALL render via `wgpu` textures at interactive frame
rates, independent of the UI framework's own rendering.

#### Scenario: Smooth zoom and pan
- **WHEN** a user zooms or pans a 50 MP image preview
- **THEN** the frame rate SHALL remain at or above 30 FPS on mid-range hardware

#### Scenario: Slider drag preview
- **WHEN** a user drags an exposure or color slider
- **THEN** the preview SHALL update within 100 ms on mid-range hardware

### Requirement: Dockable Panel Layout

The UI SHALL provide dockable, resizable, and collapsible panels arranged in a
workspace similar to Lightroom/Capture One (library panel left, tools right,
filmstrip bottom, image canvas center).

#### Scenario: Rearrange panels
- **WHEN** a user drags a panel tab to a new dock position
- **THEN** the layout SHALL update and persist across sessions

#### Scenario: Collapse panel
- **WHEN** a user collapses a panel
- **THEN** the image canvas SHALL expand to fill the freed space

### Requirement: Module Switcher

The UI SHALL provide a module switcher at the top right with Library, Develop,
Layers, and Export, in that order. The active module SHALL be highlighted with
the accent color.

#### Scenario: Switch module
- **WHEN** a user selects a module
- **THEN** its tools SHALL be shown and the open image SHALL stay open

### Requirement: Zoom Indicator

The canvas SHALL show the zoom as screen pixels per image pixel, and SHALL mark
when the image is fitted to the window.

#### Scenario: Fitted image
- **WHEN** an image is fitted to the window at 11% of its size
- **THEN** the indicator SHALL read "Fit 11%"

### Requirement: Custom Widget Set

The UI SHALL provide custom-painted widgets for: histogram (RGB + luminosity),
tone curve editor, color wheels (grading), before/after slider, star rating,
color label picker, and layer stack with drag-and-drop reordering.

#### Scenario: Tone curve editing
- **WHEN** a user drags a point on the tone curve
- **THEN** the curve SHALL update smoothly and the preview SHALL reflect the change

### Requirement: Keyboard Shortcut System

The application SHALL provide a comprehensive, user-customizable keyboard
shortcut system covering all frequently used operations. Shortcuts SHALL be
context-aware (different shortcuts active in different modules/views).

#### Scenario: Culling workflow
- **WHEN** a user reviews images in loupe view
- **THEN** they SHALL be able to flag (P/X), rate (0-5), color label (6-9),
  and advance (Right arrow) using only the keyboard
- **THEN** keys 6-9 SHALL set red, yellow, green, and blue by default, and the
  other labels SHALL be available for custom shortcuts

#### Scenario: Develop module shortcuts
- **WHEN** a user is in the Develop module
- **THEN** they SHALL be able to: toggle before/after (\\), cycle through
  layers (Tab), toggle layer visibility (V), show mask overlay (O),
  and reset current tool (Double-click slider label)

#### Scenario: View navigation shortcuts
- **WHEN** a user is navigating the library
- **THEN** they SHALL be able to: switch to grid (G), loupe (E), compare (C),
  enter focus mode (F), and toggle filmstrip (T)

#### Scenario: Customize shortcuts
- **WHEN** a user opens the keyboard shortcut settings
- **THEN** they SHALL see all available commands grouped by category
- **THEN** they SHALL be able to reassign any shortcut
- **THEN** conflicts SHALL be detected and highlighted
- **THEN** shortcuts SHALL be exportable/importable as a file for sharing

#### Scenario: Shortcut conflict resolution
- **WHEN** a user assigns a shortcut that conflicts with an existing one
- **THEN** the system SHALL warn about the conflict
- **THEN** the user SHALL choose to replace, merge (context-dependent), or cancel

### Requirement: Focus Mode

The application SHALL provide a Focus Mode that maximizes the image viewing
area by temporarily hiding all panels, toolbars, and the filmstrip. Focus Mode
SHALL be toggleable via keyboard shortcut and SHALL remember the previous
panel layout when exiting.

#### Scenario: Enter focus mode
- **WHEN** a user presses the Focus Mode shortcut (default: F) or clicks the
  focus mode button
- **THEN** all panels (left, right), toolbar, title bar, and filmstrip SHALL
  hide with a smooth transition
- **THEN** the image SHALL expand to fill the entire window
- **THEN** a minimal overlay SHALL show basic info (filename, zoom level) that
  fades out after 2 seconds of inactivity

#### Scenario: Exit focus mode
- **WHEN** a user presses the Focus Mode shortcut again or presses Escape
- **THEN** all panels SHALL return to their previous positions and sizes
- **THEN** the previous view state SHALL be fully restored

#### Scenario: Work in focus mode
- **WHEN** a user is in focus mode
- **THEN** they SHALL still be able to: zoom (scroll/pinch), pan (drag),
  navigate images (arrow keys), rate (0-5), flag (P/X), and toggle
  before/after (\\)
- **THEN** a minimal floating toolbar SHALL appear on mouse movement near
  the bottom edge, providing quick access to common tools

#### Scenario: Focus mode with secondary monitor
- **WHEN** a user is in focus mode with a secondary loupe window open
- **THEN** the secondary window SHALL remain visible and independent
- **THEN** focus mode SHALL only affect the primary window

### Requirement: Dark and Light Themes

The UI SHALL support both dark and light themes, with dark as the default.

#### Scenario: Theme switch
- **WHEN** a user switches the theme in settings
- **THEN** all panels, canvas surround, and widgets SHALL update without restart

### Requirement: Theme Customization

Users SHALL be able to customize the visual theme beyond simple dark/light
switching. Theme settings SHALL include:

- **Base theme**: choice of dark or light foundation
- **Accent color**: user-selectable accent color from a palette or custom picker
- **Panel density**: comfortable (spacious) vs compact (dense) panel spacing
- **Canvas background**: a choice of neutral greys, from black to white, for the
  area surrounding the image. Tints are not offered because they affect how the
  user judges color
- **Font size**: UI scale adjustment for accessibility

Preset themes SHALL be provided as starting points (e.g. "Lumenark Dark",
"Lumenark Light", "Nordic Light", "Studio Pro" — see `mockups/`), and users
SHALL be able to modify any preset and save it as a custom theme.

#### Scenario: Customize accent color
- **WHEN** a user changes the accent color from blue to orange in settings
- **THEN** all accent-colored UI elements (active states, sliders, highlights,
  module switcher) SHALL update immediately
- **THEN** the choice SHALL persist across sessions

#### Scenario: Save custom theme
- **WHEN** a user modifies a preset theme and saves it as "My Theme"
- **THEN** "My Theme" SHALL appear in the theme selector alongside presets
- **THEN** the custom theme SHALL be exportable as a file for sharing

#### Scenario: Panel density adjustment
- **WHEN** a user switches panel density from "comfortable" to "compact"
- **THEN** panel padding, row heights, and font sizes SHALL adjust to fit more
  information on screen
- **THEN** the canvas area SHALL expand proportionally

### Requirement: Theme Legibility

Theme settings SHALL show the contrast ratio of text against its background, and
the system SHALL warn before saving a theme with a ratio below 4.5 to 1.

#### Scenario: Low contrast accent
- **WHEN** a user saves a theme whose accent text has a contrast of 3 to 1
- **THEN** the system SHALL warn that the text is too faint

### Requirement: Multi-Monitor Support

The UI SHALL support displaying the loupe/secondary view on a second monitor
while the main workspace remains on the primary display.

#### Scenario: Second window loupe
- **WHEN** a user opens a secondary viewer window and moves it to another monitor
- **THEN** the secondary window SHALL show the same image at independent zoom/pan

### Requirement: Info Panel Shot Data

The Info tab of the Develop module SHALL display the ISO and the shutter speed
of the photo when its metadata contains them, alongside the camera and lens
data. A value that the metadata does not contain SHALL NOT be shown as an
empty row.

#### Scenario: ISO and shutter speed
- **WHEN** a user opens the Info tab of a photo whose metadata contains ISO 400 and a shutter speed of 1/250 s
- **THEN** the panel SHALL show the ISO and the shutter speed next to the camera and lens data

#### Scenario: Missing values
- **WHEN** the metadata of a photo does not contain an ISO or a shutter speed
- **THEN** the panel SHALL omit the row of the missing value

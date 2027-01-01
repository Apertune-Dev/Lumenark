# UI Framework Spec

## Purpose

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

#### Scenario: Click on a title
- **WHEN** a user clicks on the title of a panel that is not on top of another one
- **THEN** the panel SHALL collapse, or open again

### Requirement: Size at the Start

The window SHALL start with room for the tool bar of Develop in one row. It SHALL fill the screen if it does not fit.

#### Scenario: Small screen
- **WHEN** the app starts on a screen with 1920 x 1080 pixels and a scaling of 150%
- **THEN** the window SHALL be maximized

### Requirement: Module Switcher

The UI SHALL provide a module switcher at the top right with Library, Develop,
Export, and Print, in that order. The active module SHALL be highlighted with
the accent color. Layers SHALL be part of the Develop module. Photos SHALL be
added in the Library module only. If the library is not available, it SHALL
offer to open single photos.

#### Scenario: Switch module
- **WHEN** a user selects a module
- **THEN** its tools SHALL be shown and the open image SHALL stay open

### Requirement: Print Module

The Print module SHALL show a settings panel (layout template, page setup,
color management, print sharpening, DPI, printer chooser, copies), a page
preview with optional guides (margins, cell borders — never printed), and a
filmstrip of the photos to print. The photos SHALL come from the current
Library selection or the open photo in Develop, with their current edits and
texts whenever the module is opened. Print settings SHALL persist
as named presets, stored like export presets.

#### Scenario: Print the library selection
- **WHEN** a user selects photos in the Library and opens the Print module
- **THEN** the selected photos SHALL appear in the filmstrip and on the page preview

#### Scenario: Print the open photo
- **WHEN** a user opens the Print module from Develop with a photo open
- **THEN** the open photo SHALL be the one composed on the page

#### Scenario: Missing photo
- **WHEN** the original of one of two photos was moved
- **THEN** the Print module SHALL say that one photo could not be loaded and will not be printed

#### Scenario: Back from Develop
- **WHEN** a user opens the Print module, changes the photo in Develop, and opens the Print module again
- **THEN** the preview and the print SHALL have the new edits

#### Scenario: Guides of a later page
- **WHEN** a user looks at the second page with guides, and its photo has another shape than that of the first page
- **THEN** the guides SHALL fit to the photo of the second page

#### Scenario: Guides are not printed
- **WHEN** a user enables margin and cell guides in the preview
- **THEN** the guides SHALL be visible in the preview
- **AND** the printed page or PDF SHALL NOT contain the guides

### Requirement: Zoom Indicator

The canvas SHALL show the zoom as screen pixels per image pixel, and SHALL mark
when the image is fitted to the window.

#### Scenario: Fitted image
- **WHEN** an image is fitted to the window at 11% of its size
- **THEN** the indicator SHALL read "Fit 11%"

### Requirement: Status Bar

The status bar SHALL show the latest message, and at its end what runs in the background, was found, or is left to do. Numbers at
its end SHALL only be about that. The size of the library SHALL NOT be there, because beside the moving circle it looks like the
number of photos that are being changed. The Library shows it in its sidebar.

#### Scenario: Nothing runs
- **WHEN** nothing runs in the background
- **THEN** the end of the status bar SHALL NOT show how many photos the library has, in any module

#### Scenario: Work on one photo
- **WHEN** the noise of the open photo is removed, and the library has 5000 photos
- **THEN** the status bar SHALL show the moving circle without the number 5000

#### Scenario: Work on several photos
- **WHEN** an import runs
- **THEN** the status bar SHALL show how many of its photos are done, and how many it has

### Requirement: Custom Widget Set

The UI SHALL provide custom-painted widgets for: histogram (RGB + luminosity),
tone curve editor, color wheels (grading), before/after slider, star rating,
color label picker, and layer stack with drag-and-drop reordering.

#### Scenario: Tone curve editing
- **WHEN** a user drags a point on the tone curve
- **THEN** the curve SHALL update smoothly and the preview SHALL reflect the change

### Requirement: Switches

Settings that are on or off SHALL be shown as switches with a knob that is on the right if the setting is on. The state
SHALL be visible without relying on color. A click on the text SHALL change the setting as well, and the keyboard SHALL
work like for a check box. Below each other, the switches SHALL be at the end of the row, with the text at the start.
A choice between a few short values SHALL be shown as one bar with all of them.

#### Scenario: Turn a setting on
- **WHEN** a user clicks on a switch that is off, or on its text
- **THEN** the knob SHALL move to the right, and the switch SHALL get the accent color of the theme

#### Scenario: Different values
- **WHEN** several photos are selected, and only some of them are in a folder
- **THEN** the knob of the switch for this folder SHALL be in the middle

### Requirement: Sections and Sliders

Groups of settings in Develop SHALL have a title over the whole width that hides or shows them with a click. A group
SHALL show a mark and a button to reset it only if it contains changes. Sliders SHALL use the width of the panel, and
SHALL be filled from the value that changes nothing.

#### Scenario: Reset a group
- **WHEN** a user changes the temperature
- **THEN** the title of the white balance SHALL show a mark and "Reset"
- **THEN** both SHALL disappear after a click on "Reset"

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

#### Scenario: Same key in different modules
- **WHEN** a user assigns a key for the Library that is used only in Develop
- **THEN** both SHALL keep the key, and no conflict SHALL be shown

#### Scenario: No key
- **WHEN** a user removes the key of an action
- **THEN** the action SHALL have no shortcut, and SHALL stay available as a button

### Requirement: Focus Mode

The application SHALL provide a Focus Mode that maximizes the image viewing area by temporarily hiding all
panels, toolbars, and the filmstrip. Focus Mode SHALL be toggleable via keyboard shortcut and SHALL
remember the previous panel layout when exiting. It SHALL be available in Develop and in the Library.

#### Scenario: Enter focus mode
- **WHEN** a user presses the Focus Mode shortcut (default: F) or clicks the focus mode button
- **THEN** all panels (left, right), toolbar, title bar, and filmstrip SHALL hide with a smooth transition
- **THEN** the image SHALL expand to fill the entire window
- **THEN** a minimal overlay SHALL show basic info (filename, zoom level) that fades out after 2 seconds of
  inactivity

#### Scenario: Enter focus mode from the grid
- **WHEN** a user enters focus mode while the Library shows the grid
- **THEN** the selected photo SHALL be shown
- **THEN** exiting SHALL return to the grid

#### Scenario: Exit focus mode
- **WHEN** a user presses the Focus Mode shortcut again or presses Escape
- **THEN** all panels SHALL return to their previous positions and sizes
- **THEN** the previous view state SHALL be restored, except for the zoom and comparison of another photo

#### Scenario: Work in focus mode
- **WHEN** a user is in focus mode
- **THEN** they SHALL still be able to: zoom (scroll/pinch), pan (drag), navigate images (arrow keys), rate
  (0-5), flag (P/X), undo and redo, and toggle before/after (\\)
- **THEN** a minimal floating toolbar SHALL appear on mouse movement near the bottom edge, providing quick
  access to common tools
- **THEN** errors SHALL be shown, since the status bar is hidden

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

The UI SHALL support displaying the loupe/secondary view on a second monitor while the main workspace
remains on the primary display. The second window SHALL let the user choose which photo it follows:
the photo that is selected in the Library, or the latest photo that a tethered session or a watched
folder imported.

#### Scenario: Second window loupe
- **WHEN** a user opens a secondary viewer window and moves it to another monitor
- **THEN** the secondary window SHALL show the same image at independent zoom/pan
- **THEN** changes of the image SHALL appear in both windows

#### Scenario: Second window with the grid
- **WHEN** the main window shows the grid of the Library and the user selects a photo
- **THEN** the secondary window SHALL show this photo
- **THEN** the main window SHALL keep showing the grid

#### Scenario: Full screen
- **WHEN** a user presses the Focus Mode shortcut in the secondary window or clicks its full screen button
- **THEN** the image SHALL fill the screen on which the window is
- **THEN** Escape SHALL bring back the window

#### Scenario: Shortcuts
- **WHEN** a user presses a shortcut while the secondary window is active
- **THEN** it SHALL work like in the main window

#### Scenario: Choose what the second window follows
- **WHEN** a user opens the second window
- **THEN** they SHALL be able to choose between the selected photo and the latest capture
- **THEN** the choice SHALL be remembered for the next start of the application

#### Scenario: Follow the latest capture
- **WHEN** the second window follows the latest capture
- **THEN** selecting a photo in the Library SHALL NOT change what the second window shows
- **THEN** full screen, the colors of the screen, and the independent zoom SHALL work like for a
  selected photo

#### Scenario: Back to the selected photo
- **WHEN** the user switches the second window back to the selected photo
- **THEN** it SHALL show the photo that is selected in the Library

### Requirement: Info Panel Shot Data

The History tab of the Develop module SHALL show what is known about the photo
below the snapshots and steps: its file, size, and capture time, the camera and
lens data, and the ISO and the shutter speed when its metadata contains them.
A value that the metadata does not contain SHALL NOT be shown as an empty row.

#### Scenario: ISO and shutter speed
- **WHEN** a user opens the History tab of a photo whose metadata contains ISO 400 and a shutter speed of 1/250 s
- **THEN** the panel SHALL show the ISO and the shutter speed next to the camera and lens data

#### Scenario: Missing values
- **WHEN** the metadata of a photo does not contain an ISO or a shutter speed
- **THEN** the panel SHALL omit the row of the missing value

#### Scenario: Long history
- **WHEN** a photo has more steps than fit into the panel
- **THEN** the user SHALL reach the photo info by scrolling, or by closing the list of steps

#### Scenario: Locked photo
- **WHEN** a user may not change a photo of a shared project
- **THEN** the photo info SHALL stay readable, and the history SHALL NOT change the photo

### Requirement: Info Panel Location

The photo info in the History tab of the Develop module SHALL display the location of a photo
when its metadata contains GPS coordinates: the coordinates themselves,
the name of the place the photo was taken, and a map centered on the
location. A photo whose metadata does not contain GPS coordinates SHALL
NOT show a location row or a map.

The place name SHALL be resolved offline, from data bundled with the
application. Resolving a place name SHALL NOT send the coordinates of a
photo to an external service.

The map SHALL display OpenStreetMap tiles with visible attribution, and
SHALL cache fetched tiles locally so that previously viewed areas remain
available without a network connection.

The settings SHALL have a switch for the map, which is on at first. While it
is off, the application SHALL NOT contact the tile servers, and the panel
SHALL still show the coordinates and the place name. Settings profiles SHALL
NOT contain or change this switch.

The attribution of the place-name data SHALL be given in the About dialog
of the application, not in this panel.

#### Scenario: Photo with GPS coordinates
- **WHEN** a user scrolls to the photo info of a photo whose metadata contains GPS coordinates
- **THEN** the panel SHALL show the coordinates, the name of the place, and a map centered on the location

#### Scenario: Photo without GPS coordinates
- **WHEN** the metadata of a photo does not contain GPS coordinates
- **THEN** the panel SHALL omit the location row and the map

#### Scenario: Offline place name
- **WHEN** the panel resolves the place name of a photo
- **THEN** the resolution SHALL happen locally, without a network request that carries the coordinates

#### Scenario: Map tiles and attribution
- **WHEN** the panel shows the map
- **THEN** the map SHALL show OpenStreetMap attribution
- **AND** tiles the application has fetched before SHALL be shown without a network connection

#### Scenario: Map turned off
- **WHEN** a user turns off the map in the settings and scrolls to the photo info of a photo with GPS coordinates
- **THEN** the panel SHALL show the coordinates and the place name without a map
- **AND** the application SHALL NOT request tiles, also after a restart or after switching the settings profile

#### Scenario: Map out of sight
- **WHEN** a user opens the History tab, and only a small part of the map, or nothing of it, is visible
- **THEN** the application SHALL NOT request tiles before the user scrolls to the map

### Requirement: Panels Stay Available

Panels SHALL not be closable as long as there is no way to open them again.

#### Scenario: Panel tabs
- **WHEN** a user moves panels around
- **THEN** every panel SHALL still be reachable

### Requirement: Shortcuts and Text Input

Shortcuts SHALL be ignored while the user types text, and only then.

#### Scenario: Rename with shortcut characters
- **WHEN** a user presses Delete or types "[" while renaming a layer
- **THEN** only the name SHALL change

#### Scenario: Shortcut after using a slider
- **WHEN** a user changed a slider and then presses a shortcut
- **THEN** the shortcut SHALL work

### Requirement: Settings Persist

The theme, the JPEG quality, and the panel layout SHALL persist across sessions.
Damaged settings SHALL be replaced by defaults and SHALL NOT prevent the start.

#### Scenario: Restart
- **WHEN** a user chooses the light theme and restarts the app
- **THEN** the light theme SHALL be active from the start

### Requirement: Functions Are Visible

Every function SHALL be available through a visible control or a right-click menu.
Keys and gestures SHALL only be shortcuts for them. Selecting several items with
Ctrl (Cmd on macOS) or Shift is excepted.

#### Scenario: Show a mask without the keyboard
- **WHEN** a user switches on "Show mask"
- **THEN** the mask of the selected layer SHALL stay visible until it is switched off

#### Scenario: Erase without the keyboard
- **WHEN** a user chooses "Erase" and drags on the photo
- **THEN** the stroke SHALL remove from the mask

#### Scenario: Zoom while painting
- **WHEN** a user clicks a zoom button while the brush is active
- **THEN** the zoom SHALL change and nothing SHALL be painted

### Requirement: Develop Tool Bar

The Develop module SHALL show a bar above the photo with buttons for moving, cropping,
straightening, picking a neutral gray, dodging and burning, brush, linear gradient, radial gradient, brightness range, and subject, and for
showing the photo without edits, the mask, and the filmstrip. The active tool SHALL be
highlighted with the accent color. What is shown SHALL be marked in another way, because several can be on. Related
buttons SHALL be in groups. The buttons SHALL show icons only if there is no room for their names, and the bar SHALL have
two rows if a narrow window has no room for one.

#### Scenario: Tool for an area with the background selected
- **WHEN** the background is selected and a user drags with the linear gradient tool
- **THEN** a new layer with this gradient as mask SHALL be created and selected

#### Scenario: Tool for an area with a layer selected
- **WHEN** a layer is selected and a user drags with the linear gradient tool
- **THEN** the gradient SHALL be added to the mask of this layer

#### Scenario: Pick a neutral gray
- **WHEN** a user clicks the button for gray, or presses its shortcut (W)
- **THEN** the tool SHALL become active, and the sliders of the white balance SHALL be shown

### Requirement: Filmstrip

The Develop module SHALL show the photos that the library shows, in the same order, in a
strip below the photo that scrolls sideways. It SHALL highlight the open photo, show its
position, and offer its rating, color label, and flag. Users SHALL be able to hide it (T).

#### Scenario: Next photo
- **WHEN** a user presses the right arrow key, or the button for the next photo
- **THEN** the edits of the open photo SHALL be saved and the next photo SHALL open

#### Scenario: Stepping quickly
- **WHEN** a user goes on to another photo while one is loading
- **THEN** only the last chosen photo SHALL be loaded afterwards

### Requirement: Develop Tabs

The Develop module SHALL group its settings beside the photo into tabs, each with an icon and
a name: Looks, Light, Color, Detail, Mask, Lens, Crop, and History. A mark SHALL show which tabs contain
changes. The app SHALL remember the tab.

#### Scenario: Tabs for layers
- **WHEN** Light, Color, or Mask is open
- **THEN** the layer stack SHALL be visible and the settings SHALL belong to the selected layer

#### Scenario: Crop
- **WHEN** a user opens the Crop tab or chooses the crop tool
- **THEN** both SHALL be active, and closing one SHALL close the other
- **THEN** the previous tab SHALL be shown afterwards

#### Scenario: Paint a mask
- **WHEN** a user chooses the brush
- **THEN** the Mask tab with the settings of the brush SHALL open

#### Scenario: Looks and presets
- **WHEN** a user opens the Looks tab
- **THEN** the camera profile, the looks, and the presets SHALL be shown, without the layer stack
- **THEN** the other tabs SHALL NOT show them

#### Scenario: Tool with settings in a tab
- **WHEN** the tool for cropping, repairs, picking a color, or color charts is active, and the user opens another tab
- **THEN** the tool SHALL end, because its settings are in the tab that closes
- **THEN** the brush SHALL stay active, so that the user can paint while changing the light of a layer

#### Scenario: Tab of an older version
- **WHEN** the Info tab of an older version was open last
- **THEN** the History tab SHALL open, which has its content

### Requirement: Detail Tab

The Develop module SHALL have a tab with an icon for sharpening and noise reduction, between
Color and Mask. It SHALL belong to the selected layer and show the layer stack, like the tabs for
light and color.

#### Scenario: View at 100%
- **WHEN** the Detail tab is open
- **THEN** a part of the photo SHALL be shown at 100% instead of the histogram
- **THEN** a frame on the photo SHALL mark this part

#### Scenario: Look at another part
- **WHEN** a user clicks on the photo with the cursor, or drags in the 100% view
- **THEN** the view SHALL show that part, and SHALL not leave the photo

#### Scenario: Before
- **WHEN** a user turns on the before view
- **THEN** the 100% view SHALL show the photo without edits as well

### Requirement: Color Wheels

The Color tab SHALL show one color wheel each for shadows, midtones, and highlights. The
direction from the center SHALL be the hue, and the distance the saturation.

#### Scenario: Add a color
- **WHEN** a user clicks or drags in a wheel
- **THEN** the color SHALL follow the pointer, and the preview SHALL show it
- **THEN** the sliders below SHALL show the values of this wheel

#### Scenario: Outside the wheel
- **WHEN** a user drags beyond the edge
- **THEN** the hue SHALL still follow, at full saturation

#### Scenario: Remove a color
- **WHEN** a user double-clicks a wheel
- **THEN** its color SHALL be removed

### Requirement: Color Mixer Swatches

The Color tab SHALL show a swatch for each range of the color mixer, and sliders for the selected
one. Changed ranges SHALL be marked.

#### Scenario: Another range
- **WHEN** a user changes the saturation of one color and then clicks the swatch of another
- **THEN** the sliders SHALL show the values of the other color
- **THEN** the swatch of the first color SHALL be marked as changed

### Requirement: Repair Tool

The tool bar SHALL have a tool for repairs (Q). While it is active, all repairs SHALL be shown as
outlines on the photo, and their settings SHALL replace the content of the tabs beside it.

#### Scenario: Select a repair
- **WHEN** a user clicks on the outline of a repair or inside it
- **THEN** its source SHALL be shown, and the settings SHALL change this repair

#### Scenario: Move
- **WHEN** a user drags a repair or its source
- **THEN** only the dragged one SHALL move, and the preview SHALL follow

#### Scenario: Other source
- **WHEN** a user chooses "Other source"
- **THEN** the area SHALL be replaced with a different part of the photo

#### Scenario: Keys
- **WHEN** a user presses the keys for the brush size or for deleting while the tool is active
- **THEN** they SHALL change the repair, and not a brush or layer

### Requirement: Dust and Copying in the Repair Tool

The settings of the repair tool and the Detail tab SHALL have a button to find dust with a
sensitivity. The repair tool SHALL also have buttons to copy and paste all repairs. The menu of photos in the Library SHALL offer to paste copied repairs.

#### Scenario: Responsive window
- **WHEN** dust is searched or repairs are pasted
- **THEN** the window SHALL stay usable
- **THEN** the user SHALL be told how many repairs or photos changed

### Requirement: About Dialog

The application SHALL provide an About dialog that shows the version of
the application, its license, and the credits of the data and data
sources it bundles or uses. Each credit SHALL name the source and its
license, with a link where the license requires one. The credits SHALL
include the lens database, and SHALL gain an entry for every data
source the application adds, such as map tiles and place-name data.

The application SHALL provide a menu button with a hamburger icon in
the main window's toolbar, in place of a dedicated settings button.
The menu SHALL contain entries for the settings, the catalog backups,
reporting a problem, the About dialog, and exiting the application. All but the last open
their windows; the exit entry closes the application like the
window's close button.

#### Scenario: Open the About dialog
- **WHEN** a user opens the About dialog
- **THEN** the dialog SHALL show the version of the application, its Apache-2.0 license, and the list of credits

#### Scenario: Open from the application menu
- **WHEN** a user chooses About in the hamburger menu
- **THEN** the About dialog SHALL open

#### Scenario: Application menu entries
- **WHEN** a user opens the hamburger menu
- **THEN** it SHALL show entries for the settings, the catalog backups, reporting a problem, the About dialog, and exit

#### Scenario: Exit from the application menu
- **WHEN** a user chooses Exit in the hamburger menu
- **THEN** the application SHALL close like the window's close button, saving settings and edits

#### Scenario: Lens data credit
- **WHEN** a user opens the About dialog
- **THEN** the credits SHALL include the Lensfun lens database with its CC BY-SA 3.0 license and a link to the license

#### Scenario: Credit for every data source
- **WHEN** the application bundles or uses a data source whose license requires attribution
- **THEN** the About dialog SHALL list a credit naming the source and its license

### Requirement: Export Module

The application SHALL provide a single Export module that contains all
export functionality, for one photo and for batches. The application
SHALL NOT provide separate export dialogs for single photos and batches.

The module SHALL show the photos queued for export with their thumbnails
and names, the export settings (format, quality, bit depth, color space,
resize, output sharpening, metadata, watermark, destination, and the
policy for existing files), and the available export presets. Selecting a preset SHALL apply
its settings to the shown controls. The export SHALL run as a background
job, like today.

Photos reach the module through a queue: an export action in Develop
adds the open photo, and an export action in the Library queues the
selected photos. The user SHALL be able to remove single photos from the
queue, or all of them, without removing them from the library.

The switch to the Export module SHALL be disabled while there is nothing
to export, and SHALL tell the user why.

#### Scenario: Nothing to export
- **WHEN** the queue is empty and no photo is selected in the Library
- **THEN** the switch to the Export module SHALL be disabled

#### Scenario: Open the module with selected photos
- **WHEN** the queue is empty and a user opens the module from the Library
- **THEN** the selected photos SHALL be queued

#### Scenario: Open the module with an open photo
- **WHEN** the queue is empty and a user opens the module from Develop
- **THEN** the photo that is open there SHALL be queued

#### Scenario: Open the module after an export
- **WHEN** all queued photos are exported, the user saw the result, and opens the module again
- **THEN** the queue SHALL count as empty

#### Scenario: Remove a photo from the queue
- **WHEN** a user removes a photo from the queue
- **THEN** the other queued photos SHALL stay queued
- **AND** the removed photo SHALL stay in the library

#### Scenario: Export photos from Develop
- **WHEN** a user clicks the export button above the photo in the Develop module
- **THEN** that photo SHALL be added to the queue, and the other queued photos SHALL stay queued
- **AND** Develop SHALL stay open, and the user SHALL be told how many photos are queued

#### Scenario: Add a photo during an export
- **WHEN** a user adds a photo from Develop while an export runs
- **THEN** it SHALL wait in the queue, and the next export SHALL leave out the finished photos

#### Scenario: Export a selection from the Library
- **WHEN** a user chooses to export the selected photos in the Library
- **THEN** the Export module SHALL open with the selection queued
- **AND** all queued photos SHALL be exported with the settings shown in the module

While an export runs, the module SHALL show the state of every photo and
the overall progress, and SHALL offer to cancel. Photos of one export
SHALL NOT replace each other, even if their file names are the same.

#### Scenario: Photos with the same file name
- **WHEN** a user exports two photos named `a.jpg` with the policy to overwrite files
- **THEN** both SHALL be written, the second one with a number in its name

#### Scenario: Cancel an export
- **WHEN** a user cancels a running export
- **THEN** it SHALL stop after the current photo, and exported files SHALL stay
- **AND** the user SHALL be able to export the remaining photos

#### Scenario: Retry failed photos
- **WHEN** some photos of an export failed
- **THEN** the module SHALL show why
- **AND** SHALL offer to export only those again

#### Scenario: Apply a preset
- **WHEN** a user selects an export preset in the Export module
- **THEN** the settings shown in the module SHALL change to the preset's settings

Users SHALL be able to save the shown settings as a named preset, and to
update, rename, and delete their presets. The folder SHALL only be saved
if the user chooses it. A preset SHALL NOT have the name of a built-in
one. Backups SHALL contain the presets.

#### Scenario: Save a preset
- **WHEN** a user saves the current settings as "Client" and applies it later
- **THEN** all settings SHALL be the same as when it was saved
- **AND** the folder SHALL only change if the preset contains one

#### Scenario: Change settings after applying a preset
- **WHEN** a user applies a preset and changes a setting
- **THEN** the module SHALL NOT show the preset as the current settings any more
- **AND** SHALL offer to update a preset of the user with them

#### Scenario: Rename a preset that a project uses
- **WHEN** a user renames an export preset that is set in a project
- **THEN** the project SHALL use the preset with its new name

#### Scenario: Preset of a project was deleted
- **WHEN** photos of a project are queued and its export preset does not exist
- **THEN** the settings SHALL stay, and the user SHALL be told

The application SHALL remember the export folder. If it does not exist
when an export starts, the export SHALL fail with a message, and the
folder SHALL NOT be created.

#### Scenario: Export to a drive that is not connected
- **WHEN** the remembered folder does not exist
- **THEN** no photo SHALL be exported, and the user SHALL be told why

#### Scenario: One place for export
- **WHEN** a user looks for export functionality
- **THEN** the Export module SHALL be the only place that offers it

### Requirement: Import View

The Library module SHALL provide an Import view that opens inside the
main window for importing photos. A close/cancel button and the Esc key
SHALL close the view and return to the Library grid.

The view SHALL let the user choose the source of the photos (a folder,
or a camera / mass storage device, like the current import dialog), the
destination folder the photos are transferred to, and whether photos
are copied or moved. Moving SHALL remove a source file only after its
copy was verified, per the Non-Destructive Guarantee. The view SHALL
also let the user choose to create a new virtual folder in the catalog
that the imported photos are organized into.

The view SHALL show a thumbnail grid of the photos available at the
source, modeled on the Library grid. All listed photos SHALL be
selected by default, and only the selected photos SHALL be imported
when the user clicks Import. The view SHALL provide Select all and
Select none buttons.

The view SHALL offer a filter that shows only photos not yet imported
into the catalog, and a filter by file format (or all formats) when the
source contains photos in multiple formats.

#### Scenario: Open and close
- **WHEN** a user opens the Import view from the Library
- **THEN** the view SHALL open inside the main window
- **WHEN** the user presses Esc or clicks the close/cancel button
- **THEN** the view SHALL close and the Library grid SHALL be shown

#### Scenario: Choose source and destination
- **WHEN** a user chooses a folder or a camera as the source and a destination folder
- **THEN** the view SHALL list the photos found at the source as a thumbnail grid

#### Scenario: Copy or move
- **WHEN** the user chooses to copy the photos
- **THEN** the source files SHALL stay in place
- **WHEN** the user chooses to move the photos
- **THEN** each source file SHALL be removed only after its copy was verified

#### Scenario: Selection gates the import
- **WHEN** the view lists photos
- **THEN** all of them SHALL be selected by default
- **WHEN** the user clicks Select none and then selects some photos and clicks Import
- **THEN** only the selected photos SHALL be imported
- **WHEN** the user clicks Select all
- **THEN** all listed photos SHALL be selected

#### Scenario: See a photo large
- **WHEN** the user double-clicks a photo of the grid, clicks the magnifying glass on it, or chooses **Open large** in
  its menu
- **THEN** the photo SHALL be shown as large as possible instead of the grid, with its name, size, and capture time
- **THEN** the user SHALL be able to zoom in, and to go to the photos before and after it
- **WHEN** the user goes back with Esc or the button for it
- **THEN** the grid SHALL be shown, and the import view SHALL stay open
- **THEN** opening a photo SHALL NOT change whether it is imported
- **WHEN** the user compares the large photo with others and goes back
- **THEN** the large photo SHALL be shown again

#### Scenario: Decide about a large photo
- **WHEN** the user chooses to import or to skip the photo, with a button or a key
- **THEN** the next photo SHALL be shown
- **THEN** the grid SHALL show the same choice

#### Scenario: See a photo of a camera large
- **WHEN** the photo is on a camera that is connected by USB
- **THEN** its small preview SHALL be shown until the photo was copied from the camera
- **THEN** the copy SHALL be deleted when it is not needed any more, and at the latest when the view closes

#### Scenario: Show only new photos
- **WHEN** the user enables the only-new filter
- **THEN** photos already imported into the catalog SHALL be hidden from the grid

#### Scenario: Filter by format
- **WHEN** the source contains photos in multiple formats, such as RAW and JPEG
- **THEN** the user SHALL be able to filter the grid by format or show all formats

#### Scenario: Organize into a virtual folder
- **WHEN** the user chooses to create a virtual folder for the import
- **THEN** the imported photos SHALL be organized into that virtual folder in the catalog

### Requirement: Settings Window

All settings SHALL be in one window with pages that are grouped by topic. Settings that are also shown in a dialog
SHALL be the same in both.

#### Scenario: Change an import setting
- **WHEN** a user changes how files are imported on the Import page
- **THEN** the import view SHALL start with this choice

#### Scenario: Close with the keyboard
- **WHEN** the settings are open and the user presses Escape
- **THEN** the window SHALL close

### Requirement: Resetting the Interface

The settings SHALL have a button that puts the user interface back to how it looked at first: the theme, the text size,
the layout and sizes of the panels, the filmstrip, the histogram, the size of thumbnails, and what the app starts with.

#### Scenario: Ask first
- **WHEN** a user clicks the button
- **THEN** the system SHALL say what changes and what stays, and SHALL only continue if the user confirms it

#### Scenario: Other settings stay
- **WHEN** the interface was reset
- **THEN** photos, edits, saved themes, settings profiles, shortcuts, and all other settings SHALL be the same as before

#### Scenario: No restart
- **WHEN** the interface was reset
- **THEN** it SHALL change right away, and stay so after a restart

### Requirement: Ways to Show Photos in the Library

The Library SHALL have buttons next to each other for the grid, the loupe, and the comparison of two photos. Stars,
labels, and flags SHALL be available in all of them.

#### Scenario: Rate while comparing
- **WHEN** a user compares two photos and clicks a star below them
- **THEN** the photo at the right SHALL get this rating

### Requirement: Names of History Steps

The history SHALL say what each step changed. For a step that changed one layer, it SHALL name the layer and what changed
about it: its adjustments with the same names as for the whole photo, its mask, opacity, blend mode, visibility, name, color
tag, or effect. More than two changes SHALL be counted instead of listed.

#### Scenario: Change the exposure
- **WHEN** a user changes the exposure of a photo
- **THEN** the new step SHALL be called "Exposure"

#### Scenario: Change the colors of a layer
- **WHEN** a user changes the saturation of the layer "Sky", which has a mask
- **THEN** the new step SHALL be called "“Sky”: Color"

#### Scenario: Paint on the mask of a layer
- **WHEN** a user paints on the mask of the layer "Sky"
- **THEN** the new step SHALL be called "“Sky”: Mask"

#### Scenario: Change a layer after undoing
- **WHEN** a user changes the color of a layer, undoes that, and changes its exposure
- **THEN** the new step SHALL only name the exposure

#### Scenario: Change a layer that came back
- **WHEN** a user deletes a layer, undoes that, and changes its color
- **THEN** the new step SHALL name the color of the layer, and SHALL NOT say that the layer was added

#### Scenario: Delete a layer
- **WHEN** a user adds a layer, and deletes it again
- **THEN** the new step SHALL say that the layer was deleted, although the photo was the same before, unless it has no edits
  then

### Requirement: Controls for the Quality of RAW Photos

The Lens tab SHALL have sliders for purple and green fringes, with a button that resets both. The
import page of the settings SHALL have a checkbox for the starting values of new RAW photos.

#### Scenario: Mark on the tab
- **WHEN** sharpening and noise reduction have their starting values
- **THEN** the Detail tab SHALL not be marked as edited

### Requirement: Previews Without a Graphics Card

Previews, histograms, and thumbnails of layers that the CPU calculates SHALL not block the window.
The earlier picture of the same photo SHALL stay visible until the new one is ready.

#### Scenario: Move a slider
- **WHEN** a user moves a slider and rendering takes long
- **THEN** the slider SHALL follow the pointer without waiting
- **THEN** a coarse preview SHALL follow the changes, and a sharp one SHALL replace it afterwards

#### Scenario: Zoom
- **WHEN** a user zooms before a new preview is ready
- **THEN** the earlier picture SHALL be enlarged or reduced at once

#### Scenario: Open another photo
- **WHEN** another photo is opened
- **THEN** the picture of the photo before SHALL not be shown for it

### Requirement: Choosing Themes

The settings SHALL have a page for the appearance with all themes, both built-in ones and those of
the user. Choosing a built-in theme SHALL keep the density and the text size. A theme of the user
SHALL set everything that it contains.

#### Scenario: Built-in theme
- **WHEN** a user with compact spacing and a text size of 125 % chooses "Lumenark Light"
- **THEN** the colors SHALL change, and spacing and text size SHALL stay

#### Scenario: Undo changes of a theme
- **WHEN** a user changed the accent color of "Studio Pro" and resets it
- **THEN** the accent color of "Studio Pro" SHALL be used again

#### Scenario: Settings of an older version
- **WHEN** the settings contain a theme from before themes could be changed
- **THEN** the matching built-in theme SHALL be used, and all other settings SHALL stay

### Requirement: Text Size With the Keyboard

The text size SHALL also change with the usual shortcuts for zooming the window. A size that was
chosen this way SHALL be kept after a restart, and SHALL be between 80 and 200 %.

#### Scenario: Larger text
- **WHEN** a user presses Ctrl and + twice, and restarts the app
- **THEN** the text SHALL still be larger, and the settings SHALL show its size

### Requirement: Theme Files

Files with a theme SHALL contain their format and version. An imported theme SHALL be added to
the others and used. It SHALL NOT replace a theme with the same name.

#### Scenario: Name that is taken
- **WHEN** a user imports "My Theme" and already has a theme with this name
- **THEN** it SHALL be added as "My Theme 2"

#### Scenario: Other kinds of files
- **WHEN** a user imports a file that is not a theme, or is from a newer version
- **THEN** the app SHALL say so, and the current theme SHALL stay

#### Scenario: Backup
- **WHEN** a user restores a backup that contains themes
- **THEN** the themes of the user SHALL be the ones in the backup

### Requirement: Hub Settings

The Collaboration page of the settings SHALL have a switch for the Lumenark Hub. The server address, the port, and all
functions for the connection SHALL only be available while it is on.

#### Scenario: Turn the switch on
- **WHEN** a user turns the switch on for the first time
- **THEN** the fields for the server and the port SHALL appear, with a button to connect
- **AND** nothing SHALL be sent before the user clicks it

#### Scenario: Connected
- **WHEN** the application is connected
- **THEN** the page SHALL show the server, its version, the computers with access, and buttons to add a computer, to
  disconnect this one, and, for the owner of the Hub, to create a new recovery code

#### Scenario: Change the server
- **WHEN** a user changes the address of a connected Hub
- **THEN** the application SHALL explain that the new server needs its own setup, and that shared projects stop syncing

### Requirement: Icon of Shared Projects

Shared projects SHALL have a cloud icon in the sidebar. Its shape SHALL
say whether everything is synced, changes are transferred, there is no connection, or a decision is needed. The state
SHALL NOT depend on color alone, and SHALL be available as a tooltip and for screen readers.

#### Scenario: Normal project
- **WHEN** a project is not shared
- **THEN** it SHALL have no cloud icon

#### Scenario: Everything is synced
- **WHEN** all changes of a shared project were sent and received
- **THEN** the icon SHALL be a cloud with a check, and the tooltip SHALL say when it was synced last

#### Scenario: No connection
- **WHEN** the Hub cannot be reached or is turned off
- **THEN** the icon SHALL be a crossed-out cloud, and the tooltip SHALL say how many changes wait

#### Scenario: Conflict
- **WHEN** a shared project has a conflict
- **THEN** the icon SHALL have an exclamation mark, and clicking it SHALL open the conflicts

### Requirement: Functions for Shared Projects

The menu of a project SHALL have the functions for sharing it. Sharing SHALL only be offered while the Hub is on, and only to
the owner of the Hub.

#### Scenario: Menu of a project
- **WHEN** the owner of the Hub opens the menu of a project that is not shared
- **THEN** it SHALL offer to share it

#### Scenario: Menu of a shared project
- **WHEN** the owner opens the menu of a shared project
- **THEN** it SHALL offer to invite, to show the members, to sync now, and to stop sharing

#### Scenario: Join
- **WHEN** a user opens the window for shared projects while the Hub is on
- **THEN** it SHALL list the projects of this computer, and those that are only in the Hub
- **AND** it SHALL offer to join one with the code of an invitation

### Requirement: Missing Codec Previews

The application SHALL distinguish a missing codec from a damaged photo, an unsupported
edit, and a missing file. When a photo already in the catalog or a photo being considered
for import cannot be decoded because its provider is unavailable, its preview SHALL show
a dedicated missing-codec icon and format label instead of the photo or generic no-preview
placeholder. Hover or details text SHALL provide recovery guidance.

#### Scenario: Missing codec in the Library
- **WHEN** a catalog photo requires an additional-format codec that is not installed
- **THEN** its Library thumbnail, filmstrip cell, and export-queue preview SHALL show the missing-codec icon
- **THEN** any stale photo texture SHALL NOT remain visible
- **THEN** its missing-file and damaged-file indicators SHALL NOT be substituted for the codec state

#### Scenario: Missing codec during import selection
- **WHEN** an import preview cannot be created because a provider is missing
- **THEN** the preview SHALL show the missing-codec icon and recovery guidance
- **THEN** the actual import SHALL still follow the import report and catalog safety rules

#### Scenario: Provider becomes available
- **WHEN** the user rescans providers after installing a codec
- **THEN** affected previews SHALL be requested again and SHALL show the photo if decoding succeeds

#### Scenario: Open photo fails
- **WHEN** opening a photo fails because its codec is missing
- **THEN** the previously open photo SHALL remain open
- **THEN** the application SHALL show the missing-codec error and recovery guidance

### Requirement: Codecs Settings Page

Settings SHALL include a **Codecs** page listing all supported image formats and whether
opening and exporting are built in, available through an installed provider, available only
through compatibility fallback, not offered, or missing. The page SHALL show provider details
and installation guidance where relevant, explain that ProRAW uses `flashraw` independently
of standalone JPEG XL, and provide a **Rescan** action.

#### Scenario: Inspect codec availability
- **WHEN** a user opens Settings and selects Codecs
- **THEN** every supported image format SHALL be listed
- **THEN** opening and exporting availability SHALL be shown separately with provider details

#### Scenario: Rescan codecs
- **WHEN** the user chooses Rescan on the Codecs page
- **THEN** provider status SHALL be detected again
- **THEN** changed availability SHALL be reflected in export choices and affected previews

### Requirement: Photo Comment Editor

The Library details panel SHALL show a comment editor when exactly one non-video photo is selected.
It SHALL list author, UTC creation time, and multiline body, oldest first, and provide controls to
add, edit, and confirm deletion. The editor SHALL identify the current Collaboration name, reload
on selection and library changes, validate blank input, and explain that multiple selection and
videos are not editable in this increment.

#### Scenario: Read and add
- **WHEN** a user selects one commented photo and enters a new multiline comment
- **THEN** the thread SHALL show existing comments and the current Collaboration name
- **THEN** Add SHALL persist the new comment and display it in the thread

#### Scenario: Edit and confirmed delete
- **WHEN** a user chooses Edit or Delete on a comment
- **THEN** editing SHALL provide Save and Cancel controls for the body
- **THEN** deletion SHALL require inline confirmation before changing the thread

#### Scenario: Selection changes
- **WHEN** the selection changes to another photo, several photos, or a video
- **THEN** the editor SHALL load the newly selected photo's thread or explain that editing is unavailable
- **THEN** a draft or error from the previous photo SHALL NOT be applied to the new selection

### Requirement: Collaboration Identity Settings

The Settings window SHALL provide a Collaboration page where the user edits the display name used
for new comments. The initial value SHALL come from the OS account name with a nonempty fallback.
The page SHALL provide validated Save name and Reset to OS name actions. Changing the name SHALL
NOT rewrite existing comments, and the identity SHALL be excluded from settings profiles and
exported profile files. The name SHALL be attribution, not an authenticated identity.

#### Scenario: Default and reset
- **WHEN** no Collaboration name has been saved or the user chooses Reset to OS name
- **THEN** the name SHALL default to the available OS account name or a nonempty fallback
- **THEN** new comments SHALL use that name

#### Scenario: Edit identity
- **WHEN** a user saves a valid different name
- **THEN** the trimmed name SHALL persist across application restarts
- **THEN** existing comment authors SHALL remain unchanged and new comments SHALL use the new name

#### Scenario: Invalid or shared identity
- **WHEN** a user tries to save a blank, overlong, or control-character name
- **THEN** the previous valid name SHALL remain active and the draft SHALL show the validation error
- **THEN** settings profiles and exported profile files SHALL NOT contain the Collaboration identity

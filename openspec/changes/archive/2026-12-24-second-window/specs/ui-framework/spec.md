## MODIFIED Requirements

### Requirement: Multi-Monitor Support

The UI SHALL support displaying the loupe/secondary view on a second monitor while the main workspace
remains on the primary display.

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

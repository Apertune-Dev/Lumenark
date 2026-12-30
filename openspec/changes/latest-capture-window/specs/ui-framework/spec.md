# Delta: UI Framework

## MODIFIED Requirements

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

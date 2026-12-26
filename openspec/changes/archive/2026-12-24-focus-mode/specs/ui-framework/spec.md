## MODIFIED Requirements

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

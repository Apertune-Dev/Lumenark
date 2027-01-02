## ADDED Requirements

### Requirement: AI Enlargement in Develop

Users SHALL be able to enlarge a photo 2, 3, or 4 times in width and height with a neural network, as an edit. It SHALL come after all
other edits and the crop, and SHALL NOT move masks, repairs, or the crop. The edit graph SHALL contain only the factor and the
network. Develop SHALL show the new size, and the new details when the user is zoomed in closely enough to see them. The app SHALL
stay usable meanwhile, and show the photo without them until they are ready.

#### Scenario: Zoom in
- **WHEN** a user turns on **AI enlargement** and zooms in, so that the screen shows more pixels than the photo has
- **THEN** the app SHALL show its progress, and then the visible part with more details than interpolation gives
- **THEN** a zoom of 100% SHALL show the same pixels as an export without another size

#### Scenario: Too far away to see it
- **WHEN** the whole photo fits on the screen with fewer pixels than it has
- **THEN** the network SHALL NOT run, and the app SHALL say that zooming in shows the new details

#### Scenario: Change something meanwhile
- **WHEN** a user changes an edit or moves the view while the network runs
- **THEN** it SHALL stop, and start again when nothing has changed for a moment

#### Scenario: Take it back
- **WHEN** a user undoes the step, or turns it off
- **THEN** the photo SHALL have its size from before, and the history SHALL name the step

#### Scenario: Use it for several photos
- **WHEN** a user copies the edits of an enlarged photo to others
- **THEN** they SHALL be enlarged as well

#### Scenario: Compare with the original
- **WHEN** a user compares the photo with its state before the edits
- **THEN** that SHALL be shown without the new details

#### Scenario: Too large
- **WHEN** the enlarged photo would have more pixels than an export can have
- **THEN** Develop SHALL say so next to the size

# UI Framework Spec Delta

## ADDED Requirements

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

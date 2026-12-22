# Masking Spec Delta

## ADDED Requirements

### Requirement: Mask Editing on the Photo

Gradients SHALL be editable with handles on the photo, and brush masks by
painting on it. This SHALL apply to every component of a mask, one at a time.
Handles and strokes SHALL be able to go beyond the edges of the photo. The rest
of the photo SHALL still be movable and zoomable.

#### Scenario: Fast drag
- **WHEN** a user drags a handle faster than the display is updated
- **THEN** the handle SHALL stay grabbed until the button is released

#### Scenario: Erase
- **WHEN** a user holds Alt when starting a brush stroke
- **THEN** the whole stroke SHALL remove from the mask

#### Scenario: Pick a brightness
- **WHEN** a user picks a point on the photo for a luminance range mask
- **THEN** the range SHALL be centered on the brightness of the photo there

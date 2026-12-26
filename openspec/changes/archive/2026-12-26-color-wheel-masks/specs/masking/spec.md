# Masking Spec Changes

## ADDED Requirements

### Requirement: Color Wheel Mask

The system SHALL provide a mask for a part of a color wheel, with a range of hues and a range of saturation. The colors
in the wheel SHALL look like those that are selected in the unedited photo. Brightness SHALL NOT matter.

#### Scenario: Select strong blues
- **WHEN** a user turns the range to blue, and moves its inner curve outwards
- **THEN** only saturated blue parts of the photo SHALL be selected, in light and in shadow

#### Scenario: Change the width
- **WHEN** a user drags one side of the range in the wheel
- **THEN** more or fewer hues SHALL be selected, and the other side SHALL stay where it is

#### Scenario: Range around red
- **WHEN** a range contains the hues on both sides of 0 degrees
- **THEN** it SHALL be one range without a gap

#### Scenario: Pick from the photo
- **WHEN** a user clicks on a color in the photo while the tool is active
- **THEN** the range SHALL move to its hue and SHALL include its saturation
- **THEN** a grey place SHALL NOT change the range, and the system SHALL say why

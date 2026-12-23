# Develop Spec Changes

## ADDED Requirements

### Requirement: Light above White in Every Step

Curves and all blend modes SHALL keep light above white. Only a curve that is flat at white
SHALL cut it off.

#### Scenario: Recover highlights below a blend mode
- **WHEN** a layer with the blend mode Screen brightens a photo beyond white, and a layer above
  lowers the exposure
- **THEN** the detail SHALL be visible again

### Requirement: Colors on the Screen

Previews and thumbnails SHALL be converted to the color space or ICC profile that the user
chose for the screen. The default SHALL be sRGB.

#### Scenario: Wide-gamut screen
- **WHEN** the user chooses Display P3 as the color space of the screen
- **THEN** colors in sRGB SHALL look the same as on an sRGB screen
- **THEN** more saturated colors SHALL be visible

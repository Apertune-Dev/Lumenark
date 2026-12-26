# Develop Spec Changes

## MODIFIED Requirements

### Requirement: Colors on the Screen

Previews and thumbnails SHALL be converted to the colors of the screen that shows most of their
window. By default, the system SHALL use the ICC profile that is set for this screen in the
operating system, or sRGB if there is none or if it cannot be used. The user SHALL be able to
choose another color space or ICC profile for each screen. While the operating system converts
colors for the screen itself, the app SHALL use the color space that it expects instead, and the
settings SHALL explain it.

#### Scenario: Screen with a profile
- **WHEN** a profile is set for the screen in the operating system, and the user chose nothing
- **THEN** photos SHALL be converted to this profile
- **THEN** the settings SHALL say that the profile of the system is used

#### Scenario: Moving the window
- **WHEN** the user moves the window to a screen with another profile
- **THEN** photos SHALL be shown with this profile within a few seconds of using the window there

#### Scenario: Second window
- **WHEN** the second window is on another screen than the main window
- **THEN** the photo SHALL be converted to the colors of the own screen in each of them

#### Scenario: Own choice
- **WHEN** the user chooses a color space for one screen
- **THEN** it SHALL be used on this screen instead of the profile of the system, also after a restart
- **THEN** other screens SHALL stay as they are

#### Scenario: Wide-gamut screen
- **WHEN** the colors of the screen contain more than sRGB, and the operating system does not
  convert colors
- **THEN** colors in sRGB SHALL look the same as on an sRGB screen
- **THEN** more saturated colors SHALL be visible

#### Scenario: HDR on Windows
- **WHEN** the user turns on HDR in Windows
- **THEN** the app SHALL show photos in sRGB within a few seconds
- **THEN** it SHALL use the profile or the choice of the user again when HDR is off

#### Scenario: Mac
- **WHEN** the app runs on macOS
- **THEN** it SHALL show photos in Display P3, and the settings SHALL say that there is nothing to
  choose

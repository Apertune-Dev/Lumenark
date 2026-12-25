# Develop Spec Changes

## ADDED Requirements

### Requirement: High Dynamic Range on the Screen

The user SHALL be able to turn on HDR, which shows highlights brighter than white if the screen of a
window can do that. It SHALL work on Linux with Wayland, on Windows, and on macOS. HDR SHALL be off
at first and SHALL NOT change edits.

#### Scenario: HDR screen
- **WHEN** HDR is on in the operating system and in the app, and a RAW photo has highlights that are
  brighter than white
- **THEN** they SHALL be brighter than the white of the user interface, up to what the screen can show
- **THEN** parts that are not bright, and the user interface, SHALL look the same as without HDR
- **THEN** colors outside of sRGB SHALL be visible

#### Scenario: Ordinary screen
- **WHEN** the screen has no HDR, or it is off in the operating system
- **THEN** the button SHALL be disabled and SHALL explain why
- **THEN** photos SHALL look as if HDR were off in the app

#### Scenario: Turning HDR off in the system
- **WHEN** HDR is turned off in the operating system while the app shows it
- **THEN** the app SHALL show ordinary previews within a few seconds of using the window

#### Scenario: Unknown brightness
- **WHEN** the desktop does not know how bright the screen gets
- **THEN** the user SHALL be able to choose it in the settings

#### Scenario: Soft proof
- **WHEN** a soft proof is shown
- **THEN** nothing SHALL be brighter than white, because paper is not either

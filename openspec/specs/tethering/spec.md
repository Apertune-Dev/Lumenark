# Tethering Spec

Tethered capture — controlling a camera from the application for studio and
location shooting. Inspired by Capture One's best-in-class tethered workflow.

## Requirements

### Requirement: Camera Detection

The system SHALL detect cameras connected via USB using libgphoto2 and display
them in a tethering panel with model name and connection status.

#### Scenario: Camera connected
- **WHEN** a supported camera is connected via USB and powered on
- **THEN** it SHALL appear in the tethering panel within 3 seconds
- **THEN** its model name and firmware SHALL be displayed

### Requirement: Tethered Capture

The system SHALL trigger image capture on the connected camera and
automatically download the resulting file to a specified destination folder
and import it into the catalog.

#### Scenario: Capture and auto-import
- **WHEN** a user presses the capture button (or a configured shortcut)
- **THEN** the camera SHALL take a photo
- **THEN** the file SHALL download to the session folder
- **THEN** the file SHALL be imported into the catalog automatically
- **THEN** the new image SHALL be displayed in loupe view within 2 seconds
  of capture (tetether speed dependent on camera)

### Requirement: Live View

The system SHALL display a live view stream from cameras that support it,
with the ability to trigger capture from the live view window.

#### Scenario: Live view composition
- **WHEN** a user enables live view
- **THEN** a real-time preview SHALL be displayed
- **THEN** capture SHALL be triggerable without leaving live view

### Requirement: Camera Settings Control

The system SHALL allow reading and modifying core camera settings from the
application: shutter speed, aperture, ISO, white balance, focus mode, and
exposure compensation — for camera models that expose these via libgphoto2.

#### Scenario: Change aperture from app
- **WHEN** a user changes the aperture from f/8 to f/11 in the tethering panel
- **THEN** the camera setting SHALL update
- **THEN** the next capture SHALL use f/11

### Requirement: Session Folder

The system SHALL support a "session" concept: a designated folder where all
tethered captures are stored, optionally with subfolder organization by
timestamp or shot number.

#### Scenario: New session
- **WHEN** a user starts a new tethering session named "Product Shoot 2025-01"
- **THEN** a session folder SHALL be created
- **THEN** all captures SHALL be saved there and imported into the catalog

### Requirement: Next-Capture Adjustments

The system SHALL support applying develop settings or presets automatically
to the next captured image (and optionally to subsequent captures until
changed).

#### Scenario: Auto-apply preset on capture
- **WHEN** a user sets "apply preset: Studio Base" for next capture
- **THEN** the next captured image SHALL have that preset applied on import

### Requirement: Multi-Camera Support

The system SHALL support multiple simultaneously connected cameras, each with
independent settings and capture triggers.

#### Scenario: Dual camera setup
- **WHEN** two cameras are connected
- **THEN** both SHALL appear in the tethering panel
- **THEN** each SHALL have independent capture buttons and settings

### Requirement: Wireless Tethering (Post-v1.0)

The system SHOULD support wireless tethering for camera models that offer
Wi-Fi transfer, as a post-v1.0 enhancement.

#### Scenario: Wi-Fi connected camera
- **WHEN** a camera is paired over Wi-Fi
- **THEN** it SHOULD appear alongside USB-connected cameras

# Tethering Spec

## Purpose

Tethered capture — controlling a camera from the application for studio and
location shooting. Inspired by Capture One's best-in-class tethered workflow.

## Requirements

### Requirement: Camera Detection

On Linux and macOS, the system SHALL detect cameras connected via USB using libgphoto2 while a session
is open, and offer to connect them. If libgphoto2 is not installed, the system SHALL explain how to
install it, and everything else SHALL keep working.

#### Scenario: Camera connected
- **WHEN** a session is open, and a supported camera is connected via USB and powered on
- **THEN** it SHALL appear in the tethering panel within 3 seconds
- **THEN** its model name and firmware SHALL be displayed once the user has connected it

#### Scenario: Library missing
- **WHEN** the user opens the dialog for a session and libgphoto2 is not installed
- **THEN** the dialog SHALL say so and name the package to install
- **THEN** checking again SHALL NOT need a restart of the app

#### Scenario: Camera unplugged
- **WHEN** a connected camera is unplugged
- **THEN** it SHALL disappear from the panel with a message
- **THEN** the session and its other cameras SHALL continue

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
hour or shot number.

#### Scenario: New session
- **WHEN** a user starts a new tethering session named "Product Shoot 2025-01"
- **THEN** a session folder SHALL be created
- **THEN** all captures SHALL be saved there and imported into the catalog

#### Scenario: Continuing a session
- **WHEN** a user starts a session with the name of an existing one
- **THEN** new captures SHALL be saved next to the old ones
- **THEN** no file SHALL be replaced

#### Scenario: Ending while a photo is taken
- **WHEN** the user ends the session or closes the app right after a capture
- **THEN** the photo SHALL still be saved and imported

### Requirement: Next-Capture Adjustments

The system SHALL support applying a develop preset, the adjustments of the previous photo, and keywords
to new captures. They SHALL be changeable during a session, and apply until they are changed again.

#### Scenario: Auto-apply preset on capture
- **WHEN** a user chooses the preset "Studio Base" for the next photos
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

### Requirement: Alternative to Tethering

The system SHALL offer to import new photos of a watched folder next to tethering. On Windows, where
tethering is not available, it SHALL be the only choice.

#### Scenario: Windows
- **WHEN** the app runs on Windows
- **THEN** it SHALL offer to watch a folder, and SHALL NOT show controls for tethering

### Requirement: Session in a Project Folder

If a tethered session adds its photos to a project that has a folder on disk, the system SHALL suggest its folder for
originals as the place for the session folder. The user SHALL be able to choose another place.

#### Scenario: Session of a project
- **WHEN** a user starts a session named "Portraits" for a project with a folder on disk
- **THEN** the captures SHALL be saved in the folder "Portraits" inside of the folder for originals of the project

#### Scenario: Next session without a project
- **WHEN** a user then starts a session for no project
- **THEN** the system SHALL suggest the place that was used for the last session outside of projects with a folder

### Requirement: Latest Capture in the Second Window

During a tethered session, and while a folder is watched, the system SHALL be
able to show each new photo in the second window by itself, without a
selection in the main window, when the second window follows the latest
capture. The photo SHALL be shown as it was imported, with the edits it
received on import. This SHALL NOT change what the main window shows, and the
window SHALL never modify, move, or delete an original file.

#### Scenario: Follow the latest capture
- **WHEN** the second window follows the latest capture, and a tethered session
  or a watched folder imports a new photo
- **THEN** the second window SHALL show this photo once its import has
  finished, without anything being selected in the main window
- **THEN** the main window SHALL react to the photo like without the second window

#### Scenario: Preset of the session
- **WHEN** the session applies the develop preset "Studio Base" to new captures,
  and a new photo arrives
- **THEN** the second window SHALL show the photo with these edits, like the
  main window shows it

#### Scenario: No preset
- **WHEN** the session applies no edits to new captures
- **THEN** the second window SHALL show the photo without edits

#### Scenario: Main window is busy
- **WHEN** a new photo arrives while the user is in a dialog, editing a text,
  or comparing photos in the main window
- **THEN** the second window SHALL still show the new photo
- **THEN** the main window SHALL keep showing what it showed

#### Scenario: Editing another photo
- **WHEN** a new photo arrives while the user edits another photo in the main window
- **THEN** the second window SHALL show the new photo, and the main window the edited one
- **THEN** the second window SHALL NOT offer tools that would change the photo of the main window

#### Scenario: Editing the latest capture
- **WHEN** the user opens the photo of the second window in the main window and edits it
- **THEN** the edits SHALL appear in the second window, also after the main window shows another photo

#### Scenario: No new photo yet
- **WHEN** the second window follows the latest capture, and no photo arrived since the app was started
- **THEN** the second window SHALL say that it waits for a new photo

#### Scenario: RAW and JPEG of one shot
- **WHEN** the RAW and the JPEG file of a shot arrive one after the other, in
  any order
- **THEN** the second window SHALL show one photo of the shot, like the main
  window does

#### Scenario: Session ends
- **WHEN** the tethered session ends or the folder is no longer watched
- **THEN** the second window SHALL keep showing the last photo

#### Scenario: Photo that cannot be shown
- **WHEN** the new photo cannot be rendered, for example because its file is
  missing
- **THEN** the second window SHALL say so with the name of its file
- **THEN** it SHALL show the next new photo

#### Scenario: Photo that is removed
- **WHEN** the photo in the second window is removed from the library
- **THEN** the second window SHALL stop showing it, and wait for the next new photo

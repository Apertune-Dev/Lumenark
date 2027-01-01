# Delta: Tethering

## ADDED Requirements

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

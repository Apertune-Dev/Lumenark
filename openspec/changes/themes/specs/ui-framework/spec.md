# UI Framework

## ADDED Requirements

### Requirement: Choosing Themes

The settings SHALL have a page for the appearance with all themes, both built-in ones and those of
the user. Choosing a built-in theme SHALL keep the density and the text size. A theme of the user
SHALL set everything that it contains.

#### Scenario: Built-in theme
- **WHEN** a user with compact spacing and a text size of 125 % chooses "Lumenark Light"
- **THEN** the colors SHALL change, and spacing and text size SHALL stay

#### Scenario: Undo changes of a theme
- **WHEN** a user changed the accent color of "Studio Pro" and resets it
- **THEN** the accent color of "Studio Pro" SHALL be used again

#### Scenario: Settings of an older version
- **WHEN** the settings contain a theme from before themes could be changed
- **THEN** the matching built-in theme SHALL be used, and all other settings SHALL stay

### Requirement: Text Size With the Keyboard

The text size SHALL also change with the usual shortcuts for zooming the window. A size that was
chosen this way SHALL be kept after a restart, and SHALL be between 80 and 200 %.

#### Scenario: Larger text
- **WHEN** a user presses Ctrl and + twice, and restarts the app
- **THEN** the text SHALL still be larger, and the settings SHALL show its size

### Requirement: Theme Files

Files with a theme SHALL contain their format and version. An imported theme SHALL be added to
the others and used. It SHALL NOT replace a theme with the same name.

#### Scenario: Name that is taken
- **WHEN** a user imports "My Theme" and already has a theme with this name
- **THEN** it SHALL be added as "My Theme 2"

#### Scenario: Other kinds of files
- **WHEN** a user imports a file that is not a theme, or is from a newer version
- **THEN** the app SHALL say so, and the current theme SHALL stay

#### Scenario: Backup
- **WHEN** a user restores a backup that contains themes
- **THEN** the themes of the user SHALL be the ones in the backup

# Delta: UI Framework

## ADDED Requirements

### Requirement: Info Panel Location

The photo info in the History tab of the Develop module SHALL display the location of a photo
when its metadata contains GPS coordinates: the coordinates themselves,
the name of the place the photo was taken, and a map centered on the
location. A photo whose metadata does not contain GPS coordinates SHALL
NOT show a location row or a map.

The place name SHALL be resolved offline, from data bundled with the
application. Resolving a place name SHALL NOT send the coordinates of a
photo to an external service.

The map SHALL display OpenStreetMap tiles with visible attribution, and
SHALL cache fetched tiles locally so that previously viewed areas remain
available without a network connection.

The settings SHALL have a switch for the map, which is on at first. While it
is off, the application SHALL NOT contact the tile servers, and the panel
SHALL still show the coordinates and the place name. Settings profiles SHALL
NOT contain or change this switch.

The attribution of the place-name data SHALL be given in the About dialog
of the application, not in this panel.

#### Scenario: Photo with GPS coordinates
- **WHEN** a user scrolls to the photo info of a photo whose metadata contains GPS coordinates
- **THEN** the panel SHALL show the coordinates, the name of the place, and a map centered on the location

#### Scenario: Photo without GPS coordinates
- **WHEN** the metadata of a photo does not contain GPS coordinates
- **THEN** the panel SHALL omit the location row and the map

#### Scenario: Offline place name
- **WHEN** the panel resolves the place name of a photo
- **THEN** the resolution SHALL happen locally, without a network request that carries the coordinates

#### Scenario: Map tiles and attribution
- **WHEN** the panel shows the map
- **THEN** the map SHALL show OpenStreetMap attribution
- **AND** tiles the application has fetched before SHALL be shown without a network connection

#### Scenario: Map turned off
- **WHEN** a user turns off the map in the settings and scrolls to the photo info of a photo with GPS coordinates
- **THEN** the panel SHALL show the coordinates and the place name without a map
- **AND** the application SHALL NOT request tiles, also after a restart or after switching the settings profile

#### Scenario: Map out of sight
- **WHEN** a user opens the History tab, and only a small part of the map, or nothing of it, is visible
- **THEN** the application SHALL NOT request tiles before the user scrolls to the map

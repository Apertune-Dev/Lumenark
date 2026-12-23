# Delta: UI Framework

## ADDED Requirements

### Requirement: Info Panel Location

The Info tab of the Develop module SHALL display the location of a photo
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

The panel SHALL show credit lines naming the sources of the map tiles and
of the place-name data, with their licenses, next to what they describe.

#### Scenario: Photo with GPS coordinates
- **WHEN** a user opens the Info tab of a photo whose metadata contains GPS coordinates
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

#### Scenario: Data source credits
- **WHEN** the panel shows a place name or a map
- **THEN** the panel SHALL show a credit line naming the data source and its license

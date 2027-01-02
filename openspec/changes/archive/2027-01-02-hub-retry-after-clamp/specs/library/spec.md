## MODIFIED Requirements

### Requirement: Sync of Changes

Changes to photos in shared projects SHALL be sent when an edit is finished, and those of others SHALL be shown without
an action of the user. Without a connection, changes SHALL be kept and sent later. The sync SHALL NOT block the user interface.

#### Scenario: Edit on another computer
- **WHEN** both computers are connected, the original is on both, and a photo is edited on one of them
- **THEN** the edit SHALL be shown on the other within 5 seconds, also if the photo is open there

#### Scenario: Slider is dragged
- **WHEN** a user drags a slider
- **THEN** the values in between SHALL NOT be sent one by one

#### Scenario: Large painted mask
- **WHEN** the edits of a photo are larger than the Hub accepts
- **THEN** the project SHALL need attention, and the other changes SHALL still be sent
- **AND** no value SHALL be shortened

#### Scenario: Offline
- **WHEN** a user edits photos without a connection, restarts the application, and is connected again
- **THEN** all changes SHALL be synced

#### Scenario: Go back to the own edit
- **WHEN** an edit of another member was applied
- **THEN** it SHALL be a step in the history with their name, and the user SHALL be able to go back

#### Scenario: Edit of a newer version
- **WHEN** a photo was edited with a newer Lumenark that this one cannot read
- **THEN** the application SHALL say that it must be updated
- **AND** it SHALL NOT replace that edit

#### Scenario: Hub asks to wait too long
- **WHEN** the Hub answers 429 with a `Retry-After` header, also with a very large number of seconds
- **THEN** the application SHALL wait before it asks again, but never longer than 15 minutes
- **AND** syncing and file transfer SHALL continue after that wait, and SHALL NOT stop until the application is restarted

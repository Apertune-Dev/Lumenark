# Delta: Develop

## MODIFIED Requirements

### Requirement: History Stack and Snapshots

The system SHALL maintain a per-image history stack of edit states, stored in
the catalog, and allow the user to create named snapshots and revert to any
previous state. Every finished edit step SHALL be appended to the history when
the edits are saved. The history SHALL survive closing and reopening the photo,
and undo and redo SHALL work across sessions. Named snapshots SHALL NOT be
pruned; plain steps beyond the retention cap SHALL be discarded, oldest first.
Reverting to an entry SHALL append the reverted state as a new entry and SHALL
NOT remove later entries. Each virtual copy SHALL have its own history.

#### Scenario: Revert to snapshot
- **WHEN** a user creates a snapshot "Before retouching" and later reverts to it
- **THEN** the edit graph SHALL return to the exact snapshot state

#### Scenario: Undo after reopening
- **WHEN** a user edits a photo, closes it, and reopens it later
- **THEN** the history SHALL still contain the steps and undo SHALL revert the last edit

#### Scenario: Redo after reopening
- **WHEN** a user undoes an edit, closes the photo, and reopens it later
- **THEN** redo SHALL reapply the undone edit

#### Scenario: Snapshot survives pruning
- **WHEN** more plain steps accumulate than the retention cap allows
- **THEN** the oldest plain steps SHALL be discarded and named snapshots SHALL be kept

#### Scenario: Revert keeps later steps
- **WHEN** a user reverts to an earlier state
- **THEN** the entries after the reverted one SHALL still be in the history

#### Scenario: Virtual copies have separate histories
- **WHEN** a user switches between virtual copies of a photo
- **THEN** each copy SHALL show its own history stack

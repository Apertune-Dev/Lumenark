## ADDED Requirements

### Requirement: Capture Time Zone Details

The system SHALL preserve and display the numeric UTC offset, optional named zone, provenance, and
original file value associated with the effective local capture time. Unknown zones SHALL remain
unknown, and original image files SHALL NOT be modified.

#### Scenario: Offset and zone visible
- **WHEN** a photo with a known numeric offset and named zone is selected
- **THEN** the Library and Develop information views SHALL show its local capture time, offset, and zone name
- **THEN** the named zone SHALL NOT be used to apply unrequested DST conversion

#### Scenario: Unknown zone
- **WHEN** a source contains a local capture time without an offset or zone
- **THEN** the photo SHALL remain sorted by that local value
- **THEN** the application SHALL NOT label it as UTC or assign the computer's zone

#### Scenario: Estimated file time
- **WHEN** no stored capture time exists and the file modification time is used
- **THEN** the value SHALL be marked as estimated file-modification provenance
- **THEN** it SHALL NOT be promoted to a camera-known capture time

#### Scenario: Reset after restart
- **WHEN** a user resets an edited capture time after restarting the application
- **THEN** the original local value, offset, zone, provenance, and known/estimated flag SHALL be restored
- **THEN** virtual copies of the same file SHALL be restored together

#### Scenario: Legacy catalog
- **WHEN** a catalog created before capture-time details existed is opened
- **THEN** existing effective local times SHALL remain readable and sortable
- **THEN** missing details MAY be enriched from a matching-hash file without overwriting a user-edited effective value
- **THEN** a differing legacy user-edited value SHALL NOT inherit the file's old offset automatically
- **THEN** an unknown original value SHALL remain unknown rather than being fabricated from the edited timestamp

#### Scenario: Damaged details
- **WHEN** stored capture-time details are damaged or use an unsupported version
- **THEN** the application SHALL report an error
- **THEN** it SHALL NOT silently discard the details and fabricate replacement zone information

### Requirement: Edit Capture Time Offset

The system SHALL let users edit the numeric offset independently of the local clock reading and
SHALL preserve complete before/after values through batch editing and undo/redo.

#### Scenario: Change offset
- **WHEN** a user changes the numeric offset of selected photos
- **THEN** their local clock readings SHALL NOT change
- **THEN** the represented instants SHALL change by the offset difference
- **THEN** the effective named zone SHALL be cleared unless it can be validated

#### Scenario: Clear offset
- **WHEN** a user clears a known numeric offset
- **THEN** the local capture time SHALL remain unchanged
- **THEN** the offset and effective zone SHALL become explicitly unknown

#### Scenario: Move or align local times
- **WHEN** a user moves or aligns local capture times
- **THEN** the existing batch behavior SHALL be preserved
- **THEN** the pre-edit file value SHALL remain available as the original for reset

#### Scenario: Estimated value
- **WHEN** a user edits the offset of an estimated value or resets to it
- **THEN** the value SHALL remain estimated rather than becoming camera-known
- **THEN** sidecars SHALL replace stale standard dates and preserve the value, details, and estimated flag

#### Scenario: Undo and redo
- **WHEN** a user undoes or redoes a local-time, offset, or reset batch
- **THEN** every affected photo and virtual copy SHALL restore its complete before/after value
- **THEN** the restored values and original details SHALL remain available after a restart

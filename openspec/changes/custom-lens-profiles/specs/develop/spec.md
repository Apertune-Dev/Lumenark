# Delta: Develop

## ADDED Requirements

### Requirement: Custom Lens Profile Import

The system SHALL import one or more user-selected Lensfun XML or gzip-compressed XML files containing usable lens profiles. The complete file SHALL be validated before any profile from it is published or persisted.

#### Scenario: Import a custom profile
- **WHEN** a user chooses **Import…** in the Lens tab and selects a valid XML file
- **THEN** every usable lens in the file SHALL become available for manual selection
- **THEN** the import SHALL NOT automatically enable correction on the open photo

#### Scenario: Import compressed profiles
- **WHEN** a user selects a valid `.xml.gz` file, including one split across gzip members
- **THEN** all members SHALL be decoded and the combined XML SHALL be validated like plain XML

#### Scenario: Reject an invalid file
- **WHEN** the XML, required fields, calibration values, or supported models are invalid
- **THEN** no part of that file SHALL be added
- **THEN** the error SHALL identify the file and the existing library SHALL remain unchanged

#### Scenario: Incomplete gzip data
- **WHEN** a gzip member is malformed or non-gzip trailing data follows the members
- **THEN** the complete file SHALL be rejected rather than importing a valid-looking prefix

### Requirement: Custom Lens Profile Validation Limits

The system SHALL reject input above 16 MiB, decoded XML above 64 MiB, or an XML DOM above 250,000 nodes. A library SHALL contain at most 1,024 files and 256 MiB of decoded XML. Only implemented calibration models and finite correction values SHALL be used.

#### Scenario: Excessive input
- **WHEN** an input, decoded document, DOM node count, or library total exceeds its limit
- **THEN** the excess SHALL be rejected without changing the profile library or unbounded buffering

#### Scenario: Unsupported calibration
- **WHEN** a file contains an unsupported calibration model or a non-finite or overflowing numeric value
- **THEN** the complete file SHALL be rejected rather than silently applying a partial profile

#### Scenario: Overflow during correction
- **WHEN** photo metadata, sensor scaling, or actual slider settings make any calculation or intermediate value in the continuous sampling domain non-finite or outside the supported numeric range, including at an interior pixel or outside-photo filter margin, or make the gain negative or non-finite
- **THEN** the profile SHALL NOT be applied or rendered, non-finite f16 output SHALL NOT be returned, and the user SHALL be told
- **THEN** the GPU SHALL report an invalid actual f32 sample through its error readback rather than clamping it into a seemingly valid result
- **THEN** lens-driven mask updates and HDR gain-map rendering SHALL propagate the error without partially changing masks or returning an image

#### Scenario: Finite positive highlight clipping
- **WHEN** a valid correction produces finite positive color values above the f16 output range
- **THEN** the output SHALL be clipped to the finite f16 range rather than rejected solely for exceeding an arbitrary gain ceiling

#### Scenario: Invalid saved correction
- **WHEN** an older or damaged saved edit graph contains a correction outside the supported numeric range
- **THEN** opening, rendering, using a related tool, or creating a background preview SHALL return a visible error rather than silently disabling the correction, substituting identity coordinates, or showing only a generic placeholder

### Requirement: Imported Lens Selection and Matching

Imported lenses SHALL appear in the searchable lens list with an imported indicator. They SHALL participate in conservative EXIF lens, camera, mount, crop-factor, focal-length, and aperture matching. Uncertain or equal matches SHALL NOT be selected automatically.

#### Scenario: Choose an imported lens
- **WHEN** a user selects an imported lens from the list
- **THEN** the existing correction pipeline SHALL calculate and save its `LensProfile` values with the photo's edits

#### Scenario: Detect an imported lens
- **WHEN** photo metadata uniquely matches an imported lens
- **THEN** the lens SHALL be offered through the existing detection state
- **THEN** correction SHALL remain disabled until the user enables it

#### Scenario: Ambiguous metadata
- **WHEN** profiles or camera records with different mounts or crop factors match equally well
- **THEN** no lens SHALL be selected automatically

#### Scenario: Missing adapter information
- **WHEN** a known camera has no adapter record for its mount
- **THEN** lenses on unrelated mounts SHALL NOT match through that camera

#### Scenario: Imported fixed mount
- **WHEN** an imported camera or lens uses a lowercase fixed-lens mount
- **THEN** the bundled fixed-lens shortcut SHALL NOT bypass lens-name and ambiguity checks

#### Scenario: Import during a pending read
- **WHEN** profiles are imported after a photo is read but before its session opens
- **THEN** detection SHALL use the registry at session opening, not a cached read-ahead result

### Requirement: Custom Lens Profile Name Conflicts

Import SHALL NOT silently replace an existing profile. A display-name conflict SHALL receive the first free `Name 2`, `Name 3`, and so on. Same-name entries MAY share a resolved name only when they are exact duplicates or differ by sensor crop factor.

#### Scenario: Name already exists
- **WHEN** an imported lens name conflicts with a bundled or previously imported name
- **THEN** the existing profile SHALL remain unchanged
- **THEN** the imported group SHALL receive a free numbered name and the rename SHALL be reported

#### Scenario: Conflicting same-sensor measurements
- **WHEN** one file contains different measurements for the same lens name and crop factor
- **THEN** the complete file SHALL be rejected as ambiguous

### Requirement: Custom Lens Profile Persistence

Validated profiles SHALL be stored as normalized XML with contiguous sequence-prefixed content hashes. Files SHALL be written through a temporary file without overwriting an existing destination. Loading SHALL be all-or-nothing so damage cannot renumber remaining profiles.

#### Scenario: Restart after import
- **WHEN** the application restarts after a successful import
- **THEN** the imported lenses and their resolved names SHALL still be available
- **THEN** the bundled Lensfun database SHALL remain separate and unchanged

#### Scenario: Import the same content again
- **WHEN** a user imports XML identical to an already stored profile file
- **THEN** no duplicate lenses SHALL be added
- **THEN** every missing stored sequence containing that content SHALL be recreated and the result SHALL report the existing content

#### Scenario: Stored file is damaged or missing
- **WHEN** a stored file fails validation, its hash differs from its filename, or a sequence gap exists
- **THEN** the reload SHALL leave the previous imported collection unchanged and log the problem
- **THEN** bundled profiles and saved edits SHALL remain usable

#### Scenario: Fresh load is only partially readable
- **WHEN** a fresh load reads a valid earlier file before finding a later damaged file and the user reimports the earlier content
- **THEN** the import SHALL fail because the library is unreadable and SHALL NOT report the content as already imported

### Requirement: Custom Lens Profile Backup and Edit Independence

Catalog backups SHALL include a complete valid imported library as exact validated byte snapshots and restore it within the same file and decoded-size limits without overwriting existing files. Saved edit graphs SHALL retain their evaluated lens values independently of later profile-file availability.

#### Scenario: Restore a backup
- **WHEN** a backup containing imported lens profiles is restored
- **THEN** valid missing profile files SHALL be restored and published if the resulting library is valid
- **THEN** unsafe filenames, hash mismatches, invalid XML, excessive totals, and write failures SHALL be reported
- **THEN** an unreadable partial restore SHALL be cleaned up without replacing the previous library

#### Scenario: Identical content under different sequences
- **WHEN** a valid library or backup contains identical XML under different contiguous sequence names
- **THEN** backup and restore SHALL preserve every sequence name and the resolved conflict-name order

#### Scenario: Profile file is later unavailable
- **WHEN** a photo with a saved imported lens correction is reopened without its source XML file
- **THEN** its saved correction SHALL remain unchanged
- **THEN** no original image file SHALL be modified

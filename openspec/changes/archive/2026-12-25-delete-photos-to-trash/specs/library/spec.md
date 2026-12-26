# Delta: Library

## ADDED Requirements

### Requirement: Move Photo Files to OS Trash

The system SHALL provide a separate right-click action for selected photos that
moves files to the OS trash/recycle bin. It SHALL show a warning triangle. The
Delete shortcut and **Remove from the library…** SHALL remain catalog-only. The
system SHALL NEVER fall back to permanent erasure.

#### Scenario: Trash is unavailable
- **WHEN** the operating system rejects a move to trash
- **THEN** the system SHALL NOT permanently delete the file
- **THEN** the affected catalog entries SHALL remain and the error SHALL be reported

### Requirement: Trash Action Confirmation

Confirmation SHALL precede every filesystem operation and SHALL explain the
included originals, existing XMP sidecars in both naming conventions, RAW+JPEG
companions and their sidecars, subsequent catalog removal, lack of application
undo, cleared library history, and possible partial failure. Cancelling or
dismissing SHALL change no files or catalog entries.

#### Scenario: Cancel confirmation
- **WHEN** a user invokes the warning-triangle trash action and cancels or closes the confirmation
- **THEN** no file SHALL be moved and no catalog entry SHALL change

### Requirement: Trash Deletion Unit Safety

All virtual copies sharing an original SHALL form one deletion unit. Any outside
reference to its original or companion SHALL block that unit before moves and
explain that all references must be selected. Missing or inaccessible originals
or cataloged companions SHALL block their unit; optional sidecars MAY be absent.
Ambiguous cataloged sidecars, including sidecars discovered for an unselected
original or companion in any folder, SHALL NOT be moved.

#### Scenario: Shared virtual copy blocks deletion
- **WHEN** a user selects only one virtual copy of an original
- **THEN** no file of that original SHALL be moved
- **THEN** the catalog entries SHALL remain and the explanation SHALL identify the shared reference

#### Scenario: All virtual copies are selected
- **WHEN** a user selects every catalog entry sharing an original and confirms
- **THEN** the original and its companions SHALL be moved once
- **THEN** all selected catalog entries SHALL be removed after success

#### Scenario: Missing primary file
- **WHEN** an original or cataloged companion is missing or inaccessible
- **THEN** no file in that deletion unit SHALL be moved
- **THEN** its catalog entries SHALL remain and the failure SHALL be reported

### Requirement: Trash Alias Safety

Symlink, hard-link, and case-alias references SHALL receive the same protection
as stored paths. Every discoverable sidecar case variant SHALL be included.
Distinct directory entries SHALL NOT be silently deduplicated, and ambiguous
physical collisions SHALL block the affected unit.

#### Scenario: Alias owns the same file
- **WHEN** an unselected catalog entry references the original, companion, or sidecar through a symlink, hard link, or case alias
- **THEN** the affected unit SHALL be blocked before any move
- **THEN** the alias and its catalog entry SHALL remain valid

#### Scenario: Mixed-case sidecars
- **WHEN** a case-sensitive folder contains several sidecar names that differ only by case
- **THEN** every existing variant SHALL be included in the deletion plan
- **THEN** distinct directory entries SHALL NOT be silently deduplicated

### Requirement: Trash Discovery Safety

Sidecar names SHALL be compared as OS strings without lossy Unicode conversion.
Enumeration, metadata, or physical-identity inspection errors SHALL block the
affected unit rather than produce a partial plan or treat files as distinct.

#### Scenario: Sidecar discovery is incomplete
- **WHEN** a sidecar directory or entry cannot be enumerated or inspected
- **THEN** no file in the affected unit SHALL be moved
- **THEN** the catalog entries SHALL remain and the inspection error SHALL be reported

#### Scenario: Linked sidecar names collide
- **WHEN** two planned sidecar paths are links to the same file
- **THEN** the affected unit SHALL be blocked rather than moving only one path

#### Scenario: Distinct non-UTF-8 names
- **WHEN** two OS names have the same lossy Unicode representation but different native bytes
- **THEN** the unrelated name SHALL NOT be included in the deletion plan

#### Scenario: Physical identity cannot be inspected
- **WHEN** comparing two paths for a shared-file check returns an I/O error
- **THEN** every affected unit SHALL be blocked and the inspection error SHALL be reported

### Requirement: Trash Failure and Catalog Consistency

Each unit SHALL be independent. Sidecars and companions SHALL move before the
original. Failures SHALL preserve that unit's catalog IDs, report the reason and
already-moved files, and not stop other units. Catalog IDs SHALL be removed in
one transaction without undo only after every existing file moves successfully.
A later catalog failure SHALL be reported together with the moves.

#### Scenario: Trash a RAW and JPEG pair with sidecars
- **WHEN** a user confirms the trash action for a RAW+JPEG pair with existing XMP sidecars
- **THEN** the original, companion, and their existing sidecars SHALL be moved to the OS trash
- **THEN** the catalog entries SHALL be removed only after every move succeeds

#### Scenario: Partial multi-photo failure
- **WHEN** one photo fails after some of its files moved and another photo can be processed
- **THEN** the failed photo's catalog entries SHALL remain and the report SHALL list its moved files and reason
- **THEN** the other photo SHALL still be processed and reported independently

#### Scenario: Catalog removal fails after moves
- **WHEN** files reached the trash but their catalog transaction fails
- **THEN** the report SHALL state that files were moved and catalog removal failed
- **THEN** the system SHALL NOT claim that the photo was successfully deleted

### Requirement: Trash Concurrent Change Safety

The app SHALL refuse the action while imports, watched-folder workers, exports,
sidecar writers, or photo/thumbnail loads are active, and SHALL tell the user to
retry when they finish. The service SHALL replan each unit and revalidate the
complete catalog file-reference snapshot before every file move and inside the
catalog removal transaction. A concurrent change SHALL keep the affected
entries, stop further moves when detected, and report any files already moved.

#### Scenario: Background work is active
- **WHEN** a user confirms while a watched import, export, sidecar writer, or photo load is active
- **THEN** no file SHALL be moved and no catalog entry SHALL change
- **THEN** the app SHALL explain how to retry

#### Scenario: Outside reference appears during deletion
- **WHEN** another catalog entry gains the original, companion, or a planned sidecar after planning or while files are moving
- **THEN** the affected catalog entries SHALL NOT be removed as if the plan had succeeded
- **THEN** the report SHALL identify the concurrent change and any moved files

### Requirement: Trash Refresh Reporting

A post-move library refresh failure SHALL be included in the detailed report,
and removed-photo cleanup SHALL still run. Removed IDs SHALL NOT remain visible
or selected through any stale-model refresh while a failed reload is retried.
A successful reload SHALL clear that pending-removal filter.

#### Scenario: Refresh fails after moves
- **WHEN** files moved but the library reload fails
- **THEN** the detailed report SHALL be retained and shown
- **THEN** removed-photo cleanup SHALL still run and removed IDs SHALL leave the grid and selection
- **THEN** later stale refreshes SHALL keep those IDs hidden and the library SHALL remain marked outdated for a later reload attempt

### Requirement: Trash Recovery and Undo Exclusion

After success, the system SHALL close removed photos, clean selection and
thumbnails, invalidate pending open/read-ahead/compare results, clear library
undo/redo history, and report successful and failed counts. Recovery SHALL use
the OS followed by reimport. This operation SHALL NOT be exposed through MCP.

#### Scenario: No application undo
- **WHEN** at least one photo is moved to trash successfully
- **THEN** the action SHALL NOT create a library undo step
- **THEN** previous library undo/redo steps SHALL be cleared so they cannot restore missing photos

#### Scenario: Queued load finishes after deletion
- **WHEN** an old open, compare, read-ahead, or thumbnail result arrives after its photo was removed
- **THEN** the result SHALL NOT recreate the catalog entry or thumbnail state

## MODIFIED Requirements

### Requirement: File Locations

The library SHALL show where the file of a photo is stored, separate from virtual
folders. The application SHALL NOT move files after import except through the
explicitly confirmed **Move Photo Files to OS Trash** action. Virtual-folder
operations SHALL NEVER move, copy, rename, or delete a file.

#### Scenario: Show the location
- **WHEN** a user points at a photo in the grid
- **THEN** the path of its file SHALL be shown

#### Scenario: Missing file
- **WHEN** the file of a photo no longer exists at its path
- **THEN** the photo SHALL be displayed with a missing indicator
- **THEN** the user SHALL be able to choose the new location of the file, or of the disk
  folder for all photos in it

#### Scenario: Confirmed trash exception
- **WHEN** a user confirms the separate OS trash action
- **THEN** only the files in the approved deletion units SHALL be moved
- **THEN** no virtual-folder operation SHALL move a file

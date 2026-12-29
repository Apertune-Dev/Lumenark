## ADDED Requirements

### Requirement: Undo Imports

The system SHALL let users undo and redo an import as one step, through the same shortcuts and
controls as other changes in the library, until the application closes. It SHALL ask before it
undoes an import. Undoing SHALL remove the photos that the import added from the library, and the
folders and keywords that it created and that are empty then. It SHALL NOT change, move, or delete
any file.

#### Scenario: Asked first
- **WHEN** a user chooses undo and the last step is an import
- **THEN** the system SHALL say how many photos would be removed, that their files stay on disk, and how long they can be brought back
- **THEN** nothing SHALL change unless the user confirms it, and closing the question SHALL keep the photos

#### Scenario: Redo
- **WHEN** a user undoes an import and redoes it before another change in the library
- **THEN** the photos SHALL be in the library again with their folders, keywords, ratings, and edits, including those made after the import

#### Scenario: Photos that the library had before
- **WHEN** an import also found photos that the library had already, or gave them another file or a JPEG
- **THEN** undoing SHALL leave these photos as they are

#### Scenario: Continued import
- **WHEN** an import was stopped and continued
- **THEN** each part SHALL be a step of its own, and parts from before the application was started SHALL NOT be steps

#### Scenario: Virtual copies
- **WHEN** a virtual copy of an imported photo was created before the import is undone
- **THEN** it SHALL be removed and brought back together with the photo

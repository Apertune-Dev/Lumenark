# Spec Changes: Presets

## ADDED Requirements

### Requirement: Edits of Several Photos

Users SHALL be able to copy the edits of a photo, and to paste edits, use a preset, or reset the edits of all selected
photos in the Library. Each change SHALL be a step in the history of the photo.

#### Scenario: Paste into three photos
- **WHEN** a user copies the edits of one photo, selects three others, and chooses "Paste edits"
- **THEN** all three SHALL get the copied adjustments

#### Scenario: Reset
- **WHEN** a user chooses to reset the edits of selected photos
- **THEN** the application SHALL ask first
- **THEN** the earlier edits SHALL stay in the history of each photo

### Requirement: Rename Develop Presets

Users SHALL be able to rename a develop preset. Import presets that use it SHALL keep using it.

#### Scenario: Rename
- **WHEN** a user renames a preset that new photos get when importing
- **THEN** new photos SHALL get the preset with its new name

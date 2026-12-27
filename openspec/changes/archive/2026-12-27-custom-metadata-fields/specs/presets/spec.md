# Presets Spec Changes

## ADDED Requirements

### Requirement: Custom Metadata Template Presets

The system SHALL allow multiple named metadata templates, and import presets SHALL be able to
reference stable template and field IDs. Renaming a field or template SHALL NOT break those
references.

#### Scenario: Import preset template
- **WHEN** the user imports photos, watches a folder, or shoots tethered with a template, chosen directly or by a preset
- **THEN** imported variants SHALL receive only template values that are currently unknown
- **THEN** existing and intentionally cleared values SHALL be preserved

#### Scenario: Template rename
- **WHEN** a metadata template is renamed
- **THEN** import presets SHALL continue to reference its stable template ID

#### Scenario: Deleted template
- **WHEN** the template of a preset or of an interrupted import does not exist any more
- **THEN** photos SHALL be imported without it, and the choice SHALL say that the template was deleted

# Presets Spec Changes

## ADDED Requirements

### Requirement: Custom Metadata Template Presets

The application-workflows phase SHALL allow multiple named metadata templates and import presets to
reference stable template and field IDs. Renaming a field or template SHALL NOT break those
references.

#### Scenario: Import preset template
- **WHEN** an import preset references a metadata template
- **THEN** imported variants SHALL receive only template values that are currently unknown
- **THEN** existing and intentionally cleared values SHALL be preserved

#### Scenario: Template rename
- **WHEN** a metadata template is renamed
- **THEN** import presets SHALL continue to reference its stable template ID

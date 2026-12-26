## MODIFIED Requirements

### Requirement: Layer Presets and Templates

The system SHALL support saving individual layers or entire layer stacks as reusable templates that
can be applied to other images. Applying one SHALL add its layers above the existing ones as a single
step that can be undone.

#### Scenario: Save layer stack as template
- **WHEN** a user saves a 5-layer portrait retouching stack as "Portrait Pro"
- **THEN** applying "Portrait Pro" to another image SHALL recreate the full
  stack with all masks (masks SHALL be re-projected or re-generated)

#### Scenario: Save some layers
- **WHEN** a user selects layers and saves only these as a template
- **THEN** the template SHALL contain them with their masks, and groups with their content

#### Scenario: Several photos
- **WHEN** a user applies a template to several selected photos in the Library
- **THEN** its layers SHALL be added to each of them, as a step of its history
- **THEN** the system SHALL tell how many photos have masks to check

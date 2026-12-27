# Library Spec Changes

## ADDED Requirements

### Requirement: Custom Field Definitions

The system SHALL define custom metadata fields with stable UUID identities, mutable Unicode names,
namespaces, explicit types, and explicit catalog/project scope. The system SHALL accept only
catalog-scoped text fields and SHALL reject unsupported scopes and types rather than silently
converting them.

#### Scenario: Stable rename
- **WHEN** a custom field is renamed or moved to another valid namespace
- **THEN** its stable ID SHALL remain unchanged
- **THEN** existing values and template references SHALL remain assigned to that ID

#### Scenario: Invalid definition
- **WHEN** a definition has an empty name, invalid namespace, unsupported scope, or duplicate
  name within its scope and namespace after Unicode lowercase normalization
- **THEN** the definition SHALL be rejected with a validation error
- **THEN** existing definitions and values SHALL remain unchanged

#### Scenario: Protected delete
- **WHEN** a field with current or historical value/template references is deleted
- **THEN** the deletion SHALL be rejected and the definition, values, and references SHALL remain intact
- **WHEN** a never-referenced field is deleted
- **THEN** it SHALL be physically deletable

#### Scenario: Cross-connection removal restore
- **WHEN** one catalog connection has removed a photo with custom values and another connection
  attempts to delete the field
- **THEN** the deletion SHALL be rejected by the database-visible historical reference guard
- **THEN** the first connection SHALL still restore the photo and all of its custom values

#### Scenario: Historical undo protection
- **WHEN** a value is cleared, its field deletion is attempted, and the change is undone or redone
- **THEN** the deletion SHALL be rejected while historical references exist
- **THEN** both an absent value and an intentionally cleared empty value SHALL round-trip without
  invalidating the history entry
- **WHEN** undo or redo references a definition that is genuinely missing
- **THEN** the catalog SHALL return a field-not-found error rather than report a conditional no-op

### Requirement: Custom Field Values

The system SHALL store custom values as normalized rows keyed by image variant ID and stable field
ID. Values SHALL be variant-scoped like `Description`; creating a virtual copy SHALL copy current
values and subsequent edits SHALL be independent. An absent row SHALL mean unknown, while a present
empty value SHALL mean intentionally cleared.

#### Scenario: Variant independence
- **WHEN** a virtual copy is created after a custom value is assigned
- **THEN** the copy SHALL start with the same value
- **THEN** changing either variant afterward SHALL NOT change the other variant

#### Scenario: Batch partial failure
- **WHEN** a service batch contains valid updates and invalid image, field, or value updates
- **THEN** valid updates SHALL be applied and each invalid item SHALL be reported
- **THEN** a database or race failure SHALL NOT be hidden as a successful partial result

#### Scenario: Persistence and existing undo model
- **WHEN** custom values are written and the catalog is reopened
- **THEN** the values SHALL remain available
- **WHEN** a change is undone or redone through the existing Library session stack
- **THEN** the complete before/after value SHALL be restored without requiring a new persistent
  undo-history system

### Requirement: Custom Metadata Templates

The system SHALL store metadata templates with stable template IDs and field-ID/value references.
Applying a template SHALL fill only unknown values and SHALL NOT overwrite existing or intentionally
cleared values. Template references SHALL survive field renames.

#### Scenario: Template application
- **WHEN** a template containing a field ID and text is applied to a variant with no value for that field
- **THEN** the rendered value SHALL be assigned
- **WHEN** the variant already has a value or an intentionally cleared value
- **THEN** that value SHALL remain unchanged

#### Scenario: Template field rename
- **WHEN** a field referenced by a template is renamed
- **THEN** the template SHALL continue to reference the same stable field ID
- **THEN** applying the template SHALL use the renamed definition

### Requirement: Custom Fields in the Application

The settings SHALL have a list of the custom fields of the library, where the user can create, rename, and delete them.
The Library SHALL show the fields with the other metadata of the selected photos, and change them for all of these
photos.

#### Scenario: Create a field
- **WHEN** the user adds a field with a new name
- **THEN** it SHALL appear next to the selected photos at once
- **WHEN** the name is used already
- **THEN** the reason SHALL be shown, and the text that the user typed SHALL stay

#### Scenario: Field that is used
- **WHEN** photos or templates use a field, or did once
- **THEN** the list SHALL show how many photos have a value, and SHALL only offer to rename the field

#### Scenario: Several photos
- **WHEN** the selected photos have different values
- **THEN** the field SHALL say so instead of showing one of them
- **WHEN** the user changes a field that several of the photos have a different value for
- **THEN** the application SHALL ask first
- **THEN** the change SHALL be one step that can be undone

#### Scenario: Remove a value
- **WHEN** the user empties a field
- **THEN** photos with a value SHALL remember that it was removed, and photos without one SHALL NOT change

### Requirement: Templates in the Application

The settings SHALL have a list of the templates, where the user can create, change, and delete them. The user SHALL be
able to apply one to the selected photos.

#### Scenario: Apply to several photos
- **WHEN** the user applies a template to the selected photos
- **THEN** only fields without a value SHALL be filled in, as one step that can be undone
- **THEN** the application SHALL tell how many photos changed

#### Scenario: Change or delete a template
- **WHEN** the user changes or deletes a template
- **THEN** photos SHALL keep the values that they got from it

### Requirement: Custom Field Search

The text search of the Library, of smart folders, and of the MCP server SHALL include custom values without regard to
the case of Unicode letters.

#### Scenario: Unicode search
- **WHEN** a user searches for a Unicode value or field name with different letter casing
- **THEN** matching variants SHALL be found without losing the original text
- **THEN** the name of a field SHALL only find variants with a value in it

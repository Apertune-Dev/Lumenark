# Proposal: Custom Metadata Fields and Templates

## Summary

Add stable, queryable custom metadata to the catalog instead of storing an unqueryable JSON blob.
The first increment provides catalog-scoped text field definitions, normalized values for each
image variant, and metadata templates whose assignments reference stable field IDs. Later
increments add the application workflows and XMP/export/MCP interchange.

## Why

The existing `Description` has a fixed set of fields and `DescriptionTemplate` only supports
creator and copyright. Photographers need their own metadata without giving up search, batch
editing, templates, virtual-copy behavior, or lossless interchange. Stable field IDs allow a field
to be renamed without breaking values or template assignments.

## Decisions

- **Initial type and scope:** text fields in catalog scope only. The representation reserves the
  scope and type dimensions for project-scoped and typed/multi-value fields, but rejects them
  until their own approved increments.
- **Stable identity:** field and template IDs are UUIDs. Names and namespaces are mutable display
  metadata, never assignment keys.
- **Value scope:** values are variant-scoped (`image_id` identifies a virtual copy), matching
  `Description`. Creating a virtual copy copies current values; later edits are independent.
  Interchange must not silently turn these into file-scoped values.
- **Unknown versus cleared:** no row means unknown. A present empty string means intentionally
  cleared, matching the existing description convention.
- **Validation:** field names are nonempty Unicode text, trimmed and limited to 128 characters.
  Namespaces are nonempty ASCII identifiers (letters, digits, `.`, `_`, `-`, starting with a
  letter), trimmed and limited to 64 characters. Names are unique after Unicode lowercase
  normalization within a namespace and scope. Values are optional UTF-8 text, trimmed at the edges, limited to 4096
  characters, and reject NUL/unsupported control characters. There is one value per variant and
  field; no required fields are introduced in this increment.
- **Rename and delete:** renaming changes only the definition. Deleting a field with current or
  historical value/template references is rejected so removal journals and session undo entries
  cannot be invalidated across catalog connections. Only never-referenced definitions can be
  physically deleted in this phase; this deliberately favors recoverability and stable IDs over
  name reuse. Templates can be renamed or deleted without changing photo values.
- **Templates:** templates have stable IDs and contain field-ID/value pairs. Applying a template
  fills only unknown values, never intentionally cleared or existing values. `{year}` is rendered
  from each image's own capture time using the existing description-template convention.
- **Undo:** definitions and values persist in the catalog. Undo/redo uses the existing session-only
  Library stack; this change does not introduce a new persistent undo-history system.
- **Batch writes:** the catalog primitive is atomic. The service batch API reports invalid items
  and applies the valid subset, allowing a UI to show partial failure without corrupting values.

## Phase boundary

### Phase 1 — core/catalog/services (this PR)

Definitions, values, templates, migration, validation, rename/delete behavior, variant copying,
removal journaling, catalog undo values, and service APIs for batch writes and template application.

### Phase 2 — application workflows

Batch editor, multiple-template UI, import presets, Library value and definition/template undo
integration, Unicode search/filter/smart-folder support, and user-facing validation.

### Phase 3 — interchange

XMP sidecars, embedded export metadata, metadata controls, MCP DTOs, unknown-XMP preservation,
and export all/none/custom behavior. Virtual-copy sidecars must preserve the variant-scope rule.

## Out of scope for phase 1

- Project-scoped fields, non-text types, and multi-value fields.
- Application widgets, import-preset UI, search/filter/smart-folder integration, and MCP DTOs.
- Reading or writing custom fields in XMP/embedded exports.
- Persistent undo history across application restarts.
- Modifying original image files.

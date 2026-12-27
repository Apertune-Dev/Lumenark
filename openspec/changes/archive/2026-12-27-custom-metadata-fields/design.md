# Design: Custom Metadata Fields and Templates

## Domain model

New pure types live in `lumenark-core`:

```rust
CustomFieldId(Uuid)
CustomTemplateId(Uuid)
CustomFieldType = Text
CustomFieldScope = Catalog | Project

CustomFieldDefinition {
    id: CustomFieldId,
    name: String,
    namespace: String,
    field_type: CustomFieldType,
    scope: CustomFieldScope,
    project_id: Option<FolderId>,
}

CustomFieldValueUpdate {
    image_id: ImageId,
    field_id: CustomFieldId,
    value: Option<String>, // None = unknown/no row; Some("") = cleared
}

CustomFieldValueChange {
    image_id: ImageId,
    field_id: CustomFieldId,
    before: Option<String>,
    after: Option<String>,
}

CustomMetadataTemplate {
    id: CustomTemplateId,
    name: String,
    values: Vec<CustomTemplateValue>,
}

CustomTemplateValue {
    field_id: CustomFieldId,
    value: String,
}
```

`Project` and `project_id` are represented so the serialized/domain model has an explicit scope
dimension, but phase 1 validation rejects project-scoped definitions. `Text` is the only accepted
field type. Definition and template names are normalized before storage. Normalized lowercase keys
are stored separately for Unicode-lowercase uniqueness checks; original Unicode display names
remain available. This is the same explicit normalization used by the existing library search,
not a claim of full Unicode case folding.

## Catalog migration

Append migrations 17 and 18; never edit an earlier migration. The exact names of the primary
tables are part of the design. Migration 17 creates:

```sql
CREATE TABLE custom_field_definitions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    namespace TEXT NOT NULL,
    field_type TEXT NOT NULL,
    scope TEXT NOT NULL,
    project_id TEXT,
    project_key TEXT NOT NULL DEFAULT '',
    namespace_key TEXT NOT NULL,
    name_key TEXT NOT NULL,
    UNIQUE (scope, project_key, namespace_key, name_key)
);

CREATE TABLE custom_field_values (
    image_id TEXT NOT NULL REFERENCES images(id) ON DELETE CASCADE,
    field_id TEXT NOT NULL REFERENCES custom_field_definitions(id) ON DELETE RESTRICT,
    value TEXT NOT NULL,
    PRIMARY KEY (image_id, field_id)
);

CREATE INDEX custom_field_values_field ON custom_field_values(field_id);

CREATE TABLE custom_metadata_templates (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    name_key TEXT NOT NULL UNIQUE
);

CREATE TABLE custom_metadata_template_values (
    template_id TEXT NOT NULL REFERENCES custom_metadata_templates(id) ON DELETE CASCADE,
    field_id TEXT NOT NULL REFERENCES custom_field_definitions(id) ON DELETE RESTRICT,
    value TEXT NOT NULL,
    PRIMARY KEY (template_id, field_id)
);
```

Migration 18 then adds a database-visible historical reference guard:

```sql
ALTER TABLE custom_field_definitions
    ADD COLUMN reference_guard INTEGER NOT NULL DEFAULT 0;

UPDATE custom_field_definitions SET reference_guard = 1;
```

The upgrade conservatively guards every pre-existing definition because temporary removal
journals and session undo history cannot be enumerated reliably during migration. New definitions
start at zero. The first value or template reference sets the guard to one permanently for this
phase, including when a value is later cleared or its template is deleted.

Migration 20 adds triggers that mark sidecars pending after custom-value inserts, updates, and
deletes, and after definition creation, rename, or deletion. Definition changes mark every image;
value changes mark only the affected variant.

`project_key` is empty for catalog scope and contains the stable project folder ID for a future
project scope. It avoids SQLite's NULL behavior in unique indexes. Phase 1 writes only empty
`project_key`/`catalog` rows. Values are relational rows, not a JSON map.

## Catalog behavior

- `create_custom_field`, `custom_field_definitions`, `rename_custom_field`, and
  `delete_custom_field` manage definitions. Rename preserves the ID, type, scope, values, and
  template references. Delete returns a specific in-use error for current values, template
  references, removal-journal values, or the persistent historical guard. Consequently only a
  never-referenced definition can be physically deleted in this phase; previously used definitions
  and their names remain reserved rather than silently invalidating another connection's restore
  or this session's undo history.
- `set_custom_field_values` validates every image/field/value and applies a batch in one
  transaction. Duplicate `(image_id, field_id)` updates are rejected. It returns before/after
  values for successful changes. `custom_field_values` reads a variant's normalized map.
- `create_custom_template`, `custom_metadata_templates`, `rename_custom_template`, and
  `delete_custom_template` manage templates. Every template field ID must exist and occur only
  once in a template. Deleting a template cascades only its own template-value rows.
- Field deletion also checks the temporary removal journal. The persistent guard is what protects
  journals belonging to other connections, which SQLite TEMP tables cannot expose.
- `create_variant` copies custom values to the new image ID. The existing removal journal stores
  and restores `custom_field_values` with the other per-image tables.
- `PhotoValue::CustomField` stores field ID and optional before/after text. Catalog undo/redo
  conditionally updates the normalized row only if the expected old value is still present. A
  missing definition returns `CustomFieldNotFound`, distinct from an ordinary conditional conflict
  returning no change. The Library's existing in-memory `Steps` remains the owner of undo history.

## Services

A `custom_metadata` service module wraps catalog operations and owns template rendering/application.
Its batch function validates items independently, returns successful `CustomFieldValueChange`
values plus per-item failures, and sends the valid subset to the atomic catalog primitive. A
race or database failure still aborts rather than silently committing an unverified subset.

Template application renders `{year}` independently from each image's capture time, skips empty
rendered values, and emits updates only for currently unknown values. Existing and intentionally cleared values are not overwritten. A
fill-only catalog primitive rechecks absence inside the write transaction, so a concurrent edit or
clearing cannot be overwritten by a stale template read. The application-workflows phase will
connect these changes to `Library` and its existing undo stack.

## Interchange encoding and conflict behavior

Custom metadata uses the `lumenark:CustomMetadata` XML element with a versioned JSON envelope:
`{"version":1,"fields":[...]}`. Each field flattens its `CustomFieldDefinition` and adds an
explicit `value` string or null. The stable UUID, display name, namespace, type, and scope therefore
remain explicit without dynamic XML namespaces or leaked static strings. Null means unknown and an
empty string means intentionally cleared.

Sidecars contain all definitions and values for the base variant. Embedded exports contain only
selected fields with present values. New exports never copy unknown source XMP. DNG/original-copy
exports remain byte-identical copies and ignore metadata selection. Original image bytes are never
modified.

The writer replaces exact owned XMP properties rather than the whole Lumenark namespace. Foreign
XML, unknown Lumenark properties, top-level envelope extensions, and unrecognized field entries are
preserved. An unsupported envelope version, malformed global structure, or duplicate current stable
ID fails closed before a sidecar is replaced. Readback verification checks every current projection
after writing.

Initial import shares the `add_photos` transaction. For the same stable ID, the catalog definition
wins and a compatible value imports with a conflict report. A different ID with the same normalized
name, namespace, and scope is skipped and reported; names are never assignment keys. Invalid or
unsupported entries are reported per field, while database errors roll back the photo and values.
Explicit re-import changes only entries present in the sidecar: present null clears, absent fields
remain untouched, and standard plus custom metadata share one transaction.

Virtual copies retain base-variant-only sidecar writing and re-import; copies are skipped rather
than collapsing values into a shared file. Embedded export uses the current variant ID and values.
Importing an exported file as a new base variant adopts those values with the new image ID.

ExportMetadata keeps the existing All/None/Custom choice. All selects every available stable ID,
None selects none, and Custom combines an include switch with a stable-ID set. Selection stays out
of `MetadataParts`, which `lumenark-image` uses independently for EXIF/MakerNote preservation.
MCP exposes definition list, variant-value get, and bounded batch set tools using the same service
projection and validation. Audit outcomes count accepted items, including valid no-ops, rather than
only changed rows; mixed accepted/rejected batches are partial. Audit details contain counts and
stable IDs, not value text.

## Verification

Phase 1 tests cover migrations 16→17 and 17→18, guard initialization and rerun safety, validation
and Unicode names/values, duplicate names, unknown images/fields, atomic catalog rollback, service
partial failure, rename/delete with current and historical references, never-referenced deletion,
variant copying, two-connection removal/restoration, template application, clear/delete/undo/redo
for absent and empty-string values, missing-definition errors, and reopen persistence.

Phase 3 tests cover migration 18→19 and trigger scope, fixed-UUID fixture imports, same-ID and
same-name conflicts, unsupported versions and empty envelopes, unknown XML and envelope entries,
atomic photo import, explicit re-import, original-file/sidecar integrity, base-variant isolation,
custom-only export, All/None/selected-ID behavior, byte-identical DNG copies, and MCP round trips
with partial-failure audits. Phase 2 retains separate tests for Unicode search, import presets, and
application batch/template workflows.

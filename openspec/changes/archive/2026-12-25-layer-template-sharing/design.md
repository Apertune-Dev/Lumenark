# Design

## File Format

Use the extension `.lumtemplate` and this JSON envelope for both one and many templates:

```json
{
  "format": "lumenark-layer-templates",
  "version": 1,
  "templates": ["LayerTemplate values"]
}
```

`LayerTemplate` keeps its existing `{name, size, layer_count, edits}` representation. The outer version is independent of `EditGraph::CURRENT_VERSION`; one file can therefore contain inner graphs of different supported versions. Accept only outer version 1 initially. Inner graphs continue through `EditGraph::from_json`, including its existing upgrade paths and rejection of unsupported versions.

The internal preset-store array and backup format do not change.

## Service API

Add service functions in `lumenark-services::layer_template`:

- `export_templates(path, templates)` validates a nonempty slice and writes one envelope.
- `import_templates(path, store)` returns a `TemplateImportReport` containing the validated templates, the number renamed, and whether any painted or subject masks need review after application.

The app calls `PresetStore::upsert` only after a successful import report and then uses the existing save/status path. Export-one passes a one-element slice; export-all passes the store's values.

Add `ServiceError::TemplateFile(String)` for envelope and validation failures. Existing template-application errors remain unchanged.

## Validation and Safety

Import and export share template validation:

- Require trimmed, nonempty names, finite positive source sizes, nonempty layers, and a recomputed layer count that matches the metadata.
- Parse every inner graph eagerly. Reject unsupported inner versions instead of leaving them lazy.
- Require the layers-only graph shape produced by `LayerTemplate::from_session`: default background, look, camera profile, lens, geometry, repairs, and starting detail.
- Run semantic adjustment/layer/mask validation. A template-specific mode permits finite mask radii above 1 because crop and aspect-ratio reprojection can legitimately produce them; ordinary graph validation keeps its existing range checks.
- Reject unknown envelope or template fields and report the offending template index/name.

Read at most 64 MiB plus one byte with `Read::take`, rejecting larger input before JSON deserialization. Apply the same 64 MiB limit to serialized export bytes before writing, so every successful export can be read back. Before parsing inner graphs, inspect raw subject-mask images and sum their run lengths without allocating the expanded pixels. Reject invalid dimensions/runs and more than 64 MiB of expanded mask data per file. Plugin and AI references remain data and are not executed.

Validate the complete file before returning any imported values, so an error cannot leave a partially imported batch.

## Names and Persistence

Build the set of existing names and plan the whole import before changing the store. Exact case-sensitive conflicts, including duplicates within the file, receive the first free `Name 2`, `Name 3`, etc. A per-name next-suffix map avoids rescanning from 2 for every duplicate. Existing templates are never silently replaced. The report contains the final names for status display.

Export serializes and validates everything before writing. Write to a `NamedTempFile` in the destination directory and persist it only after the complete write succeeds, so an existing destination is not truncated by a failed export. The save dialog remains responsible for overwrite confirmation.

## UI

In the Layers panel's **Templates** menu:

- **Import…** is always available, including with an empty store.
- **Export all…** and **Manage templates…** are enabled when templates exist.

The manager keeps the shared rename/delete list unchanged and adds an **Export…** menu naming each template, **Export all…**, and **Import…**. File pickers follow the settings-profile pattern and sanitize default filenames.

After import, status reports the count and final names when conflicts were renamed. If the file contains painted or subject masks, it also tells the user to check the existing ⚠ markers after applying the templates. Applying a template continues to create those markers; import alone does not alter photos.

## Dependencies

No new dependencies are needed. The service uses the existing `serde_json` and `tempfile` crates, and the app uses the existing `rfd` file dialogs. NOTICE therefore does not change.

## Tests

Cover one/all round-trips, wrong formats, outer versions 0 and newer, malformed and unknown fields, invalid names/sizes/counts, non-layer payloads, unsupported inner graphs, duplicate conflicts, oversized input and mask expansion, large valid radii, mask-review reporting, and preservation of an existing destination after failed export. Add app-helper tests for safe filenames and import status where practical.

## Architecture

ADR-047 supersedes only ADR-027's “foreign develop settings are never applied” rule. The SQLite catalog remains the system of record, sidecars remain projections read at explicit edges, and native Lumenark graphs retain priority.

The implementation has four layers:

1. `lumenark-core::develop_import` contains pure property-bag, provenance, compatibility-report, and mapping types. It maps canonical property names to an `EditGraph` without file or XML I/O.
2. `lumenark-services::xmp::develop` reads top-level RDF attributes and simple elements in the Camera Raw and Lightroom namespaces. Namespace URIs, not literal prefixes, determine canonical `crs:`/`lr:` names. Structured elements and duplicate properties are retained for reporting.
3. Import and sidecar services decide whether mapping is allowed, apply the resulting graph through the existing catalog/history APIs, and return reports. No mapping code writes XMP.
4. The application shows the compatibility report and confirmed re-import preview. The existing sidecar writer continues to replace only Lumenark-owned properties.

No new crate dependency or catalog migration is required in this increment. Import-job report summaries use serializable, EQ-compatible core types so existing persistent import-job equality and resume behavior remain intact. Detailed before/after previews are transient service values.

## Property and report model

```rust
DevelopPropertyBag {
    values: BTreeMap<String, String>,
    duplicates: BTreeSet<String>,
    structured: BTreeSet<String>,
}

DevelopImportProvenance {
    source: DevelopSource::LightroomCameraRaw,
    mapping_version: 1,
    process_version: Option<String>,
    application_version: Option<String>,
    assumed_process_2012: bool,
}

DevelopFieldIssue {
    property: String,
    kind: DevelopIssueKind,
    value: Option<String>,
}

DevelopFieldChange {
    property: String,
    before: f32,
    after: f32,
}

DevelopCompatibilityReport {
    provenance: DevelopImportProvenance,
    mapped: Vec<DevelopFieldChange>,
    issues: Vec<DevelopFieldIssue>,
    applicable: bool,
}
```

`values` keeps the first value for diagnostics, while `duplicates` prevents that value from being applied. `structured` distinguishes a nested XML value from an unset blank field. Blank simple unknown properties are ignored; blank recognized numeric properties and structured unsupported properties are reported. Issue kinds distinguish unsupported fields, invalid numbers, out-of-range values, duplicates, unsupported/missing process versions, conflicting settings, and a native-graph/catalog conflict.

`DevelopImportSummary` contains the image ID, provenance, mapped/changed counts, applied flag, and issues. It is stored in current and resumed import-job reports. `DevelopCompatibilityReport` additionally contains typed before/after numbers for the re-import preview. A summary is report metadata, not a second edit store.

## Accepted process versions

Mapping version 1 accepts `crs:ProcessVersion` values `6.7`, `10.0`, `11.0`, and numeric `15.x` releases, which use the Process-2012 slider family. Any other present value is reported and the complete mapping is rejected. If the property is absent, mapping is allowed only when Process-2012-specific fields are present; the report sets `assumed_process_2012`. A sidecar containing only legacy tone fields without a process version is rejected rather than interpreted under the wrong process.

`crs:Version` is retained as application-version provenance, not interpreted as the process version. `crs:HasSettings="false"` and `crs:AlreadyApplied="true"` suppress mapping, preventing exported/rendered photos from being edited twice.

## Mapping version 1

All targets are in `EditGraph.base`; no layer, mask, geometry, repair, lens, profile, or look is created or changed by the mapper.

| Canonical XMP property | Lumenark target | Accepted value and behavior |
|---|---|---|
| `crs:Exposure2012` | `light.exposure` | Finite -4.0…4.0 EV; wider Camera Raw values are reported and skipped |
| `crs:Contrast2012` | `light.contrast` | Finite -100…100 |
| `crs:Highlights2012` | `light.highlights` | Finite -100…100 |
| `crs:Shadows2012` | `light.shadows` | Finite -100…100 |
| `crs:Whites2012` | `light.whites` | Finite -100…100 |
| `crs:Blacks2012` | `light.blacks` | Finite -100…100 |
| `crs:Temperature` | `white_balance` | Finite Kelvin representable by Lumenark without clamping; the before/after report uses Kelvin |
| `crs:Tint` | `white_balance.tint` | Finite -100…100; wider Camera Raw values are reported and skipped |
| `crs:Vibrance` | `color.vibrance` | Finite -100…100 |
| `crs:Saturation` | `color.saturation` | Finite -100…100 |
| `crs:Sharpness` | `sharpening.amount` | Finite 0…100 |
| `crs:SharpenRadius` | `sharpening.radius` | Finite 0.5…3.0 |
| `crs:LuminanceNoiseReduction` | `noise_reduction.luminance` | Finite 0…100 |
| `crs:LuminanceNoiseReductionDetail` | `noise_reduction.detail` | Finite 0…100 |
| `crs:ColorNoiseReduction` | `noise_reduction.color` | Finite 0…100 |

Absent properties leave the corresponding starting or catalog value untouched. Present neutral values are applied intentionally. Every successfully read property appears in `mapped`, including an unchanged value; `changed` counts only actual before/after differences.

`crs:Brightness`, legacy non-2012 tone fields, `crs:WhiteBalance` named presets, sharpening detail/edge masking, noise-reduction contrast/detail fields without an exact target, dehaze/texture, curves, HSL/color grading, lens/geometry, local corrections, and all unknown properties are reported rather than approximated. `crs:WhiteBalance="Custom"` is a marker and is ignored when numeric temperature/tint supplies the value; without numeric values it is reported as incomplete. Known file/preset metadata and blank unknown fields are not reported as develop issues; blank recognized numeric attributes and elements are invalid and reported.

These are parameter mappings, not a promise of identical tone or color rendering. In particular, Kelvin conversion uses Lumenark's existing logarithmic white-balance representation and rejects values it would have to clamp.

## Initial import

- If the selected XMP source contains a native `lumenark:` graph, that graph wins and foreign mapping is reported as not applied.
- Otherwise the mapper starts with the same camera profile, starting detail, and starting lens as a normal new import. A nonempty supported mapping becomes `added_edits`, so it is a history transition from the normal starting graph rather than a forged native sidecar graph.
- An import preset is not combined with a nonempty foreign mapping, matching the existing native-edit behavior. If no supported field maps, the preset can still apply and the foreign issues remain in the report.
- Duplicate/path-known imports keep their existing catalog entries and graphs. No timestamp or automatic merge is introduced.
- Directly opening a new photo uses the same mapping and retains its compatibility report in `ImageSession` for the application to show. Opening a photo already in the catalog does not remap it.
- Sidecar XMP remains the single develop source; embedded XMP is not merged into it when both exist.

## Explicit re-import and confirmation

`preview_develop_reimport` reads the selected base variants and returns, per photo, the current graph, standard and custom metadata, sidecar content hash, native-graph state, and a candidate mapping report/graph. The dialog lists mapped before/after values and every foreign-develop and custom-metadata issue before any catalog change. Cancelling performs no writes.

`reimport_sidecars_confirmed` accepts those previews. It preflights every selected photo and rejects the batch if the current graph, standard or custom catalog metadata, or sidecar hash differs from the preview. This prevents a changed file or another catalog edit from being overwritten under a stale confirmation. Standard and custom metadata are then re-imported together through the catalog's existing explicit re-import transaction.

After confirmation:

- Standard and custom metadata retain the custom-metadata interchange behavior; custom fields absent from the sidecar remain untouched.
- Existing native-Lumenark re-import behavior is unchanged.
- With no native graph, valid foreign fields merge into the current graph. Unrelated catalog edits and all non-mapped graph sections remain unchanged, and a changed graph is saved as a new history step.
- Unsupported/invalid fields are only reported; they are not applied and are not removed from the source sidecar.
- Virtual copies remain excluded from sidecar re-import, as before.

The preflight is per batch: a stale preview aborts before any selected photo is changed. Ordinary read/parse failures retain the existing per-file failure report behavior.

## Preservation and fixtures

The mapper never serializes XMP. Existing sidecar writing continues to preserve `crs:`, `lr:`, structured foreign XML, and unknown namespaces; tests compare the original photo and source sidecar bytes after import and verify unsupported content after a later Lumenark write.

`crates/lumenark-services/tests/fixtures/lightroom-global.xmp` is an original synthetic Apache-2.0 fixture containing supported values, an unsupported field, a structured mask, an unknown future property, and foreign XML. `fixtures/README.md` records its license and synthetic status. Golden tests calculate expected adjustment values independently from the fixture numbers. Legacy/future process versions, duplicates, malformed numbers, native graphs, stale confirmations, and original-file integrity use focused mutations or additional original fixtures. Real Adobe output must be reviewed separately before claiming broad compatibility.

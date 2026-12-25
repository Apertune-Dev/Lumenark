## MODIFIED Requirements

### Requirement: Develop Tools

Phases 2 and 3 SHALL expose `develop_get_edit_graph`,
`develop_apply_preset`, `develop_create_layer`, `develop_set_layer_param`, and
`develop_export_render`. Every successful edit SHALL be saved as at most one
new edit-history step. Before history, the MCP-editable graph subset SHALL pass
shared validation. Unknown JSON fields SHALL be rejected rather than ignored.
Preview rendering SHALL follow the added Preview Rendering requirement.

#### Scenario: Apply preset via MCP
- **WHEN** an MCP client calls `develop_apply_preset` with a configured preset
  name on a set of image IDs
- **THEN** the preset SHALL be applied to each image's edit graph through the
  UI-free service layer
- **THEN** each changed image SHALL record the operation in its edit history
- **THEN** audit detail SHALL distinguish requested, changed, and failed counts

#### Scenario: Reject an invalid develop result
- **WHEN** a preset, layer command, or adjustment patch would create an invalid graph
- **THEN** the server SHALL reject it before saving edits or history
- **THEN** unknown adjustment keys and non-normalized mask geometry SHALL be errors
- **THEN** base/look adjustments, layers, and masks SHALL be validated; repairs, lens, geometry, profiles, and plugin effects SHALL only be preserved, not claimed validated

#### Scenario: Reject invalid looks and strict preset configuration
- **WHEN** a look amount or nested adjustment is invalid, a table look is supplied, or preset JSON contains unknown fields or duplicate/empty names
- **THEN** startup or application SHALL fail before graph or history mutation
- **THEN** missing history SHALL NOT be initialized by the rejected operation

### Requirement: MCP Resources

Phases 2 and 3 SHALL expose `lumenark://catalog/schema`,
`lumenark://image/{id}/edit-graph`, `lumenark://image/{id}/thumbnail`, and
`lumenark://presets`. The schema resource SHALL describe the actual migrated
database. The thumbnail SHALL follow the added Preview Rendering requirement.

#### Scenario: Read edit graph resource
- **WHEN** an MCP client reads `lumenark://image/{id}/edit-graph` for a valid ID
- **THEN** the server SHALL return the same current edit graph JSON exposed by
  `develop_get_edit_graph`

#### Scenario: Read an unknown edit graph resource
- **WHEN** the URI contains a well-formed UUID that is not in the catalog
- **THEN** the server SHALL return `resource_not_found`
- **THEN** a malformed UUID SHALL remain `invalid_params`

## ADDED Requirements

### Requirement: Preview Rendering

Phase 3 SHALL return native MCP image content from `develop_export_render` and
a JPEG blob from `lumenark://image/{id}/thumbnail`. Rendering SHALL use the
strict stored graph and a bounded view, preserve aspect ratio without
upscaling, and fail unsupported edits or repairs rather than omitting them.
Output SHALL be 8-bit sRGB with default metadata.

#### Scenario: Render preview via MCP
- **WHEN** a client calls `develop_export_render` with a valid image ID and JPEG or PNG options
- **THEN** the result SHALL contain an MCP image block with standard base64 and the declared MIME type
- **THEN** decoding SHALL verify the actual format and bounded dimensions

#### Scenario: Read thumbnail resource
- **WHEN** a client reads `lumenark://image/{id}/thumbnail` for a valid ID
- **THEN** the result SHALL contain one blob with the request URI and `image/jpeg` MIME type
- **THEN** the JPEG SHALL be bounded to 384 pixels on its longest side without upscaling

#### Scenario: Reject an incomplete or stale render
- **WHEN** the source is missing or changed, an edit, profile, look, repair, or plugin effect cannot be rendered strictly, RAW decoding needs an embedded-preview fallback, or a non-Linear RAW profile has no decoder look
- **THEN** the server SHALL return a structured render error and no image payload
- **THEN** embedded RAW previews and look-less non-Linear development SHALL NOT be substituted
- **THEN** a repair without renderable patches SHALL be an error
- **THEN** the server SHALL NOT silently omit the unavailable edit or update the catalog

### Requirement: Preview Input Validation

`max_edge` SHALL default to 1,024 and accept only 1–2,048. Formats SHALL be
`jpeg`, `jpg`, or `png`. JPEG quality SHALL default to 85, accept only 1–100,
and be rejected for PNG. Invalid values SHALL be rejected rather than clamped.
IDs SHALL be limited to 128 characters, resource URIs to 512, and render error
messages to 1,024 Unicode characters.

#### Scenario: Accept exact JSON integer forms
- **WHEN** `max_edge` or quality uses zero-fraction decimal or exponent notation within its allowed range
- **THEN** the server SHALL accept its exact mathematical integer value using JSON Schema integer semantics
- **WHEN** the exact value is fractional, negative, overflowing, or outside its allowed range
- **THEN** the server SHALL return `invalid_render_options` without starting source decoding

#### Scenario: Validate render numbers with nested metadata
- **WHEN** render params contain nested metadata, including keys reserved by serialization libraries
- **THEN** validation SHALL use the exact target argument lexemes and SHALL NOT be bypassed by metadata
- **THEN** recognized input that cannot be validated SHALL fail closed without tool dispatch

#### Scenario: Reject invalid render options
- **WHEN** a client supplies zero, negative, or oversized `max_edge`, an unknown format or field, out-of-range or overflowing quality, a wrong JSON type, an explicit null option, or quality with PNG
- **THEN** the server SHALL return `invalid_params` with `data.kind` = `invalid_render_options`
- **THEN** source decoding SHALL NOT start

#### Scenario: Reject malformed argument fields
- **WHEN** the arguments object contains a wrong JSON type, an explicit null option, an overflowing number, or an unknown field
- **THEN** the server SHALL return `invalid_params` with the appropriate structured `data.kind`
- **THEN** the error SHALL be bounded and source decoding SHALL NOT start

#### Scenario: Reject malformed or unknown images
- **WHEN** an ID is missing, supplied through both `id` and `image_id`, the wrong JSON type, malformed, or absent from the catalog
- **THEN** a missing, doubly aliased, wrongly typed, or malformed ID SHALL return `invalid_params` with `data.kind` = `invalid_image_id`
- **THEN** an unknown tool image SHALL return `invalid_params` and an unknown resource image SHALL return `resource_not_found`, subject to protocol negotiation
- **THEN** both SHALL use `data.kind` = `image_not_found` for an unknown image

#### Scenario: Bound render error frames
- **WHEN** an ID, URI, or source/render error exceeds its input or message bound
- **THEN** the server SHALL reject or truncate it with an explicit marker before constructing the error response
- **THEN** the error SHALL retain its structured kind and SHALL NOT echo unbounded input

### Requirement: Preview Response Limits

Encoded tool responses SHALL NOT exceed 4 MiB and thumbnail responses SHALL NOT
exceed 1 MiB. Complete frame budgets SHALL be 8 MiB and 2 MiB respectively,
including a 64 KiB metadata/error reserve. The transport SHALL measure the
actual serialized JSON-RPC response, including its request ID, result or error,
and newline, rather than estimating only the image payload. Only one render
SHALL run at a time. Base64 length SHALL be checked before allocation.

#### Scenario: Enforce encoded and frame limits
- **WHEN** encoded bytes, base64 length, actual dimensions, the reserved payload budget, or the exact JSON-RPC frame exceeds its limit
- **THEN** the server SHALL return `internal_error` with `data.kind` = `response_too_large` and no image payload
- **THEN** error data SHALL include actual and limit values where applicable
- **THEN** the error SHALL echo the request ID when that error fits the budget
- **THEN** if the bounded error cannot echo that ID within the budget, the server SHALL close the transport without writing the oversized original or replacement

#### Scenario: Bound malformed render request errors
- **WHEN** malformed typed params for a render tool or thumbnail resource are represented as a raw custom request
- **THEN** its validation error SHALL use the corresponding render or thumbnail frame budget and request-ID rules

#### Scenario: Reject ambiguous request ID reuse
- **WHEN** a client reuses an ID while its previous request is still pending or its response is still being written, including after cancellation
- **THEN** the server SHALL NOT dispatch the duplicate or overwrite the original request's budget
- **THEN** the server SHALL close the session so a late response cannot inherit another request's identity or budget

#### Scenario: Serialize active renders
- **WHEN** a second preview or thumbnail arrives while one render is active
- **THEN** the second SHALL wait for the single render permit
- **THEN** the catalog state lock SHALL remain available to other requests

### Requirement: Preview Read Safety

Preview operations SHALL remain available in read-only mode and SHALL NOT write
the catalog, history, settings, originals, exports, thumbnail caches, or audit
log. Stored source hash and dimensions SHALL be verified. The catalog state
lock SHALL be released before blocking decode, render, or encode work.

#### Scenario: Render in read-only mode without persistent writes
- **WHEN** a client renders a preview or thumbnail while read-only mode is enabled
- **THEN** the operation SHALL succeed under the same rules as writable mode
- **THEN** catalog and original bytes, history, settings, export/cache files, and audit entries SHALL remain unchanged

#### Scenario: Reject a changed or unverifiable source
- **WHEN** the stored source hash is empty or no longer matches the decoded file, or nonzero stored dimensions no longer match
- **THEN** the server SHALL return `internal_error` with `data.kind` = `source_changed`
- **THEN** the server SHALL NOT render stale or unverifiable edits or update file metadata

#### Scenario: Do not hold the catalog lock during rendering
- **WHEN** a blocking render is paused after its snapshot is taken
- **THEN** another request SHALL be able to read or write catalog state before the render finishes
- **THEN** the render SHALL use only its owned image/graph snapshot and renderer

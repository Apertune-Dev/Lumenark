# MCP Server Spec

## Purpose

Model Context Protocol (MCP) server exposing Lumenark's library, editing, and
AI operations to external AI agents and automation tools. Built with `rmcp`
(the official Rust MCP SDK).

## Requirements

### Requirement: Embedded MCP Server

The MCP server SHALL be part of the desktop application, as the command
`lumenark mcp`. It SHALL open no window and use the catalog of the application
unless another one is given. The settings SHALL show what users add to an
assistant, with and without permission for changes. Streamable HTTP for network
clients remains follow-up work.

#### Scenario: Connect an assistant
- **WHEN** a user adds the copied settings to an assistant and starts it
- **THEN** the assistant SHALL be able to list the tools and use the library of the application

#### Scenario: Without permission for changes
- **WHEN** the user turns off "Allow changes" before copying the settings
- **THEN** the server SHALL start in read-only mode

### Requirement: Headless Mode

The application SHALL provide the server as `lumenark mcp`, also for a specified
catalog, without desktop UI. Releases SHALL NOT contain a separate program or
package for it. It uses stdio and one synchronized
catalog/library/preset owner. It SHALL hold advisory identity/path locks for
those files before catalog opening and until shutdown. Existing-file identity
locks SHALL unify symlink and hard-link aliases. Locks coordinate MCP
servers only, not the desktop application, which can use the catalog at the same
time. Network transport remains follow-up work.

#### Scenario: Headless server
- **WHEN** a user runs `lumenark mcp --catalog /path/to/catalog.lumcat`
- **THEN** the MCP server SHALL start without launching any UI
- **THEN** the library, develop, resource, prompt, audit, and settings
  operations SHALL be available over `rmcp` stdio

#### Scenario: Release
- **WHEN** a release is built
- **THEN** it SHALL contain packages of the application only, and no packages of `lumenark-mcp`

#### Scenario: Reject a second headless owner
- **WHEN** a second headless server tries to open the same catalog or configuration files
- **THEN** the second server SHALL fail before catalog migration or serving requests
- **THEN** the first server SHALL retain ownership until it exits

#### Scenario: Reject an aliased headless owner
- **WHEN** two servers use symlink, hard-link, or pathname aliases for the same existing files
- **THEN** canonical paths and platform file identities SHALL map them to one lock and the second SHALL fail
- **THEN** file-backed construction SHALL acquire ownership before migration

### Requirement: Simultaneous Use

The desktop application and one MCP server SHALL be able to use a catalog at the
same time, as separate processes, and either SHALL be able to start or end first.
Neither SHALL replace edits of a photo that it has not read.

#### Scenario: Changes by the user
- **WHEN** the user rates, edits, or imports photos, or saves a preset, while a server is running
- **THEN** the next request to the server SHALL use the new state

#### Scenario: Changes by an assistant
- **WHEN** an assistant changes photos while the application is open
- **THEN** the application SHALL show the changes and a message within a few seconds
- **THEN** new edits of the open photo SHALL be shown, and SHALL be a step that the user can undo

#### Scenario: Both edit a photo
- **WHEN** an assistant edits the open photo before edits of the user are saved
- **THEN** the edits of the user SHALL be saved and stay the current ones
- **THEN** those of the assistant SHALL stay in the history, and a message SHALL say so

#### Scenario: The user was faster
- **WHEN** the edits of a photo change between reading and saving them for an assistant
- **THEN** nothing SHALL be saved, and the assistant SHALL get an error that says why

#### Scenario: Restored backup
- **WHEN** the user restores a backup while a server is running
- **THEN** the next request SHALL use the restored catalog

### Requirement: Library Tools

The MCP server SHALL expose `library_search`, `library_get_image`,
`library_list_folders`, `library_create_folder`, `library_add_tags`,
`library_set_rating`, `library_set_label`, and `library_flag`.
`library_search` SHALL support text, rating, keywords/placement, labels, flags,
date range, camera, and lens filters. `library_search` and `library_get_image`
SHALL return nullable persisted camera maker/model/lens metadata. Search results
SHALL follow the Camera Metadata, Library Search Filtering, and Search
Thumbnails requirements.

#### Scenario: Search via MCP
- **WHEN** an MCP client calls `library_search` with query "sunset rating>=4"
- **THEN** the server SHALL return matching image IDs, requested inline thumbnails, and summary metadata
- **THEN** camera metadata SHALL distinguish unread records from read records with missing values

#### Scenario: Read camera metadata for one image
- **WHEN** an MCP client calls `library_get_image` for a catalog image
- **THEN** the result SHALL include its persisted camera object or null when the file has not been read
- **THEN** a read object with no stored lens SHALL contain `lens: null` rather than making the whole camera value null

#### Scenario: Write library metadata via MCP
- **WHEN** an MCP client sets a rating, label, flag, or keywords on valid image IDs
- **THEN** the server SHALL update the catalog and its in-memory library through
  the application service
- **THEN** the server SHALL record the write attempt and outcome in the audit log
- **THEN** the audit detail SHALL include bounded operation parameters and created IDs

#### Scenario: Reject ambiguous batch input
- **WHEN** a write contains duplicate image IDs or an empty label instead of explicit `none`
- **THEN** the server SHALL reject the call before mutation
- **THEN** the rejection SHALL be audited without inflating the affected count

#### Scenario: Reject an unknown smart-rule field
- **WHEN** a nested smart-rule field is misspelled or a nesting rule is invalid
- **THEN** the call SHALL return `invalid_params` with audit outcome `rejected`
- **THEN** no match-all folder or other mutation SHALL be created

### Requirement: Develop Tools

The MCP server SHALL expose `develop_get_edit_graph`,
`develop_apply_preset`, `develop_create_layer`, `develop_set_layer_param`, and
`develop_export_render`. Every successful edit SHALL be saved as at most one
new edit-history step. Before history, the MCP-editable graph subset SHALL pass
shared validation. Unknown JSON fields SHALL be rejected rather than ignored.
Preview rendering SHALL follow the Preview Rendering requirement.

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

### Requirement: Export Tools

The MCP server SHALL expose export operations:

- `export_images` — export images with a named preset or explicit settings
- `export_status` — check the status of an export job

#### Scenario: Export via MCP
- **WHEN** an MCP client calls `export_images` with image IDs and preset
  "Web Gallery"
- **THEN** a background export job SHALL be queued
- **THEN** the tool SHALL return a job ID for status polling

### Requirement: AI Tools

The MCP server SHALL offer the AI features that the application has, and only those:

- `ai_denoise` — remove noise with the built-in network
- `ai_enlarge` — enlarge the result of all edits with the built-in network
- `ai_sharpen` — sharpen the photo or what a layer selects with the built-in network
- `ai_mask_sky` — add a layer for the sky
- `ai_mask_subject` — add a layer for what stands out in a box
- `ai_mask_people` — add a layer for parts of people
- `ai_auto_tag` — suggest keywords, and add them if the client asks for it

Features that need a provider SHALL use the one that the user chose in the application. Results that change a photo SHALL
be edits that can be undone, with one history step for each call and photo.

#### Scenario: Mask of the sky
- **WHEN** an MCP client calls `ai_mask_sky` for a photo with a sky
- **THEN** the photo SHALL get a layer that only changes the sky, and the result SHALL have the ID of the layer
- **THEN** other requests SHALL be possible during the search

#### Scenario: Nothing is found
- **WHEN** there is no sky, subject, or person in the photo
- **THEN** the tool SHALL return an error with `data.kind` = `nothing_found`, and the edits SHALL stay the same

#### Scenario: The photo changes during the search
- **WHEN** the lens correction, repairs, or rotation change before the mask is found
- **THEN** no layer SHALL be added, because the mask would not fit

#### Scenario: Keywords
- **WHEN** an MCP client calls `ai_auto_tag` without `apply`
- **THEN** the result SHALL have the keywords for each photo, and the catalog SHALL stay the same except for the audit log
- **THEN** the call SHALL be in the audit log before the first photo is sent

#### Scenario: Sharpen a layer
- **WHEN** an MCP client calls `ai_sharpen` with the ID of an adjustment layer
- **THEN** only this layer SHALL change, and a call with several photos SHALL fail, because a layer belongs to one

### Requirement: Permission for Assistants to Send Photos

The server SHALL send a photo to another computer only if the user allowed this provider for their own requests and also
for assistants. The second permission SHALL be off at first, SHALL count for one server address, and SHALL NOT be
changeable through MCP. Settings profiles SHALL NOT contain it.

#### Scenario: Only the user's own requests are allowed
- **WHEN** an MCP client calls `ai_auto_tag`, and the provider is on another computer that is not allowed for assistants
- **THEN** no photo SHALL be sent
- **THEN** the error SHALL name the server and where the user can allow it

### Requirement: Import Tools

The MCP server SHALL expose import operations:

- `import_folder` — import a folder into the catalog
- `import_stop` — stop an import that this server runs
- `import_status` — show the state of imports

Files SHALL stay where they are or be copied to the folder that the user chose for imports in the application. The server
SHALL NOT delete source files, and SHALL NOT write to a folder that the client names. It SHALL run one import at a time.

#### Scenario: State of an import
- **WHEN** an MCP client calls `import_status` with the `id` of an import
- **THEN** the server SHALL return its state, progress, and result, and a limited number of its photos

#### Scenario: Import a folder
- **WHEN** an MCP client calls `import_folder` with a folder that contains photos
- **THEN** the server SHALL return the ID of the import at once
- **THEN** the photos SHALL be imported by the same workflow as in the desktop application
- **THEN** `import_status` SHALL show this import

#### Scenario: The user has source files deleted
- **WHEN** the application is set to delete source files after an import, and an MCP client imports a folder
- **THEN** the source files SHALL stay

#### Scenario: The client disconnects
- **WHEN** the server ends during an import
- **THEN** the import SHALL be interrupted, imported photos SHALL stay, and the application SHALL be able to continue it

### Requirement: MCP Resources

The MCP server SHALL expose `lumenark://catalog/schema`,
`lumenark://image/{id}/edit-graph`, `lumenark://image/{id}/thumbnail`, and
`lumenark://presets`. The schema resource SHALL describe the actual migrated
database. The thumbnail SHALL follow the Preview Rendering requirement.

#### Scenario: Read edit graph resource
- **WHEN** an MCP client reads `lumenark://image/{id}/edit-graph` for a valid ID
- **THEN** the server SHALL return the same current edit graph JSON exposed by
  `develop_get_edit_graph`

#### Scenario: Read an unknown edit graph resource
- **WHEN** the URI contains a well-formed UUID that is not in the catalog
- **THEN** the server SHALL return `resource_not_found`
- **THEN** a malformed UUID SHALL remain `invalid_params`

### Requirement: MCP Prompts

The MCP server SHALL provide `cull-shoot`, `export-web-gallery`, and
`batch-retouch` prompt templates. Their text SHALL identify any workflow steps
that need tools which do not exist yet instead of claiming that they do. Required
prompt arguments SHALL be present as non-empty strings; other supplied argument
values SHALL also be strings.

#### Scenario: List prompts
- **WHEN** an MCP client requests the prompt list
- **THEN** all three prompt names SHALL be returned

### Requirement: Authentication and Safety

The MCP server SHALL support an optional authentication token for HTTP
transports, and the audit log SHALL be visible in the application. Every write
call whose DTO reaches a tool handler SHALL enter a
persistent audit boundary before handler validation or mutation, recording
transport, actor, tool, bounded targets, and outcome. `rmcp` rejections before
the handler are outside this guarantee. Destructive operations (delete,
overwrite originals) SHALL NOT be exposed. Edit history SHALL NOT replace this
audit log.

#### Scenario: Reject destructive tool
- **WHEN** an MCP client attempts to call a tool that would delete original
  files
- **THEN** the tool SHALL NOT exist in the tool list
- **THEN** no destructive file operation SHALL be possible via MCP

#### Scenario: Reject write in read-only mode
- **WHEN** a client attempts a write while headless read-only mode is enabled
- **THEN** the operation SHALL be rejected before mutation
- **THEN** the rejection SHALL be recorded in the audit log
- **THEN** an audit-finalization failure SHALL still return structured clean status and state that no mutation occurred

### Requirement: Operator Confirmation for Remote Writes

When the MCP server is exposed over a network transport (not stdio), write
operations SHALL require either an authentication token or explicit user
confirmation in the desktop UI.

#### Scenario: Network write without token
- **WHEN** an unauthenticated network client attempts a write operation
- **THEN** the operation SHALL be rejected with an authentication error

### Requirement: Commit Integrity

Every operation SHALL track clean, committed, or unknown commit status. An
uncertain service outcome SHALL trigger library reconciliation; failed
reconciliation SHALL block further state access until restart. Post-commit and
audit-finalization errors SHALL include status and available partial results,
and SHALL NOT advise blindly repeating a mutation.

#### Scenario: Fail after a possible commit
- **WHEN** a service or a later step fails after a possible mutation
- **THEN** the client SHALL receive committed or unknown status, not a clean failure
- **THEN** the library SHALL be reloaded or the server SHALL require restart

#### Scenario: Defer a batch item error without hiding it
- **WHEN** one batch item fails after a possible mutation and other items have results
- **THEN** the response SHALL be an error with committed or unknown structured status
- **THEN** the error data SHALL contain every per-item result and the audit detail SHALL record the deferred error
- **THEN** status, deferred-error, and reconciliation detail SHALL have independent bounded budgets

#### Scenario: Fail to finalize a no-op audit
- **WHEN** an identical edit, metadata value, or repeated session setting causes no state mutation and audit finalization fails
- **THEN** the error SHALL report clean status and SHALL NOT claim that the operation committed

### Requirement: Audit Integrity

Audit target and detail metadata SHALL be bounded, with details limited to
4,096 Unicode characters, and each record SHALL be finished at most once. If
finalization fails after commit, the client SHALL receive a distinct
do-not-retry-mutation error; the pending outcome SHALL be retried before the
next write or audit listing.

#### Scenario: Finalize an audit record twice
- **WHEN** a caller attempts to finish an already finished audit record
- **THEN** the catalog SHALL reject the second finish
- **THEN** the original outcome, timestamp, and detail SHALL remain unchanged

#### Scenario: Audit finalization fails after commit
- **WHEN** a mutation commits but its audit outcome cannot be persisted
- **THEN** the client SHALL be told that the operation committed and must not be retried
- **THEN** a later write or audit listing SHALL retry finalization before new work

#### Scenario: Bound oversized operation fields
- **WHEN** raw tags, preset names, values, or ID collections exceed their audit-field budgets
- **THEN** each variable field SHALL be bounded independently with an explicit truncation marker
- **THEN** required counts, the created-ID field, commit status, deferred errors, and reconciliation warnings SHALL remain within the 4,096-character detail

#### Scenario: Recover an ambiguous audit finalization
- **WHEN** an audit update may have committed before an I/O error was reported
- **THEN** retry SHALL clear the pending entry only if the finished outcome and bounded detail exactly match
- **THEN** a mismatched finished record SHALL remain blocked and SHALL NOT be overwritten

#### Scenario: Restart with an unfinished audit
- **WHEN** a previous process left an audit row `started`
- **THEN** startup SHALL finish it once as `unknown` with do-not-retry-blindly detail
- **THEN** bounding SHALL preserve the recovery warning and the 4,096-character limit
- **THEN** neither success nor failure SHALL be inferred automatically

### Requirement: Headless Settings API

The headless server SHALL expose `settings_list`, `settings_get`, and
`settings_set` for allowlisted MCP settings. Paths, transport, and file-backed
policy SHALL be operator-controlled. Clients SHALL only tighten read-only mode
for the current session; they SHALL NOT disable or persist it. `audit_limit`
SHALL be an operator default page size, not a visibility cap. Settings SHALL
report their source, and file replacement SHALL be atomic and preserve the old
file on failure.

#### Scenario: Client attempts to disable read-only mode
- **WHEN** a client calls `settings_set` to disable an enabled read-only mode
- **THEN** the server SHALL reject the change without modifying settings

#### Scenario: Tighten session policy without persistent side effects
- **WHEN** a client enables read-only mode through `settings_set`
- **THEN** later writes SHALL be rejected after the settings call returns
- **THEN** the operator's settings file SHALL remain unchanged
- **THEN** a concurrent write SHALL either finish before the settings call or observe the new policy

#### Scenario: Report actual setting provenance
- **WHEN** a settings file is missing or contains only some keys, or CLI/session overrides apply
- **THEN** each value SHALL report `default`, `file`, `startup-override`, or `session` accurately
- **THEN** `persisted` SHALL be true only for values actually read from the file

### Requirement: MCP Audit Listing

The headless server SHALL expose `mcp_audit_list` as a read-only operation
returning the most recent audit records up to a bounded limit. Each request
SHALL choose its own page size up to 10,000, independently of the operator's
default, so client settings cannot persistently hide earlier records.

#### Scenario: Inspect write audit
- **WHEN** an MCP client calls `mcp_audit_list` after a write
- **THEN** the response SHALL include the tool, target IDs, and outcome of that
  write attempt

### Requirement: Preview Rendering

The MCP server SHALL return native MCP image content from `develop_export_render` and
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

### Requirement: Camera Metadata Persistence

The catalog SHALL persist optional camera maker, model, and lens as nullable
JSON through an append-only migration. Null SHALL mean unread; an object SHALL
mean extraction was attempted and MAY contain null fields. Import,
matching-hash open, and replacement workflows SHALL populate it using the
existing EXIF `Shot` parser for every virtual copy of the path.

#### Scenario: Import and replace camera metadata
- **WHEN** a new photo is imported or an existing photo's file is replaced
- **THEN** the catalog SHALL store the detected camera maker, model, and lens for every virtual copy of that path
- **THEN** a successful metadata read with no lens SHALL store an object whose lens is null

#### Scenario: Refresh a legacy photo when opened
- **WHEN** an existing catalog photo with unread camera metadata is opened and its stored hash matches the loaded file
- **THEN** the application SHALL persist the camera metadata read from that file
- **THEN** the original file SHALL remain unchanged

#### Scenario: Do not mix changed-file metadata with an old hash
- **WHEN** an opened file's hash differs from the stored hash
- **THEN** the previous or unread camera value SHALL be preserved until explicit replacement
- **THEN** newly read camera metadata SHALL NOT be associated with the old hash

#### Scenario: Preserve unread legacy records during search
- **WHEN** the catalog is migrated or `library_search` encounters a legacy row with null camera metadata
- **THEN** the row SHALL remain unread unless a matching-hash open or replacement workflow reads it
- **THEN** MCP startup and search SHALL NOT decode photos or backfill the catalog to imitate camera/lens metadata

### Requirement: Library Search Filtering

`PhotoFilter` and `library_search` SHALL support case-insensitive camera and
lens substring filters. Camera SHALL match maker or model; lens SHALL match lens
name. Structured values SHALL support multiword input and override single-token
`camera:`/`camera=`/`lens:`/`lens=` query terms. Empty values SHALL be rejected.
Unread or missing fields SHALL NOT meet an active condition.

#### Scenario: Filter by camera and lens
- **WHEN** a client supplies structured camera/lens values or single-token camera/lens query terms
- **THEN** matching SHALL be case-insensitive and use camera maker/model or lens substrings respectively
- **THEN** multiword structured values SHALL match within the corresponding stored field

#### Scenario: Combine camera filters with AND/OR matching
- **WHEN** camera/lens conditions are combined with other active filters using AND or OR mode
- **THEN** AND mode SHALL require every active condition and OR mode SHALL require any active condition
- **THEN** place membership SHALL remain mandatory in both modes
- **THEN** an unread camera/lens value SHALL NOT prevent another active OR condition from matching

#### Scenario: Reject an empty camera filter
- **WHEN** a structured or query camera/lens value is empty or whitespace
- **THEN** the server SHALL return `invalid_params` and SHALL NOT silently ignore the condition

### Requirement: Search Thumbnails

`library_search` SHALL accept a thumbnail count from 0–20, default 12, and
select the first requested items on the returned page. Each SHALL be a strict,
source-verified, non-upscaled 8-bit sRGB JPEG with longest side at most 384,
quality 85, at most 64 KiB, standard base64 without a prefix, and `image/jpeg`
MIME type.

#### Scenario: Return bounded inline thumbnails
- **WHEN** a client calls `library_search` with the default or an explicit valid thumbnail count
- **THEN** each selected successful summary SHALL contain its JPEG base64, MIME type, and actual dimensions
- **THEN** the response SHALL report the effective thumbnail limit and successful thumbnail count
- **THEN** the encoded header SHALL be inspected inside the shared blocking render permit to verify actual JPEG format and dimensions without a full pixel decode before base64 encoding
- **THEN** encoded, base64, and complete-frame limits SHALL be enforced before returning the response

#### Scenario: Disable or bound thumbnail rendering
- **WHEN** the thumbnail count is zero, greater than 20, or otherwise invalid
- **THEN** zero SHALL return summaries without rendering or thumbnail payloads
- **THEN** a numeric value outside 0–20, including a negative or overflowing integer, SHALL return `invalid_params`, and a wrong JSON type SHALL be rejected as a tool parameter error
- **THEN** a fractional lexeme, including one rounded to an integer by `f64`, SHALL be rejected as a tool parameter error
- **THEN** the published schema SHALL declare an integer with minimum 0, maximum 20, and default 12

#### Scenario: Isolate a thumbnail failure
- **WHEN** a selected source is missing/changed or its strict render/encode fails
- **THEN** the affected summary SHALL contain null thumbnail and a bounded structured `thumbnail_error`
- **THEN** unrelated search summaries SHALL still be returned
- **THEN** a catalog snapshot failure SHALL remain a request-level error

### Requirement: Search Response Limits

Search responses SHALL report the effective thumbnail limit and successful
count. Complete JSON-RPC frames SHALL use the 8 MiB tool budget for typed and
raw custom requests. Per-item rendering failures SHALL be isolated; catalog
failures SHALL remain request-level errors.

#### Scenario: Enforce the aggregate search frame budget
- **WHEN** a typed or raw custom `library_search` response exceeds 8 MiB including its request ID and newline
- **THEN** the transport SHALL replace it with a bounded `response_too_large` error when that error can echo the ID within budget
- **THEN** the transport SHALL close rather than emit an oversized original or unechoable replacement

### Requirement: Search Read Safety

Search thumbnail rendering SHALL snapshot only the returned page's selected
jobs under the catalog state lock, release that lock before blocking work, and
render items sequentially through the existing single-render permit and lazy
headless GPU renderer with CPU fallback. Search SHALL NOT use the desktop disk
thumbnail cache and SHALL NOT write the catalog, history, settings, originals,
exports, caches, or audit log, including in read-only mode.

#### Scenario: Render search thumbnails without persistent writes
- **WHEN** a client searches with thumbnails while read-only mode is enabled
- **THEN** successful thumbnails SHALL follow the same strict rendering rules as writable mode
- **THEN** catalog and original bytes, history, settings, export/cache files, and audit entries SHALL remain unchanged

#### Scenario: Do not hold the catalog lock during search rendering
- **WHEN** a selected search thumbnail is waiting for or performing blocking rendering
- **THEN** another request SHALL be able to read or write catalog state
- **THEN** the search SHALL use only its owned image/graph snapshots
- **THEN** encoded-header validation SHALL run in that same blocking worker and render permit, not as a second decode on an async worker

### Requirement: Import Status Is Read-Only

`import_status` SHALL show the state, progress, and result of the imports that the application and
the server have recorded. It SHALL NOT start, continue, stop, or change an import.

#### Scenario: Import is running in the application
- **WHEN** an MCP client calls `import_status` during an import
- **THEN** the result SHALL have the number of handled files and of all files

#### Scenario: Failed files
- **WHEN** an MCP client calls `import_status` with the ID of an import
- **THEN** the result SHALL list the failed files with their reasons, limited to a fixed number

### Requirement: Custom Metadata Tools

The MCP server SHALL expose custom-field definitions and variant-scoped values using stable field
UUIDs. Reads SHALL distinguish unknown values (`null`) from intentionally cleared empty strings.
Writes SHALL validate each item, apply the valid subset atomically for one variant, return
before/after changes and per-item failures, and record success, partial, or error audit outcomes.
Audit details SHALL NOT contain custom value text.

#### Scenario: Read definitions and values
- **WHEN** a client lists custom fields or gets custom metadata for an image variant
- **THEN** the response SHALL include stable field IDs, names, namespaces, types, scopes, and that
  variant's values
- **THEN** another variant's values SHALL NOT be substituted

#### Scenario: Batch write with partial failure
- **WHEN** a client sets between 1 and 100 explicit JSON string-or-null values and some field IDs
  or values are invalid
- **THEN** the valid subset SHALL be applied atomically and each invalid item SHALL be returned
- **THEN** a mixed result SHALL be audited as partial without logging custom value text
- **THEN** a valid no-op SHALL count as accepted when determining partial versus error outcomes
- **WHEN** a value is null
- **THEN** the present catalog value SHALL be cleared rather than treated as a missing request field

### Requirement: Changes by Assistants in the Application

The application SHALL have a window with the entries of the audit log, the latest first, up to a fixed number. It SHALL
only read the log. Users SHALL NOT be able to change or delete entries there.

#### Scenario: Read the log
- **WHEN** the user opens the window
- **THEN** each entry SHALL show its time, what the assistant did with the new value, and the number of photos
- **THEN** an entry that failed, was refused, worked only in part, or was interrupted SHALL say so
- **THEN** the tool and the complete detail SHALL be available for each entry

#### Scenario: Changes while the window is open
- **WHEN** an assistant changes something while the window is open
- **THEN** the entry SHALL appear without opening the window again

#### Scenario: Show the photos
- **WHEN** the user asks for the photos of an entry
- **THEN** the Library SHALL show all photos and select those of the entry
- **WHEN** the library has none of these photos any more
- **THEN** the application SHALL say so instead

### Requirement: Imports into Projects with a Folder

`import_folder` SHALL use the folder on disk of a project in the same way as the application suggests it. The server SHALL
show clients whether a project has a folder on disk, and SHALL NOT let them set, change, or remove it.

#### Scenario: Import into a project
- **WHEN** an MCP client imports a folder into a project with a folder on disk, and does not say whether to copy the files
- **THEN** the photos SHALL be copied to the folder for originals of the project, and the source files SHALL stay

#### Scenario: Leave the files where they are
- **WHEN** the client asks for an import without copying
- **THEN** the files SHALL be added to the project from where they are

#### Scenario: Project folder is missing
- **WHEN** the folder of the project is not there
- **THEN** the tool SHALL return an error that names the project, and SHALL NOT write any file

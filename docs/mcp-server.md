# MCP server guide

Lumenark's Model Context Protocol (MCP) frontend uses [`rmcp`](decisions/009-rmcp-for-mcp-server.md)
(the official Rust MCP SDK). The headless Phase 2 through Phase 4 changes provide
a stdio server for local automation, including strict rendered previews,
thumbnail resources, persisted camera/lens filters, and inline search thumbnails.
Their exact scope and follow-up phases are recorded in
[`openspec/changes/archive/2026-12-25-mcp-server-phase2/`](../openspec/changes/archive/2026-12-25-mcp-server-phase2/),
[`openspec/changes/archive/2026-12-25-mcp-server-phase3/`](../openspec/changes/archive/2026-12-25-mcp-server-phase3/), and
[`openspec/changes/archive/2026-12-25-mcp-server-phase4/`](../openspec/changes/archive/2026-12-25-mcp-server-phase4/);
the current project status is in [`docs/roadmap.md`](roadmap.md).

## Connect an assistant

**Settings > AI > Assistants** in the app shows what to add to the settings of an assistant, with the right path:

```json
{ "mcpServers": { "lumenark": { "command": "/path/to/lumenark", "args": ["mcp"] } } }
```

`lumenark mcp` is the server. It opens no window and uses the catalog of the app, which must have been started once.
It also works on computers without a screen, with `--catalog <path>` for another catalog. Releases have no separate package for it
([ADR-062](decisions/062-releases-contain-the-mcp-server-only-in-the-app.md)). The program `lumenark-mcp` is the same server for development
and tests:

```bash
cargo run -p lumenark-app -- mcp
cargo run -p lumenark-mcp -- --catalog /path/to/catalog.lumcat
```

These are development builds, so the first one uses the catalog of `cargo run -p lumenark-app` and not
that of an installed app.

Stdout carries MCP messages; logs go to stderr. Set `RUST_LOG=debug` for more logs.

## Use the app at the same time

The app and one server can use a catalog at the same time, and either can start or end first
([ADR-055](decisions/055-the-app-and-the-mcp-server-share-the-catalog.md)):

- The server sees ratings, edits, new photos, and presets of the app with the next request
- The app shows changes by an assistant after about a second, also for the open photo, where they can be undone
- If both edit a photo at the same time, the edits of the user are the current ones, and those of the assistant stay in the history. If
  the user was faster, the assistant gets the error "The photo was edited somewhere else at the same time" and can try again
- After a restored backup, the server uses the restored catalog
- If the catalog is from an older version, the server backs it up in the `backups` folder next to it before it changes
  the format, also if only the format of saved edits is newer, and does not start if that fails

Before opening or migrating the catalog, the process canonicalizes
existing paths (or canonical parents plus filenames for new files) and acquires
advisory locks for the catalog and configured settings/preset files. Existing
files use platform-identity lock files in Lumenark's user cache, so both symlink
and hard-link aliases converge on one lock. New files use normalized `.lock`
path sidecars. The same normalized paths are used for I/O. Locks are held until
shutdown, and a second MCP server using those files is refused. The locks only
coordinate MCP servers, not the app.

| Option | Meaning |
|---|---|
| `--catalog <path>` | Catalog to open; defaults to the one of the app for `lumenark mcp`, required for `lumenark-mcp` |
| `--settings <path>` | Headless MCP settings JSON; defaults to `mcp-settings.json` in Lumenark's user configuration directory |
| `--develop-presets <path>` | Develop preset JSON; defaults to the desktop's `presets.json` |
| `--export-presets <path>` | Export preset JSON; defaults to the desktop's `export-presets.json` |
| `--read-only` | Reject catalog and develop writes, including changes requested by a client; side-effect-free search and preview rendering remain available |
| `-h`, `--help` | Print usage |

The settings file is strict JSON. A damaged file or an out-of-range value stops
startup instead of silently enabling writes. If no settings file exists, local
stdio writes are allowed and the default audit page size is 1,000. Use
`--read-only` or `{"read_only": true}` when writes are not wanted. The file is
operator-controlled: edit it while the server is stopped, not through MCP.
Configuration writers use a synced temporary sibling and atomic replacement so
a failed save preserves the old file. CLI `--read-only` is an effective startup
override and is never folded into the file-backed value. Preset files are also
loaded strictly for MCP: I/O/JSON damage, unknown nested fields, and empty or
duplicate names stop startup instead of silently dropping presets. The
desktop's separate lenient preset loader is unchanged.

## Tools

### Library

| Tool | Operation |
|---|---|
| `library_search` | Search with text, supported query terms, structured rating/label/flag/date/camera/lens filters, folder/keyword placement, OR matching, a bounded result limit, and optional inline JPEG thumbnails |
| `library_get_image` | Read file metadata, persisted camera/lens metadata, keywords, custom values, capture time, variant, and layer/repair counts |
| `library_list_custom_fields` | List custom-field definitions with stable UUIDs, names, namespaces, types, and scopes |
| `library_get_custom_metadata` | Read custom definitions and values for one image variant; `null` is unknown and `""` is intentionally cleared |
| `library_set_custom_metadata` | Set 1–100 string-or-null values for one variant; returns before/after changes and per-item failures |
| `library_list_folders` | List virtual folders, smart folders, projects, rules, and photo counts |
| `library_list_keywords` | List the hierarchical keyword tree and photo counts |
| `library_create_folder` | Create a regular virtual folder or a top-level smart folder |
| `library_add_tags` | Add hierarchical keyword paths to a bounded batch of images; returns per-tag results |
| `library_set_rating` | Set ratings from 0 through 5 |
| `library_set_label` | Set a color label, or pass `none` to clear it |
| `library_flag` | Set `pick`, `reject`, or `none` |

Batch calls accept at most 200 unique image IDs; duplicates are rejected rather
than counted twice. Batch results are not transactional across images or tags;
inspect each returned result. Unknown IDs and invalid values are rejected before
the requested mutation. A batch item error after a possible mutation is deferred
until the batch response is complete: the call then returns an error with its
commit status and all per-item results as structured data, never an ordinary
success that hides the uncertainty. An empty label is invalid; use the explicit string
`none` to clear it. Smart-rule JSON is checked recursively for unknown fields,
and invalid smart-folder nesting returns `invalid_params` with audit outcome
`rejected`. Tag results and audit details include newly created keyword IDs.

Custom metadata updates reference stable field UUIDs, never mutable names. Each
call targets one variant and accepts 1–100 explicit JSON string-or-null values.
The valid subset is applied atomically; invalid items are returned separately,
and mixed results are audited as partial. Audit details contain counts and field
IDs, not custom value text.

#### Camera/lens filters and inline search thumbnails

New bulk imports, new single-photo imports, photo opens with a matching stored
hash, and file replacement persist the camera maker, model, and lens read
through the existing EXIF `Shot` parser. The value is stored for every virtual copy of the path. In JSON results,
`camera: null` means the file has not been read for this metadata; a camera
object means extraction was attempted and can still have `maker`, `model`, or
`lens` set to null. Legacy rows therefore remain distinguishable from photos
whose files simply contain no lens.

**Legacy rows are not automatically backfilled.** They gain camera metadata
when opened with a matching stored hash or explicitly replaced. If the file
hash differs, the previous/unread camera value is preserved so new metadata is
never paired with an old hash; explicit replacement is required. MCP startup
and `library_search` never decode a library merely to imitate missing values,
and search performs no catalog writes.

Plain words in `query` also find the camera maker, the model, and the lens.
Camera and lens filters use case-insensitive substring matching. Camera matches
maker or model; lens matches the lens name. Structured `camera` and `lens`
request fields support multiword values and override query terms. Query terms
`camera:Canon`, `camera=Canon`, `lens:50mm`, and `lens=50mm` accept one
non-whitespace token. Empty values are rejected. Unread records and read records
missing the requested field do not meet that active condition. AND mode requires
all active conditions; OR mode requires any, so another condition can still match
a legacy photo. Folder/keyword placement remains mandatory in both modes.

The optional `thumbnails` request field defaults to 12 and accepts 0–20; zero
disables rendering, numeric values outside the range (including negative and
overflowing integers) return `invalid_params`, and wrong JSON types are rejected
as tool parameter errors. Fractional lexemes are rejected exactly, including
when `f64` would round them to an integer. The published schema declares an
integer with minimum 0, maximum 20, and default 12. The first requested items on
the returned page are selected in existing result order. Each successful
summary has a `thumbnail` object containing standard base64 `data` without a
`data:` prefix, `mime_type: "image/jpeg"`, and actual `width`/`height`. The JPEG
uses the stored edit graph, strict source hash/dimension checks, no upscaling,
a longest side of at most 384, quality 85, default metadata, and at most 64 KiB
of encoded bytes. Before base64 encoding, `PreviewJob` inspects the encoded
header inside the shared blocking render permit to verify actual format and
dimensions without a full pixel decode or a second decode on an async worker.
The response also reports `thumbnail_limit` and the successful
`thumbnails_returned` count.

For an unselected item, `thumbnail` and `thumbnail_error` are both null. A
selected source/render/encoding failure leaves `thumbnail` null and adds a
bounded `thumbnail_error` with `kind` and `message`; unrelated summaries are
still returned. Catalog snapshot failures remain request-level errors. Rendering
uses an owned snapshot after releasing the catalog state lock, the existing
lazy headless GPU renderer with CPU fallback, and the shared single-render
permit. It does not use or write the desktop thumbnail cache.

The complete search response has an 8 MiB JSON-RPC frame budget for typed and
raw custom requests. The transport measures the actual serialized frame,
including its request ID and newline and both rmcp's `structuredContent` and
serialized text copy. Oversized frames receive the bounded `response_too_large`
behavior instead of truncated JSON or base64. Search thumbnails remain available
in read-only mode and do not write the catalog, history, settings, originals,
exports, caches, or audit log.

### Develop

| Tool | Operation |
|---|---|
| `develop_get_edit_graph` | Return the complete current, versioned edit graph as JSON |
| `develop_apply_preset` | Apply a named preset from the configured develop preset store; returns per-image results |
| `develop_create_layer` | Add an adjustment layer with optional validated non-AI mask, opacity, visibility, and blend mode |
| `develop_set_layer_param` | Change `name`, `enabled`, `opacity`, `blend_mode`, or `adjustments`; adjustments accepts a recursive JSON merge patch |
| `develop_export_render` | Strictly render the stored edit graph and return a native JPEG or PNG MCP image block without writing an export or cache file |

Every changed graph is saved through the service layer's edit-history path, not
through a raw graph overwrite. Before history, the MCP-editable graph subset is
validated: all adjustment ranges, curve point ordering and spacing, layer
opacity, nested groups, normalized mask geometry, and creative-look amounts and
nested adjustments. Table-based looks are rejected for headless writes in this
phase. Repairs, lens, geometry, profiles, and plugin effects are preserved but
not claimed to be validated here. Presets use the same validator. Unknown JSON
fields are rejected recursively instead of being silently ignored. History is initialized only
after validation, using the original graph as entry 0, so a rejected first edit
creates no history. Layer creation returns its ID directly from the service. A successful call adds at most one history step; applying an
identical value adds none. Service outcomes distinguish graph changes from any
catalog write: an identical graph with existing history is a clean no-op, while
initializing a missing history baseline still counts as a catalog change. Plugin parameter writes and AI/subject-mask creation
need additional runtime context and are rejected rather than accepted with
unverifiable values. The [AI tools](#ai) find such masks themselves.

#### Rendered previews

`develop_export_render` accepts exactly one of `id` or `image_id`, plus optional
`max_edge`, `format`, and `quality`. The longest output side defaults to 1,024
and accepts 1–2,048; `format` is `jpeg`, `jpg`, or `png` (default `jpeg`); JPEG
quality defaults to 85 and accepts 1–100. Numbers use JSON Schema integer
semantics: zero-fraction forms such as `1024.0` and `1e3` are accepted, while
fractional values are rejected. A line codec evaluates the original JSON lexemes
before rmcp creates `Value`, validating exact integers and replacing invalid
values with same-or-shorter invalid literals, without an `f64` rounding step or
any increase in line length. A bounded span lexer handles nested metadata, and
recognized input that cannot be validated fails closed without dispatch. Invalid values are rejected rather than clamped,
and `quality` is rejected for PNG. The published schema states these ranges,
non-null types, the format enum, the ID alias rule, and the PNG/quality
condition. Within the arguments object, wrong JSON types, explicit nulls,
negative, fractional, or overflowing numbers, both ID aliases, and unknown fields
receive bounded structured errors rather than generic extractor errors.
Repeated keys within one object are not accepted input: `serde_json` resolves
them last-value-wins, so clients must not emit them. Protocol-invalid envelopes
rejected by rmcp before a tool call are outside this tool-argument contract.
The result is a native MCP image block containing standard base64, without a
`data:` prefix, and the declared `image/jpeg` or `image/png` MIME type.

Rendering uses the stored edit graph and a bounded view, preserves aspect ratio,
and never upscales. Unsupported edits, profiles, looks, repairs, or plugin
effects fail the render instead of being silently omitted; every requested
repair must produce renderable patches, and duplicate repairs keep their exact
order on CPU and GPU. Strict patch reuse is keyed by the complete ordered repair
stack, so identical repeated renders reuse patches while any reorder or
multiplicity change recomputes their context. RAW decoding never substitutes an
embedded preview for
unsupported sensor data. A look-less RAW is rejected for Standard, Neutral,
Flat, Embedded, and file profiles; only Linear can use the equivalent default
development. Desktop decoding remains lenient. Strict mode does not disable the
RAW decoder's corruption recovery, and RAW classification is extension-based.
Output is 8-bit sRGB with default metadata; catalog, EXIF, and XMP metadata are
not copied into the response. PNG preserves straight alpha, while JPEG drops
alpha using the existing encoder behavior.

The source must have a nonempty stored BLAKE3 hash that still matches the file.
Nonzero stored dimensions must also match the decoded image. A missing,
changed, or unverifiable source returns a structured error and no image. The
server snapshots the image and graph under the catalog state lock, releases
that lock, and performs decode/render/encode on a blocking worker. A lazy
headless GPU renderer is used when available, with CPU fallback. Only one tool,
thumbnail-resource, or search-thumbnail render can be active at a time; other
catalog requests can proceed while a render waits or runs.

Encoded tool responses are limited to 4 MiB and complete response frames to
8 MiB, including a 64 KiB metadata/error reserve. Base64 length and actual
output dimensions are checked before returning the payload. The stdio transport
also measures the exact serialized JSON-RPC response, including its request ID,
result or error, and newline. An oversized frame is replaced by a bounded
`response_too_large` error when that error can echo the request ID within
budget. Otherwise the server closes the connection without writing an invalid
or oversized frame. Reusing an ID while its previous request is pending or its
response is still being written, including after cancellation, also closes the
session rather than risking ambiguous responses or budget inheritance; an ID can
be reused only after its response flush completes. These limits do not cap full-source decode memory, and blocking
rendering is not cancellable once it starts.

Preview rendering is side-effect-free and remains available under
`--read-only`. It does not write the catalog, edit history, settings, original
images, export destinations, thumbnail caches, or audit log. It deliberately
does not enter the write-audit boundary because it is a read operation. Error
`data.kind` values are `invalid_image_id`, `invalid_resource_uri`,
`image_not_found`, `invalid_render_options`, `source_changed`, `render_failed`,
`render_join`, and `response_too_large`.

### AI

| Tool | Operation |
|---|---|
| `ai_denoise` | Set how much noise the built-in network removes, from 0 to 100 (default 85, 0 turns it off); returns per-image results |
| `ai_enlarge` | Enlarge the result of all edits 2 to 4 times in width and height with the built-in network (default 2, 1 turns it off); returns per-image results |
| `ai_sharpen` | Sharpen the whole photo, or only what an adjustment layer selects with `layer_id`, from 0 to 100 (default 100, 0 turns it off); returns per-image results |
| `ai_mask_sky` | Find the sky, and add a layer that only changes it |
| `ai_mask_subject` | The same for what stands out inside of a box |
| `ai_mask_people` | The same for `parts` of everyone in the photo, such as `face_skin`, `hair`, or `eyes` |
| `ai_auto_tag` | Suggest keywords for up to 20 photos with the provider that the user chose, and add them with `apply` |

All except `ai_auto_tag` run on this computer and need no setup. `ai_denoise` and `ai_sharpen` only store the amount. The networks run when a
photo is rendered or exported, so previews larger than thumbnails take longer then. `ai_enlarge` only stores the
factor, which exports and prints use. Previews do not show it.

The mask tools take an optional `layer` with a `name`, `adjustments`, `opacity`, and `blend_mode`, and return the ID of
the new layer. `adjustments` only needs the values that are not neutral, such as `{"light": {"exposure": -0.5}}`. The
box for a subject is `[[left, top], [right, bottom]]` in fractions from 0 to 1 of the photo as `develop_export_render`
shows it, with its crop and rotation. The search uses a copy of the photo and its edits, checks the hash of the file,
and does not block other requests. If the lens correction, repairs, or rotation change meanwhile, no layer is added. If
there is nothing to select, `data.kind` is `nothing_found`.

`ai_auto_tag` uses the provider from **Settings > AI** of the app. If it is on another computer, the user has to turn on
**Assistants may also send photos there** in addition to **Allow sending photos there**. No tool can do that. The provider gets
copies with at most 1,024 pixels and without metadata, one after the other. The result says which server got them. The call
is in the audit log before the first photo is sent. Without `apply`, only the audit log changes. Read-only mode refuses all of
these tools.

### Imports

| Tool | Operation |
|---|---|
| `import_folder` | Start to import a `folder` in the background, and return the ID of the import |
| `import_stop` | Stop an import that this server runs. Imported photos stay |
| `import_status` | Show the state, progress, and result of the imports of the app and this server on this computer, newest first. With an `id`, show one import with its first 200 photos and first 100 failed files |

`import_folder` leaves the files where they are. With `copy`, which memory cards need, it copies them to the folder that the
user chose in the import window of the app. If `library_folder_id` is in a project that has a folder on disk (`has_disk_folder` of
`library_list_folders`), it copies them to the folder of that project instead, unless `copy` is `false`. Files that are in it
already stay there. If the folder is missing, for example because its drive is not connected, nothing is
imported. Folders for exports of projects are left out, and returned as `left_out_folders`. A client cannot name another folder, and source files are never deleted, also if
the user has the app delete them. Optional are `include_subfolders` (default true), `library_folder_id`, and up to 50
`keywords`, where `Places/Italy` is a keyword inside of another. The texts for new photos and the choice for RAW and JPEG pairs come from
the settings of the app. Files that the library has already are skipped.

One import runs at a time. If the client disconnects, it is interrupted, and the app can continue it. The audit log
has a record for the start (`import_folder`) and one for the result (`import_finished`), after which the app shows the new photos.
`import_stop` also works in read-only mode.

`import_status` is read-only and not audited. `limit` is 1–50 and defaults to 10. An import whose application ended
is shown as `interrupted`.

### Audit and settings

| Tool | Operation |
|---|---|
| `mcp_audit_list` | Return recent write attempts, newest first, with tool, targets, and outcome |
| `settings_list` | List effective settings, mutability, persistence, and source (`default`, `file`, `session`, `startup-override`, `startup`, or `fixed`) |
| `settings_get` | Read one allowlisted setting |
| `settings_set` | Enable `read_only` for the current session only; all file-backed settings are operator-only |

The settings API is deliberately **not** a generic interface to the desktop's
`settings.json` or the headless policy file. Transport, catalog/preset paths,
the settings path, and file-backed policy are operator-controlled. A client may
enable read-only mode for its current session but cannot disable it or persist
it. `audit_limit` is only the operator-configured default page size; each
`mcp_audit_list` request independently chooses 1–10,000 records, so a client
cannot persistently hide older audits. Provenance is tracked per field: a
missing file or missing key reports `default`, a value actually read from disk
reports `file` and `persisted: true`, and CLI/session overrides report their own
source without being marked persisted.

Every write call whose DTO successfully reaches a handler enters the audit
boundary before handler validation or mutation. `rmcp` DTO deserialization and
unknown-field rejections happen before the handler and are **not** audited in
this phase. For audited calls, raw targets are bounded to 200 IDs and 128
characters per ID, and details to 4,096 characters. The catalog's `audit_log`
table stores transport (`stdio`), actor (`local`), tool, target IDs, timestamps,
bounded operation details, and one of these outcomes:

- `success` — the operation completed;
- `partial` — some batch items failed and others succeeded;
- `error` — the operation failed;
- `rejected` — validation or read-only policy rejected the attempt;
- `unknown` — a previous process stopped before the outcome could be recorded.

The initial `started` record is written before mutation. If it cannot be
written, the operation is blocked. Each record can be finished only once; a
second finish cannot replace its outcome, timestamp, or detail.

Operations track `clean`, `committed`, or `unknown` commit status. Deterministic
validation failures and true no-ops stay clean, even if their audit finalization
fails. A read-only rejection whose audit finalization fails likewise returns
structured `clean` status and explicitly says that no mutation occurred. Other
service errors conservatively become `unknown`: the server reloads the library,
and blocks further state access until restart if that reload fails. Post-commit
and audit-finalization errors include the status and any available partial result
as structured error data. A committed or unknown outcome always carries
do-not-retry/verify-first guidance, never advice to repeat the mutation blindly.
Pending audit finalization is retried before the next write or audit listing. If
an update may have committed before an I/O error, retry reads the row directly
and clears the pending entry only when its finished outcome and bounded detail
exactly match; a mismatch remains blocked. Status, deferred errors,
reconciliation warnings, target notes, and operation details have independent
budgets of 128, 768, 768, 256, and 2,048 characters. Raw tags, names, and values
are limited to 512 characters and ID collections to 1,024, with an explicit
ellipsis. Required counts and created-ID fields are formatted before raw
variable text. These budgets fit within the 4,096-character total without
starving safety guidance or required fields.

On startup, rows left `started` by a previous process are finished once as
`unknown`, with detail explaining that the operation may have committed. The
same 4,096-character bound is applied when beginning, finishing, and recovering
records; recovery puts its warning first so truncation cannot remove it. The
server never infers success or failure automatically. Edit history is a photo
undo log, not a security audit trail. The app shows the last 500
records in **Changes by assistants…** in its menu.

## Resources and prompts

| Resource | Contents |
|---|---|
| `lumenark://catalog/schema` | Actual migrated schema version and user-defined SQLite objects |
| `lumenark://image/{id}/edit-graph` | The same current edit graph JSON as `develop_get_edit_graph` |
| `lumenark://image/{id}/thumbnail` | A strictly rendered JPEG binary blob using the same side-effect-free preview workflow |
| `lumenark://presets` | Develop presets and built-in/user export presets, with kind and origin |

The thumbnail template advertises `image/jpeg`. Its longest side is fixed at
384 pixels with JPEG quality 85, without upscaling. The resource returns one
blob containing standard base64 and the request URI. Encoded thumbnails are
limited to 1 MiB and complete response frames to 2 MiB, including the same 64
KiB reserve and exact transport measurement. No thumbnail cache file is read or
written.

A well-formed image URI for an unknown image returns `resource_not_found`; a
malformed UUID returns `invalid_params`. Resource URIs are limited to 512
characters and render error messages to 1,024 Unicode characters. IDs are
limited to 128 characters. Errors retain a structured `data.kind` and do not
echo unbounded input.

The `cull-shoot`, `export-web-gallery`, and `batch-retouch` prompts are available.
Required arguments must be present as non-empty strings, and supplied values
must be strings. Their text identifies unavailable follow-up tools explicitly.
Rendering a preview does not queue an export, and a prompt must not be used as
evidence that an AI analysis or background export actually ran.

## Safety and follow-up phases

No tool deletes an original, overwrites an original, removes an import source,
or exposes arbitrary filesystem deletion. `develop_export_render` returns image
pixels only; it does not write to an export destination. `import_folder` can only
write copies to the folder that the user chose, for all imports or for a project. Export jobs are not registered as placeholders. More than one
server for a catalog, Streamable HTTP, authentication, remote-write confirmation,
secret storage, and automatic legacy
camera/lens metadata backfill remain follow-up work. See the Phase 2 through
Phase 4 proposals and [`docs/roadmap.md`](roadmap.md) for the current boundaries.

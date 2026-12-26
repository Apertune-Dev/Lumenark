## Camera metadata representation

`lumenark-core` gains a data-only, serializable `CameraInfo` with optional
`maker`, `model`, and `lens` strings. `ImageRef` gains
`#[serde(default)] camera: Option<CameraInfo>`:

- `None`: the file has not been read for this metadata (including every legacy
  row after migration).
- `Some(CameraInfo { .. })`: extraction was attempted. Any or all fields may be
  `None`; in particular, `lens: None` inside an object means “read, but no lens
  was stored”, not “unread”.

Catalog schema version 15 appends one nullable `camera TEXT` column containing
the JSON object. Existing migrations are unchanged. Insert, `IMAGE_COLUMNS`,
`image_from_row`, `NewFile`, `update_file_info`, and `replace_file` all handle
the field. Updates apply to every virtual copy with the same path, matching the
existing focus-metadata pattern. `update_file_info` accepts an optional camera
value; `None` preserves the old JSON so a changed file cannot donate new
metadata to an old hash. Damaged JSON is a catalog damage error, not a silent
unread value. `lumenark-catalog` continues to depend only on core and
support crates, never on `lumenark-image`.

## Extraction and import workflows

`PhotoInfo` exposes the existing full `Shot` value so bulk imports use the same
EXIF/maker-note parser as full photo decoding. Its RAW, ordinary-image, HEIF,
and video constructors populate it without decoding pixels; video uses the
default empty shot. Services converts `Shot` into the smaller core `CameraInfo`.

New bulk imports and new single-photo catalog entries store `Some(camera)` even
when the shot is empty. Opening an existing photo refreshes file information
when dimensions/capture time need it, and refreshes an unread camera value only
when the stored hash equals the loaded file's hash. If the hash differs, the
camera argument is `None` and the previous/unread value is preserved; explicit
replacement is required to accept the new identity and its metadata together.
This retains the existing changed-file render protection instead of silently
rebasing old edits onto new bytes. File replacement stores the new hash and
camera value and invalidates focus as before. Ordinary duplicate/folder linking
does not claim to refresh file-derived metadata.

There is no startup or search backfill in this phase. Legacy rows remain
`None` until opened with a matching hash or explicitly replaced. This keeps `library_search` read-only and
avoids decoding an entire library to imitate filters. A future explicit,
cancellable batch backfill can reuse `photo_info` without changing this
contract.

## Filtering and query parsing

`PhotoFilter` gains defaulted `camera` and `lens` strings, so older serialized
smart-folder rules remain valid. Empty/whitespace strings are inactive.
Nonempty values are trimmed and matched with Unicode lowercase substring
semantics:

- camera: maker **or** model contains the value;
- lens: lens name contains the value;
- unread metadata, or a read value missing the requested field, does not meet
  that active condition.

The existing parallel active/met condition arrays gain one camera and one lens
entry. Place membership remains ANDed with the filter. In AND mode every active
condition must match; in OR mode any active condition may match, so an unread
camera does not prevent a rating/text/other condition from matching. With no
active conditions, all photos in the place match as before.

The query parser accepts nonempty single-token `camera:value`, `camera=value`,
`lens:value`, and `lens=value` terms. Multiword values use the structured
fields. Repeated camera/lens terms use the last value, consistent with existing
flag/date terms. Structured MCP `camera`/`lens` values override query terms and
reject empty/whitespace strings. Unknown terms such as `keyword:` remain
errors.

## MCP DTO and result semantics

`SearchRequest` adds optional `camera`, `lens`, and `thumbnails` fields with
unknown fields still rejected. A missing `thumbnails` field defaults to 12.
Integral numeric values outside 0–20 reach the handler and return
`invalid_params`, including negative and overflowing integers; null, strings,
fractions, and other wrong JSON types remain tool parameter errors. The existing
span codec evaluates the original lexical form, so a fraction rounded to an
integer by `f64` is still rejected; out-of-range integers and fractions use
different no-growth replacements. Zero disables rendering. The published schema
declares an integer with minimum 0, maximum 20, and default 12. The existing
result `limit` behavior is unchanged.

`ImageSummary` and `ImageDetail` gain `camera: Option<CameraSummary>`, where the
MCP-specific schema type mirrors core `CameraInfo` without adding `schemars` to
core. Summaries also gain:

- `thumbnail: Option<SearchThumbnail>` with `data`, `mime_type`, `width`, and
  `height`; `data` is standard base64 without a `data:` prefix and MIME is
  `image/jpeg`;
- `thumbnail_error: Option<SearchItemError>` with bounded `kind` and `message`.

`SearchResponse` retains `images` and pre-limit `total`, and adds the effective
`thumbnail_limit` and successful `thumbnails_returned` count. The first
`min(thumbnail_limit, images.len())` summaries on the returned page are selected
in their existing deterministic order. For an unselected item both thumbnail
fields are null. For a selected failure, `thumbnail` is null and
`thumbnail_error` is set. A success has a thumbnail and null error. Camera
null/object semantics are identical to the core representation.

## Thumbnail workflow and limits

Under the state lock, the handler computes IDs/total, takes the existing page,
builds summaries, and snapshots `Catalog::get_image` only for selected
thumbnails. Catalog snapshot failures are request-level errors. The guard is
then dropped before any await or blocking work.

Each selected item uses `PreviewJob` with `PreviewOptions::thumbnail()` and a
64 KiB encoded-byte override. `PreviewJob::run` retains Phase 3 source hash and
dimension verification, strict decoding/rendering, no upscaling, and in-memory
encoding with default metadata. After the encoded-byte checks, `PreviewJob::run`
uses `validate_encoded_preview` to inspect the encoded header and verify its real
format and dimensions without decoding pixels or allocating a full image. This
runs in the same `spawn_blocking` worker and single-render permit as rendering;
the MCP encoding functions do not perform a second decode on async workers.
They recheck policy dimensions and base64 length before allocation. Search
uses the existing lazy headless renderer and single semaphore permit; items are
awaited one at a time and stored by page index. The desktop `Thumbnails::load`
disk cache is deliberately not used.

| Limit | Search value |
|---|---:|
| Result page | default 50, clamped to 1–200 (unchanged) |
| Inline thumbnails | default 12, accepted 0–20 |
| Longest side | 384, fixed; no upscaling |
| JPEG quality | 85, fixed |
| Encoded bytes per thumbnail | 64 KiB |
| Complete JSON-RPC response frame | 8 MiB, shared tool budget |
| Active renders | 1, shared with other preview operations |

`RenderFrameTransport` assigns the 8 MiB tool budget to typed and
`CustomRequest` `tools/call` requests named `library_search`. It continues to
measure the complete serialized response, including request ID and newline.
An oversized aggregate response receives the existing bounded
`response_too_large` behavior; the server does not silently truncate JSON or
base64. The `Json` wrapper emits both `structuredContent` and a serialized text
copy, and the exact frame measurement includes both. Per-item
source/render/join/encoding failures do not discard unrelated summaries. Error
messages remain bounded to 1,024 Unicode characters. DTO type errors rejected
by rmcp remain tool parameter errors; handler validation uses `invalid_params`.

Search performs no catalog, history, settings, audit, original, export, or
thumbnail-cache writes and remains available in read-only mode. Metadata
persistence belongs to import/open/replace workflows, never to search.

## Tests

- Core/catalog: serde defaults, null versus empty-object round trips, migration
  from version 14, insert/list/get, all-virtual-copy updates, replacement, and
  damaged JSON.
- Image/services: `PhotoInfo` shot extraction on synthetic EXIF/RAW samples;
  new bulk import, single open, matching-hash legacy refresh, changed-hash
  preservation, replacement persistence, and unchanged original bytes.
- Filters/query: maker/model/lens substring and case handling, missing versus
  unread values, AND/OR arrays, place intersection, structured multiword values,
  single-token query terms, empty values, and old smart-rule deserialization.
- MCP: DTO/schema and null semantics, default/zero/max/negative/overflowing and
  wrong-type and exact-lexeme fractional thumbnail counts, page selection,
  header-only encoded format/dimension verification inside the render permit,
  base64 JPEG decoding, per-item source failure,
  unchanged catalog/audit/original/cache state in read-only mode, state-lock
  release, and typed/raw transport budgets including oversized aggregate frames.
- Real stdio: camera/lens filtering and inline thumbnails with temporary real
  images, zero-thumbnail requests, changed sources, and healthy requests after
  bounded errors.

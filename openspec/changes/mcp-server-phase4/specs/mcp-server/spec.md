## MODIFIED Requirements

### Requirement: Library Tools

The MCP server SHALL expose the library operations listed in the base spec.
`library_search` SHALL support text, rating, keywords/placement, labels, flags,
date range, camera, and lens filters. `library_search` and `library_get_image`
SHALL return nullable persisted camera maker/model/lens metadata. Search results
SHALL follow the added Camera Metadata, Library Search Filtering, and Search
Thumbnails requirements.

#### Scenario: Search via MCP
- **WHEN** an MCP client calls `library_search` with query "sunset rating>=4"
- **THEN** the server SHALL return matching image IDs, requested inline thumbnails, and summary metadata
- **THEN** camera metadata SHALL distinguish unread records from read records with missing values

#### Scenario: Read camera metadata for one image
- **WHEN** an MCP client calls `library_get_image` for a catalog image
- **THEN** the result SHALL include its persisted camera object or null when the file has not been read
- **THEN** a read object with no stored lens SHALL contain `lens: null` rather than making the whole camera value null

## ADDED Requirements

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

# Design: MCP Server Phase 3

## Rendering and encoding boundary

`Renderer::render_view` accepts a decoded `Photo`, stored `EditGraph`, and
bounded `View`. It builds a strict `Plan::new`, renders before the display
shader, and returns `LinearImage`. GPU rendering uses the existing
`GpuRenderer::render_to_image` readback. CPU fallback uses `repaired_for` so a
small mip level need not allocate a full repaired copy. GPU failures fall back
to CPU; unsupported edits and other non-GPU errors are returned. This preserves
pixel-scale detail semantics that would change if the source were reduced
before rendering, and avoids the display shader's alpha multiplication.

`encode_image_to_memory` wraps the existing private `write_image` dispatcher
with `Cursor<Vec<u8>>`. It validates the explicit format, rejects DNG and
non-exportable formats, and adds a pathless encoding error. Phase 3 exposes
only JPEG and PNG. The service fixes `EncodeOptions` to sRGB, eight bits, and
the requested JPEG quality, and passes `Metadata::default()`.

## Service workflow

A new services preview module owns:

- `PreviewFormat`: JPEG or PNG, with MIME mapping kept at the MCP boundary.
- `PreviewOptions`: validated maximum edge, format, JPEG quality, and encoded
  byte limit. Constructors fix the tool and thumbnail limits; tests can use a
  smaller byte limit.
- `PreviewJob`: an owned `ImageRef`, `EditGraph`, and options.
- `EncodedPreview`: encoded bytes, `PreviewFormat`, actual width and height,
  and the validated `max_edge` policy for protocol-boundary rechecks. MIME
  mapping remains at the MCP boundary.

`PreviewJob::run` decodes with `decode_image_strict`, not the catalog-writing
`open_loaded` path and not a pre-reduced source. Strict RAW decoding propagates
`UnsupportedCompression` instead of substituting an embedded preview. Non-RAW
decoding is unchanged. A look-less RAW is rejected for every profile except
Linear, whose default development is equivalent; Standard, Neutral, Flat,
Embedded, and file profiles must not fall through to a default development.
Existing desktop decode entry points remain lenient.

Before rendering it requires a nonempty stored BLAKE3 hash, compares it with
`compute_file_hash`, and checks nonzero stored dimensions against decoded
dimensions. A missing hash or mismatch returns `DifferentFile`; an unverifiable
source is never rendered.
It derives the view from `graph.geometry.output_size(decoded_dimensions)`,
preserves aspect ratio, never upscales, and clamps each output side to at
least one. `render_view` caches strict patches only for a complete identical
ordered repair stack, including duplicate multiplicity. Any reorder, insertion,
removal, or multiplicity change computes a fresh contextual stack; identical
repeated renders reuse their patches. It errors when any requested repair
produces no patches. That exact slice is passed to GPU, proof, and CPU fallback
without a second lookup; interactive previews retain their separate lenient path.
After
strict rendering it encodes in memory and rejects bytes over the configured
limit. No `Catalog`, history, export destination, or thumbnail cache is needed
by this workflow.

## MCP async and state design

`LumenarkMcp` lazily initializes one `Arc<Renderer>` using
`GpuRenderer::headless`, falling back to `Renderer::cpu` with a warning. A
test-only injection sets `Renderer::cpu` before the first render. A Tokio
semaphore permits one active render.

Both handlers validate the ID and options, then call `Catalog::get_image` in a
scope and move the owned snapshot out. The state guard is dropped before any
`.await`. The render closure owns the snapshot and `Arc<Renderer>` and runs via
`spawn_blocking`; no catalog reference crosses into it. Join failures and
service failures retain structured `ErrorData` rather than being stringified
into a different error code.

The tool returns `CallToolResult` with `ContentBlock::image`. The resource
returns `ResourceContents::blob`. Standard base64 is applied once by the MCP
frontend. The thumbnail template advertises `image/jpeg`.

A `normalize_render_input` line codec sits before `AsyncRwTransport`. Its
bounded JSON span lexer evaluates the original `max_edge` and `quality` lexemes
as exact decimals, including when params contain nested metadata or keys reserved
by serialization libraries. Recognized input that cannot be validated fails
closed without dispatch. Valid in-range integers remain byte-for-byte unchanged.
Fractional, negative, overflowing, and out-of-range values are replaced directly
in the original byte ranges with a same-or-shorter invalid integer before rmcp
dispatch, so normalization never grows a line or tightens rmcp's input limit.
Other values remain raw, and oversized or unrelated lines pass through for
rmcp's existing line-limit handling. This implements JSON Schema integer
semantics without the workspace-incompatible `arbitrary_precision` feature.

`DevelopRenderRequest` has an explicit schema matching its validator: non-null
options, numeric ranges, the format enum, exactly one of `id`/`image_id`, and
the PNG/quality condition. At the stdio boundary, deserialization receives only
values whose exact lexemes the input reader validated; invalid numbers have
already been replaced, so rounded fractions never reach its `f64` conversion. Wrong types, explicit
nulls, negative, fractional, or overflowing numbers, both ID aliases, and unknown
fields become structured validation errors instead of unbounded extractor
errors. Repeated keys within one object are outside the accepted input contract;
`serde_json` resolves them last-value-wins, so clients must not emit them.
Protocol-invalid envelopes rejected by rmcp before a tool call remain outside
this tool-argument contract.

`RenderFrameTransport` wraps the stdio transport. It tracks every outstanding
request ID with an optional render budget and measures each actual serialized
JSON-RPC response, including ID, result or error, and newline. Both typed requests
and raw `CustomRequest` forms receive render/thumbnail budgets, so malformed typed
params cannot bypass frame limits before handler dispatch. Reusing a pending
ID closes the session without dispatching the duplicate or replacing the
original budget. An oversized render response is replaced by a bounded
`response_too_large` error when that error can echo the ID within budget.
Otherwise the transport closes without writing an invalid or oversized frame.
Entries remain until the inner response send completes, including while a flush
is blocked and after cancellation, so late responses stay bounded. Failed or
cancelled sends leave the ID blocked. A fatal-close signal lets the binary exit instead of
leaving Tokio blocked on stdin; normal client EOF keeps the clean shutdown.

Read-only renders bypass `write`, `write_inner`, and `track_service`. They add
no audit rows and remain available when writes are disabled. Strict rendering
means an incomplete image is an error, not a successful preview with missing
edits.

## Limits and errors

| Limit | Tool | Thumbnail |
|---|---:|---:|
| Default maximum edge | 1,024 | 384 (fixed) |
| Accepted maximum edge | 1–2,048 | not client-selectable |
| Encoded bytes | 4 MiB | 1 MiB |
| Complete response-frame budget | 8 MiB | 2 MiB |
| Active renders | 1 | shared with tool |

The payload estimates include a 64 KiB metadata/error reserve in addition to
the maximum standard-base64 payload. The transport then independently measures
the exact JSON-RPC frame, so a large request ID cannot bypass the budget. IDs
are limited to 128 characters, resource URIs to 512, and render error messages
to 1,024 Unicode characters. Actual output dimensions are rechecked with
checked arithmetic. Base64 length is checked before allocation using
`base64::encoded_len`.

Error `data.kind` values are `invalid_image_id`, `invalid_resource_uri`,
`image_not_found`, `invalid_render_options`, `source_changed`, `render_failed`,
`render_join`, and `response_too_large`. Invalid IDs, URIs, and options use
`invalid_params`; an unknown tool image uses `invalid_params`, while an unknown
resource image uses `resource_not_found` subject to MCP protocol-version
negotiation. Source, render, join, and response-limit failures use
`internal_error`. Oversized response errors include actual and limit values
where applicable.

Blocking work cannot be cancelled after it starts, and GPU readback can wait
indefinitely. Full-source decode and renderer caches can still require memory
proportional to the source photo; the single active render is the Phase 3
resource bound. External file writers remain outside the locking protocol.
Frame-tracking entries last for the connection; a client that abandons requests
without responses can retain their IDs until disconnect. Strict RAW handling
does not disable FlashRaw's corruption recovery, and RAW classification remains
extension-based, so damaged or mislabeled inputs retain those decoder limits.

## Tests

- Image tests compare strict CPU/GPU view rendering where adapters exist and
  cover straight alpha, bounded views, and unsupported-edit errors. A synthetic
  DNG with an unsupported sensor layout and full-size RGB preview proves that
  lenient decoding uses the preview while strict decoding rejects it for every
  profile. Profile-policy and normal-DNG tests cover look-less development.
  Repair tests prove strict rejection, preserved lenient interactive preview,
  and ordered duplicate Clone stacks on CPU and GPU. Complete-stack cache tests
  prove identical-render `Arc` reuse and shared-versus-fresh pixels after reorder
  and duplicate removal, including an intervening empty lookup.
- Codec tests decode JPEG/PNG bytes from memory and verify format, dimensions,
  alpha behavior, and rejection of unsupported formats.
- Service tests cover aspect ratio, tool and thumbnail no-upscaling, crops,
  missing/changed source hashes, dimension mismatches, exact/over byte limits,
  strict looks and repairs, and unchanged original bytes.
- MCP unit tests inject CPU rendering and cover native image/blob payloads,
  raw DTO validation and its public schema, structured errors, source changes,
  response limits, read-only audit/graph/original integrity, and deterministic
  permit/state-lock release. Raw-line codec tests cover exact decimal and
  exponent forms, fractions hidden by `f64` rounding, huge exponents, partial
  lines, unrelated input, exact-16-MiB no-growth handling, oversized-line
  passthrough, special metadata keys, nested decoy fields, BOM/CRLF preservation,
  and fail-closed lexer errors. Mock transports cover
  duplicate outstanding IDs, a duplicate during a blocked response send,
  cancellation followed by reuse, sequential reuse after a flushed response,
  raw custom-request budgets, echoed-ID replacement, and unechoable errors for
  both budgets.
- Real stdio tests use temporary real images and decode returned image/blob
  payloads. They cover discovery, JPEG/PNG tool calls, thumbnail blobs,
  malformed, unknown, and oversized IDs/URIs, wrong types, nulls, negative and
  overflowing numbers, unknown fields, changed and missing sources, read-only
  mode, unchanged audit/catalog/graph state, bounded error messages, exact
  decimal/exponent rendering, and rejection of long fractions and huge exponents
  from raw request lines. Large JSON-RPC IDs and noisy images exercise exact
  frame replacement with an echoed ID, followed by a healthy request on the same
  connection. Separate sessions verify real EOF for unechoable thumbnail, tool,
  and malformed-custom-request IDs.

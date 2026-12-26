# Proposal: MCP Server — Phase 3 (rendered previews and thumbnails)

## Summary

Add the first follow-up from Phase 2: side-effect-free rendered previews over
MCP. `develop_export_render` returns an MCP image block and
`lumenark://image/{id}/thumbnail` returns a binary resource. Both use the stored
edit graph and original pixels without creating an export, cache file, catalog
edit, history entry, or audit row.

## Scope (this change)

- Add an async `develop_export_render` tool accepting an image ID, optional
  `max_edge` (default 1,024; accepted range 1–2,048), optional `format`
  (`jpeg`, `jpg`, or `png`), and optional JPEG `quality` (default 85; range
  1–100). Invalid values are rejected rather than clamped. Quality is rejected
  for PNG because it has no meaning there.
- Return native MCP image content with standard base64 and the declared MIME
  type. Add the thumbnail resource template and return a fixed 384-pixel,
  quality-85 JPEG blob. Neither path upscales a smaller source.
- Add a strict bounded-`View` rendering API in `lumenark-image`. It returns
  linear-light pixels before display conversion, uses GPU readback when
  available with CPU fallback, and fails for unsupported edits, profiles,
  looks, repairs, or plugin effects instead of silently omitting them. A fresh
  ordered repair stack is shared by GPU and CPU fallback, including duplicates.
  Strict RAW decoding rejects embedded-preview substitution and look-less
  development except for the Linear profile; existing desktop decoding remains
  lenient.
- Add pathless JPEG/PNG encoding through the existing codec dispatcher. Output
  is 8-bit sRGB with default metadata, so catalog/EXIF/XMP metadata is not
  copied into the response. PNG preserves straight alpha; JPEG drops alpha as
  the existing encoder does.
- Add a `lumenark-services` preview workflow that owns an `ImageRef` and
  `EditGraph` snapshot. It verifies source identity, renders and encodes in
  memory, and enforces encoded-byte limits. It does not open an `ImageSession`,
  call the catalog-writing import path, or use the disk thumbnail cache.
- Snapshot the catalog under the MCP state lock, release the lock, then run
  decode/render/encode through `tokio::task::spawn_blocking`. Initialize a
  headless GPU renderer lazily with CPU fallback and permit only one active
  render to bound source-memory use. Tests inject the CPU renderer.
- Keep both operations available in read-only mode. They do not enter the write
  audit boundary and leave catalog, history, settings, originals, export files,
  and thumbnail caches unchanged. In-memory renderer caches are allowed.
- Bound IDs, URIs, error text, encoded bytes, base64 length, and complete
  response-frame budgets. Validate raw tool-argument fields inside the
  structured error boundary. Measure actual serialized JSON-RPC frames at the
  transport, including request IDs, and replace oversized frames with bounded
  errors when their IDs fit. Reused outstanding IDs and unechoable errors close
  the session instead of emitting an ambiguous or invalid frame. Return
  structured error kinds for invalid input, unknown images, source/render
  failures, join failures, and oversized responses.

## Follow-up phases (not implemented here)

- Camera/lens search filters and thumbnails embedded in `library_search`
  results: active in [Phase 4](../2026-12-25-mcp-server-phase4/), with persisted metadata,
  bounded inline JPEGs, and explicit legacy/unread semantics.
- Export/import background job tools and shared job status.
- AI provider-routed tools, consent, and shared provider infrastructure.
- Desktop embedding/shared state and ownership, Streamable HTTP,
  authentication, remote-write confirmation, secret storage, and an
  app-visible audit viewer.

Rendering is not cancellable once blocking work starts, and output limits do
not cap full-source decode memory. The single-render limit and strict source
checks are intentional Phase 3 boundaries, not claims of bounded input RAM or
cooperation from external file writers.

## Summary

Complete the first MCP follow-up: `library_search` gains persisted camera/lens
filters, camera metadata in results, and bounded inline JPEG thumbnails. New
imports, matching-hash photo opens, and replacements record what the file says
about its camera and lens; legacy records explicitly remain unread instead of
being decoded during search.

## Scope (this change)

- Add a core `CameraInfo` value containing optional camera maker, model, and
  lens strings, and persist it as nullable JSON on every catalog image row.
  `NULL` means metadata has not been read; a JSON object means extraction was
  attempted, even when all three values are absent.
- Reuse the existing `lumenark-image` `Shot` parser for full-photo and bulk
  `photo_info` imports. Persist the camera subset on new imports, single-photo
  opens with a matching stored hash, and file replacement, for all virtual
  copies of the affected path. A changed file keeps its previous/unread camera
  value until explicit replacement rather than mixing new metadata with an old
  hash.
- Add defaulted camera/lens strings to `PhotoFilter` and structured MCP search
  requests. Matching is case-insensitive substring matching; camera matches
  maker or model and lens matches lens name. Extend AND/OR condition handling
  and support single-token `camera:`/`camera=`/`lens:`/`lens=` query terms.
- Extend search summaries and `library_get_image` with nullable camera metadata.
  Preserve the distinction between unread metadata and read metadata with no
  lens.
- Add optional inline thumbnails to the first results on the returned page.
  The request default is 12 and the accepted range is 0–20. Each thumbnail is
  a strict, non-upscaled JPEG with longest side at most 384, quality 85, and at
  most 64 KiB of encoded bytes, returned as standard base64 in the existing
  JSON result rather than as native MCP content blocks. Inspect the encoded
  header inside the existing blocking render permit to verify actual format and
  dimensions without a full pixel decode.
- Snapshot only the returned page's render jobs under the MCP state lock,
  release the lock, and render sequentially through the existing single-render
  permit and lazy headless GPU/CPU renderer. Do not use the desktop disk cache.
- Keep search side-effect-free, including in read-only mode. Source/render
  failures are reported on the affected summary; catalog failures remain
  request-level errors. Apply the existing 8 MiB complete tool-frame budget to
  typed and raw `library_search` requests and measure the actual JSON-RPC frame.
- Document that legacy rows are not automatically backfilled. They become
  readable when opened with a matching stored hash or explicitly replaced;
  neither MCP startup nor `library_search` decodes photos to imitate missing
  metadata.

## Non-goals

- No export/import/AI job tools, desktop embedding, HTTP transport,
  authentication, or remote-write confirmation.
- No automatic legacy metadata backfill, new thumbnail disk cache, native MCP
  image blocks in search, or changes to original image files.
- No new third-party dependency.

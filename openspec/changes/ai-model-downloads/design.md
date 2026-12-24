# Design: User-Initiated AI Model Downloads

## 1. Architecture boundaries

| Crate | Responsibility |
|---|---|
| `lumenark-ai` | Domain types: catalog metadata, download request/progress/result, license acknowledgment, and adapter metadata |
| `lumenark-services` | Curated catalog, HTTPS streaming, filesystem safety, hashing, cleanup, and executable health-check workflow |
| `lumenark-app` | Settings widgets, destination choice, consent, progress display, cancellation, and persisted selection |

Workflow logic SHALL NOT live in `lumenark-app`. The UI SHALL NOT implement
HTTP, hashing, model parsing, or file finalization itself.

## 2. Curated catalog entries

Each entry contains at least:

- Stable ID, human-readable name, version, and `AiCapability`.
- Initial HTTPS URL and maximum redirect count.
- Exact expected byte length and BLAKE3 hash.
- License name, license text or URL, source URL, and the documented
  commercial-output review evidence.
- `ModelAdapter`, including layout, color/range conversion, expected scale,
  fixed or dynamic input dimensions, and validated tiling/halo metadata.

Entries with missing or unclear commercial-output permission SHALL NOT be
offered. Changing the bytes, hash, license, or adapter creates a new version
that requires renewed review and consent. The initial implementation accepts
only compiled, reviewed entries, not arbitrary runtime URLs.

RealPLKSR ×2 is a candidate, not an enabled entry. Its MIT weight evidence is
documented in `dslisleedh/PLKSR#4`, but its training-data caveat, actual ONNX
operators, fixed 512×512 input, tiling behavior, and runtime coverage still
require review. The download tool used during validation was blocked, so a
user-provided local file is currently needed for that validation.

## 3. Consent and privacy

Settings shows the model name, version, source, exact size, license, destination,
and any output-use caveat before the download button is enabled. Consent is
specific to the catalog version and content hash; it is not a global blanket
approval.

The download request retrieves only the curated model URL. It SHALL NOT include
photos, catalog data, metadata, credentials, cookies, analytics, or a unique
device identifier. Model inference remains offline after acquisition. Merely
starting Lumenark, opening settings, or checking for provider health SHALL NOT
download a model or check for model updates.

## 4. Verified download pipeline

1. Validate the catalog entry, consent hash, destination, and existing files.
2. Reuse an existing file without network only when its length/hash match and
   its health check passes. A different existing file is never overwritten.
3. Request the initial HTTPS URL. Every redirect SHALL also use HTTPS; HTTP
   downgrade, excessive redirects, credentials, and cookies are rejected.
   HTTPS redirects to a curated source's CDN are allowed.
4. Stream the response into a temporary sibling file in the destination
   directory. Enforce the entry's exact byte limit while streaming and hash
   with BLAKE3. A declared content length that disagrees fails immediately.
5. Apply connection and inactivity timeouts. The initial design uses a
   60-second inactivity timeout and a finite per-entry size ceiling; a stalled
   or oversized response fails rather than filling the disk.
6. Verify exact byte length and BLAKE3 hash. Parse the ONNX file and execute
   the adapter's representative health check, including output contract and
   selected-runtime validation.
7. Finalize with an atomic no-replace operation. Run the health check at the
   final path before marking the provider available or changing the selected
   model path.
8. On every error or cancellation, remove the temporary file and leave all
   pre-existing files unchanged.

`tempfile`'s no-replace persistence is the intended finalization mechanism.
A deterministic `.part` name followed by an overwriting rename is not safe.

## 5. Progress, cancellation, and settings state

The service reports state, downloaded bytes, expected bytes, and errors through
a progress channel separate from the final task result. The app repaints while
an operation is active and keeps the window responsive. Cancellation uses the
existing `tokio-util` cancellation token, stops between chunks, aborts the
response, and cleans up the temporary file. Shutdown also signals cancellation.

Settings stores the selected model path and acknowledged catalog hash, not the
weights. The default destination is the per-user Lumenark data directory's
`models` subdirectory. If that directory cannot be determined, the user must
choose one; Lumenark SHALL NOT silently download into the current directory.

A successful download updates the provider configuration only after the final
health check passes. A failure leaves the previous working selection unchanged
and shows an actionable error.

## 6. Provider enablement order

A catalog entry SHALL be visible as downloadable only after its adapter and
runtime support have been validated. The required order is:

1. Obtain the real model lawfully and record its hash and license evidence.
2. Inspect and execute its actual graph on CPU and available wgpu.
3. Approve and implement any required adapter, fixed-spatial tiling, and color
   conversion changes.
4. Register the provider and pass executable health checks.
5. Complete commercial-output and software-distribution reviews.
6. Only then enable its settings download entry.

Generic download machinery can be implemented and tested earlier with generated
ONNX fixtures and a fake transport. This order prevents settings from offering
a model that cannot run.

## 7. Dependencies

`reqwest` with rustls is already in the workspace; `lumenark-services` will need
its own dependency and possibly the `stream` feature for chunked responses.
`blake3`, `tokio`, and `tokio-util` are already used by services. `tempfile` is
currently a dev-dependency and may be promoted for atomic no-replace persistence.
Any dependency/feature change requires `docs/dependencies.md` and lockfile
updates during implementation; this specification change adds none.

## 8. Test strategy

- Validate catalog fields, HTTPS redirect rules, consent-version matching, and
  unclear-license rejection without network access.
- Use a fake streaming transport for success, HTTP error, redirect downgrade,
  stall, oversized response, truncation, hash mismatch, and cancellation.
- Verify temporary-file cleanup and no-overwrite behavior for every failure.
- Use generated ONNX models for parse/health-check success and failure tests.
- Test progress reporting, previous-selection preservation, restart persistence,
  and shutdown cancellation in the app.
- Keep real-model enablement as a separate checked task with recorded CPU/wgpu
  evidence. Tests SHALL NOT download weights from the network.

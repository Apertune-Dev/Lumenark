# Design: User-Initiated AI Model Downloads

## 1. Architecture boundaries

| Crate | Responsibility |
|---|---|
| `lumenark-ai` | Domain types, compiled curated catalog, catalog metadata, download request/progress/result, license acknowledgment, and adapter metadata |
| `lumenark-services` | HTTPS streaming, filesystem identity and safety, hashing, cleanup, executable health-check workflow, and the public download API |
| `lumenark-app` | Settings widgets, destination choice, consent dialog, progress display, cancellation, and persisted selection |

Workflow logic SHALL NOT live in `lumenark-app`. The UI SHALL NOT implement
HTTP, hashing, model parsing, or file finalization itself.

### Current state

The compiled curated catalog (`lumenark-ai/src/model_catalog.rs`) provides
`curated_catalog()` and `catalog_entry(id)`. Entries have an `enabled` flag;
disabled entries are visible in the UI but cannot be downloaded. The initial
RealPLKSR ×2 entry is disabled pending real-model validation.

The public application boundary (`lumenark-services/src/ai/model_download_api.rs`)
exposes:
- `available_models()` — the compiled catalog
- `model_by_id(id)` — lookup by stable ID
- `ModelDownloadHandle` — cancellation handle created before download
- `download_model_with_handle()` — runs the verified download
- `build_consent()` — builds the license acknowledgment

The settings UI (`lumenark-app/src/settings/ai_model_downloads.rs`) provides:
- Catalog listing with model details (name, version, capability, size, license)
- Consent dialog showing source, license, size, and destination
- Progress bar with state labels and cancellation button
- Downloaded model persistence in `AiSettings.downloaded_models`

Unix staging is explicitly restricted to mode 0700 and read back for
verification. Windows and other non-Unix targets fail with
`UnsupportedPlatform` before creating staging data; a native Windows ACL
implementation and Windows validation remain a checked follow-up before
enabling Windows downloads.

### Accepted residual risks

The following hardening tasks are explicitly accepted as residual risks until
a real catalog entry is enabled:

- **Pathname check/use (TOCTOU):** The destination path is validated before
  the download and re-verified before finalization. A determined local
  attacker could swap the destination directory between check and use. This
  is mitigated by identity-checked finalization (the file handle is compared
  before and after) but not fully eliminated. Accepted because no real entry
  is enabled and the threat requires local access.

- **Worker-process forcible termination:** Blocked filesystem or native ONNX
  calls cannot be forcibly interrupted. Cancellation is observed at I/O
  boundaries. A worker-process design is deferred until a real model requires
  it.

- **Windows ACL:** Implemented in `windows.rs` using `windows-sys`
  (`Win32_Security`, `Win32_Security_Authorization`). Creates owner-only
  ACLs via SDDL (`D:(A;OICI;FA;;;OW)` for directories, `D:(A;;FA;;;OW)` for
  files), verifies identity via `GetFileInformationByHandle`, finalizes via
  `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`. **Not yet validated on
  a real Windows machine** — must be tested before Windows downloads are
  enabled.

- **renameat_with(NOREPLACE) validation:** Tests in `tests.rs` validate:
  (1) rename succeeds when target is absent, (2) rename fails with EEXIST
  when target exists without modifying either file, (3) cross-directory
  rename within the same filesystem works, (4) cross-directory EEXIST case.
  **Validated on:** btrfs (Linux 7.3.11, Fedora 45). Additional filesystems
  (ext4, tmpfs, XFS, APFS, NTFS) should be validated in CI before enabling
  a real entry. Unsupported operations fail closed.

### Worker-process forcible termination (design)

Blocked filesystem operations (e.g. network filesystems that hang) and
native ONNX inference calls cannot be forcibly interrupted in-process.
Cancellation is observed at I/O boundaries, but a blocked `read()` or
`WriteFile` will not return until the kernel releases it.

**Proposed design when needed:**

1. **Process isolation:** Run the download and health-check pipeline in a
   dedicated worker process spawned via `std::process::Command`. The worker
   communicates progress and results over a pipe (stdin/stdout with
   length-prefixed frames).

2. **Forcible termination:** The parent retains the child's PID/handle.
   Cancellation sends `SIGKILL` (Unix) or `TerminateProcess` (Windows),
   which interrupts even blocked kernel calls. The parent then cleans up
   staging files using the identity-checked cleanup path.

3. **Trade-offs:**
   - Adds process spawn overhead (~10-50ms per download)
   - Complicates error propagation (panic messages, error types must be
     serialized)
   - The ONNX runtime (tract) would need to run in the worker, increasing
     binary size and startup time
   - Identity handles (`same_file::Handle`) cannot cross process boundaries;
     the worker must report file identity as (dev, ino) pairs

4. **When to implement:** Only when a real-world model download or health
   check is observed to block indefinitely. The current in-process
   cancellation at I/O boundaries is sufficient for well-behaved
   filesystems and network connections with timeouts.

## 2. Curated catalog entries

Each entry contains at least:

- Stable ID, human-readable name, version, capability, and a conservative
  host-independent ASCII `.onnx` file name.
- Initial HTTPS URL and maximum redirect count (at most five). Query strings
  are rejected on the initial URL and every redirect.
- Exact expected byte length (1 byte through 2 GiB) and BLAKE3 hash.
- License name and URL plus documented commercial-output review evidence and
  approval.
- `ModelAdapter`, including layout, color/range conversion, expected scale,
  fixed or dynamic input dimensions, and validated tiling/halo metadata.

Entries with missing or unclear commercial-output permission SHALL NOT be
offered. Changing any reviewed field, including bytes, hash, source, license,
redirect policy, or adapter, changes the serialized metadata fingerprint and
requires renewed review and consent. The initial workflow accepts only
compiled, reviewed entries, not arbitrary runtime URLs.

RealPLKSR ×2 is a candidate, not an enabled entry. Its MIT weight evidence is
documented in `dslisleedh/PLKSR#4`, but its training-data caveat, actual ONNX
operators, fixed 512×512 input, tiling behavior, and runtime coverage still
require review. Tool downloads were blocked, so a user-provided local file is
currently needed for that validation.

## 3. Consent and privacy

Settings will show the model name, version, source, exact size, license,
destination, redirect policy, and output-use caveat before the download button
is enabled. Consent contains the catalog ID, version, content hash, a BLAKE3
fingerprint of every serialized reviewed entry field, and the acknowledged
destination. The request's requested destination must exactly match that
acknowledged destination and be absolute. Changing metadata or destination
invalidates the request.

The download request retrieves only the curated model URL. It SHALL NOT include
photos, catalog data, metadata, credentials, cookies, analytics, a unique
device identifier, or an exact application version. The User-Agent is the
constant `Lumenark`. Initial URLs reject query strings, fragments, and
user-information credentials. Every redirect requires HTTPS and rejects query
strings, fragments, and credentials. A future signed-CDN exception would need
a separate specification with exact reviewed hosts and parameter names.

Terminal progress messages use a public redaction boundary: internal URLs,
paths, native parser errors, and cleanup errors are not copied into them.
Detailed errors remain in the crate-private `Result` for controlled diagnostics.
Model inference remains offline after acquisition. Merely starting Lumenark,
opening settings, or checking provider health SHALL NOT download a model or
check for updates.

## 4. Verified download pipeline

1. Validate the catalog entry, full-metadata fingerprint, exact destination
   consent, absolute destination, and cancellation state.
2. Reuse an existing regular file without network only when its bounded length
   and BLAKE3 hash match, its executable health check passes, and its identity
   and content still match afterward. A different existing file is never
   overwritten. Existing-file hashing stops after the declared limit plus one
   read buffer rather than reading an arbitrarily large file.
3. Request the initial HTTPS URL. Every redirect SHALL also use HTTPS; HTTP
   downgrade, excessive redirects, credentials, fragments, and all query
   strings are rejected.
4. Stream into a cleanup-disabled `NamedTempFile` inside an owner-only staging
   directory on the destination filesystem. Unix uses `openat` with
   `NOFOLLOW`, descriptor-based `fchmod`/`fstat` to enforce and read back mode
   0700, and `openat` with `CREATE | EXCL | NOFOLLOW` for the temporary file.
   Windows fails before directory creation. Enforce the entry's exact byte
   limit while streaming and hash with BLAKE3. A declared content length that
   disagrees fails immediately.
5. Apply a 10-second connection timeout and 60-second request/inactivity
   timeouts. Cancellation is observed between chunks and while waiting for
   health checks. Blocking filesystem operations run in owned worker tasks;
   cancellation waits for the active worker before any cleanup and prevents
   new work from starting. Persistence is awaited to a known outcome so its
   final-path wrapper can clean up even when cancellation happened during the
   persist. A stalled or oversized response fails rather than filling the disk.
6. Verify exact byte length, BLAKE3 hash, and `same-file` identity before and
   after hashing. Parse the ONNX file and execute the adapter's representative
   health check, including output contract and selected-runtime validation.
   Repeat identity and content verification after the health check.
7. Finalize with `rustix::fs::renameat_with(..., NOREPLACE)` from the staging
   descriptor to the destination descriptor. This never overwrites an existing
   destination and cannot be redirected by replacing the staging pathname.
   Verify final-path identity, run the final-path health check, and repeat
   identity and content verification before reporting success. Kernel and
   filesystem support for atomic no-replace rename remains a pre-enablement
   validation item; unsupported operation fails rather than falling back to an
   overwriting rename.
8. `StagingGuard` disables destructor cleanup. The staged operation returns and
   closes its writer before the guard asynchronously attempts both removals
   through `run_fs`. On Unix, temporary removal uses the staging descriptor;
   directory removal compares the descriptor and pathname identities before
   `unlinkat`, and fails on a mismatch or missing pathname. Creation failures
   clean up inside the creation worker. After persistence, final cleanup first
   verifies the final file's identity and content with a fresh cancellation
   token. A replaced final file is preserved and reports `IdentityChanged`;
   cleanup never unconditionally deletes the final pathname. Every
   post-persistence validation operation and its non-terminal progress reporting
   are inside this cleanup-aware wrapper. Terminal notification occurs after
   staging cleanup and outside this wrapper. Returned failures and unwinds
   converge on one final cleanup call. Cleanup failure returns a composite error
   preserving both the triggering failure and the operation-specific cleanup
   failure.

`NamedTempFile::into_parts` returns the open file and its `TempPath`. The writer
is synced and dropped before health validation. A deterministic `.part` name
followed by an overwriting rename is not safe. Callers must signal the
cancellation token and await the operation rather than aborting its task.
Unwinding from the staged operation is caught so guard cleanup runs before the
original panic resumes. The final-path wrapper also catches post-persistence
validation unwinds, attempts verified final cleanup once, and resumes the
original payload; final or staging cleanup errors and cleanup panics are logged
without replacing that payload. Panics during staging creation before
`StagingGuard` exists are not covered by these wrappers; normal creation errors
have explicit cleanup. Terminal progress notification happens after cleanup and
is outside both wrappers, so a terminal-callback panic does not roll back the
validated final file and may prevent the terminal event.

### Residual local-writer and native-cancellation limits

Safe pathname APIs cannot make check/use or check/remove sequences atomic.
Unix staging chmod, temporary creation, and persistence use directory
descriptors so a swapped staging pathname cannot redirect those operations.
Temporary removal is descriptor-relative. Later staging-directory removal
checks descriptor and pathname identities before removal, but an attacker can
still swap the pathname after that check; creation-error directory removal is
also pathname-based. Health-check, diagnostic, and final-destination paths
remain pathname-based. Regular-file checks, open-handle identity, private
staging, and before/after rehashing narrow replacement races but do not
eliminate a determined local writer swapping a pathname after the last check.
In particular, final cleanup still has a check/remove TOCTOU, and a caller
receives a pathname rather than a permanently pinned file handle. On Unix,
owner-only staging reduces accidental and other-user interference; it does not
prove safety against a determined writer with the same OS permissions. Windows
creates no staging data until its ACL follow-up is implemented. Stronger
capability-based handles or a worker process require a separately reviewed
design before a real entry is enabled.

Filesystem cancellation is coordinated but not forcible. The async operation
waits for an active blocking worker before returning or cleaning up, so a
kernel read, write, metadata call, or persist that never returns also prevents
cancellation from completing. Threads cannot be killed safely; forcible
termination would require a separately reviewed worker-process design.

Native ONNX cancellation is also cooperative. It stops the async download wait
and is checked between native preparation/inference stages, but it does not
interrupt an ONNX native call already executing. Dropping the async health wait
can leave that blocking native work running until it returns. No claim of
immediate native termination is made; a worker-process design remains
follow-up work if that guarantee is required.

## 5. Progress, cancellation, and settings state

The service reports state, downloaded bytes, expected bytes, and an optional
sanitized message. On every non-unwinding return, it has emitted exactly one
terminal `Complete`, `Failed`, or `Cancelled` event. Any callback or
staged-operation unwind may prevent terminal notification; non-terminal events
have no message. The app will repaint while an operation is active and keep the
window responsive.
Cancellation uses the existing `tokio-util` cancellation token and attempts
temporary cleanup with failures reported, subject to the residual limits above.
Shutdown will signal the same token and await the operation.

Settings will store the selected model path and acknowledged metadata
fingerprint/hash, not the weights. The default destination will be the per-user
Lumenark data directory's `models` subdirectory. If that directory cannot be
determined, the user must choose one; Lumenark SHALL NOT silently download into
the current directory.

A successful download updates provider configuration only after the final
health check passes. A failure leaves the previous working selection unchanged
and shows an actionable sanitized error.

## 6. Provider enablement order

A catalog entry SHALL be visible as downloadable only after its adapter and
runtime support have been validated. The required order is:

1. Obtain the real model lawfully and record its hash and license evidence.
2. Inspect and execute its actual graph on CPU and available wgpu.
3. Approve and implement any required adapter, fixed-spatial tiling, and color
   conversion changes.
4. Register the provider and pass executable health checks.
5. Complete commercial-output and software-distribution reviews.
6. Resolve or explicitly accept the residual storage/cancellation hardening.
7. Implement and validate an owner-only Windows ACL before enabling Windows
   downloads; until then Windows fails closed before staging.
8. Add the compiled curated registry and public app boundary, then enable its
   settings download entry.

Generic download machinery is implemented and tested earlier with generated
ONNX fixtures and a fake transport. This order prevents settings from offering
a model that cannot run.

## 7. Dependencies

`reqwest` with rustls is already in the workspace and is now a direct
`lumenark-services` dependency. `Response::chunk` provides chunked responses
without the optional `stream` feature. `blake3` is used by the AI domain
fingerprint and service verification. `tempfile` is promoted from a
dev-dependency to a production services dependency for cleanup-disabled path
types. `rustix` 1.1.7 is a new Unix-only services dependency for safe
descriptor-relative creation, permission verification, no-replace persistence,
temporary removal, and identity-checked directory cleanup; its license and LLVM
exception are recorded in `docs/dependencies.md`. The remaining directory
check/remove races are documented above. `same-file` was already a services
dependency and now also supports download identity checks. The lockfile is
updated with the implementation.

## 8. Test strategy

- Validate catalog fields, HTTPS redirect rules, full-metadata and destination
  consent, resource limits, unsafe filenames, and unclear-license rejection
  without network access.
- Use a fake streaming transport for success, HTTP error, redirect downgrade
  and query rejection, stall, oversized response, truncation, hash mismatch,
  body failure, and cancellation.
- Verify temporary cleanup, atomic no-overwrite behavior, existing-file size
  bounds, and temporary/existing/final pathname replacement. In particular,
  post-persistence cleanup must preserve a replaced file on both health success
  and failure paths.
- Use generated ONNX models for parse/health-check success and failure tests.
- Test constant credential-free headers, real pending-future network timeout
  and cancellation, stalled health-check cancellation, exactly one terminal
  event on non-unwinding returns, and sanitized failed/cancelled messages.
- Gate blocking read, write, sync, metadata, open, identity, permission,
  directory, and removal workers to prove cancellation cannot return or clean
  up before the worker exits. Cancel a real no-clobber persist while it is
  stalled, then verify final cleanup.
- Inject final-path metadata/removal and staging file/directory failures through
  deterministic fault interfaces, not privilege-dependent mode bits. Verify
  composite errors preserve both causes and that cleanup failure propagates on
  success and error paths. Read back and test exact Unix mode 0700.
- Swap the staging pathname after `openat` but before `fchmod` and temporary
  creation; verify the symlink target's mode and contents remain unchanged.
  Replace the empty staging directory with a real directory before cleanup and
  verify the identity check rejects it without removing either directory.
- Inject permission-stage failure before model-file creation. Panic progress
  callbacks during temporary validation and post-persistence validation before
  terminal notification; verify staging and final cleanup, original payload
  identity, one final-cleanup attempt, and that a cleanup panic cannot replace
  the original payload.
- Current evidence: 9 focused domain tests and 39 focused Unix services tests
  pass. Full workspace formatting, clippy, and tests pass with 40 AI, 252
  services unit, and 22 services workflow tests. A Windows
  fail-closed/no-files-created test is present but has not run.
  A Windows cargo check was attempted after installing the Rust target, but
  dependency build scripts require unavailable MSVC `ml64.exe` and `lib.exe`.
  Tests SHALL NOT download weights.
- App progress, previous-selection preservation, restart persistence, and
  shutdown cancellation remain settings-phase tests.
- Keep real-model enablement as a separate checked task with recorded CPU/wgpu
  evidence.

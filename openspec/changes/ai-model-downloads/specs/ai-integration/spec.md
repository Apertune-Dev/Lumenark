# AI Integration Spec Changes

## ADDED Requirements

### Requirement: Curated Model Catalog

The system SHALL offer model downloads only through reviewed catalog entries.
Each entry SHALL declare its capability, version, HTTPS source, exact byte
length, BLAKE3 hash, license and source information, commercial-output review
evidence, and model adapter metadata. Entries with unclear commercial-output
permission SHALL NOT be offered. Arbitrary unreviewed download URLs SHALL NOT
be accepted by the initial workflow.

#### Scenario: Reviewed model entry
- **WHEN** a catalog entry has complete technical and license review evidence
- **THEN** settings MAY present it for explicit download
- **THEN** its adapter and runtime support SHALL also have been validated

#### Scenario: Unclear model license
- **WHEN** commercial-output permission or required license evidence is missing or unclear
- **THEN** the model SHALL NOT be offered for download

#### Scenario: Catalog entry changes
- **WHEN** model bytes, hash, source, license, redirect policy, or adapter metadata change
- **THEN** the entry SHALL be treated as a new version
- **THEN** review and user consent SHALL be required again

### Requirement: Explicit Download Consent and Privacy

A model download SHALL start only after the user explicitly confirms the model
version, source, license information, and destination. Opening the application
or settings, health checks, and inference SHALL NOT trigger model downloads or
update checks. Download requests SHALL NOT transmit photos, catalog data,
metadata, credentials, cookies, analytics, or unique device identifiers.
Local inference SHALL remain offline after model acquisition.

#### Scenario: Explicit model download
- **WHEN** the user reviews the model information and confirms the download
- **THEN** only the curated model file SHALL be requested
- **THEN** no image or catalog data SHALL leave the machine

#### Scenario: No implicit acquisition
- **WHEN** the application starts, settings opens, or a local provider health check runs
- **THEN** no model SHALL be downloaded and no update check SHALL occur

#### Scenario: Consent no longer matches
- **WHEN** the selected model version, content hash, reviewed metadata, or destination has changed
- **THEN** the previous consent SHALL NOT authorize the download
- **THEN** the user SHALL review and confirm the new version and destination

### Requirement: Verified Atomic Model Storage

Downloads SHALL use HTTPS for the initial request and every redirect, and SHALL
reject every initial and redirect URL query string. The system SHALL stream into
an owner-only private staging directory on the destination filesystem, enforce
the catalog's exact byte length, and verify its BLAKE3 hash. If owner-only
staging cannot be enforced, the download SHALL fail before creating a temporary
model file and SHALL attempt to remove any staging directory, reporting cleanup
failures. It SHALL parse the model and execute the adapter's representative health
check before atomic no-replace finalization. File identity and content SHALL be
verified around health checks and finalization. Errors and cancellation SHALL
attempt descriptor-relative temporary removal on Unix and identity-checked
removal of newly finalized data after active filesystem operations exit.
Unwinding during the staged download operation SHALL attempt the applicable
cleanup before the original panic resumes; creation-time unwinding is not
included. Cleanup failures SHALL be reported, and every pre-existing destination
file and every replacement at the final destination SHALL be preserved. Existing
files SHALL never be overwritten.

#### Scenario: Successful verified download
- **WHEN** the streamed bytes match the declared length and hash and all health checks pass
- **THEN** the model SHALL be atomically finalized at the chosen destination
- **THEN** only then SHALL it become available for provider selection

#### Scenario: Invalid downloaded bytes
- **WHEN** the response is truncated, oversized, or has a different hash
- **THEN** the download SHALL fail with a clear error
- **THEN** cleanup SHALL be attempted, failures SHALL be reported, and the model SHALL NOT become selectable

#### Scenario: Existing destination file
- **WHEN** the destination already exists
- **THEN** a matching file MAY be reused without network after its health check passes
- **THEN** a different file SHALL NOT be overwritten and SHALL require another destination

#### Scenario: URL query string
- **WHEN** an initial or redirect URL contains a query string
- **THEN** the download SHALL reject it before requesting that URL

#### Scenario: Owner-only staging unavailable
- **WHEN** owner-only staging permissions cannot be set and verified
- **THEN** the download SHALL fail before creating a temporary model file
- **THEN** staging directory cleanup SHALL be attempted and failures SHALL be reported

#### Scenario: File replaced during validation
- **WHEN** an existing destination or finalized pathname is replaced during hashing or health validation
- **THEN** the operation SHALL report an identity change
- **THEN** the replacement SHALL NOT be removed by cleanup

#### Scenario: Post-persistence validation panic
- **WHEN** a progress or health callback unwinds during post-persistence validation, before terminal notification
- **THEN** verified final-file cleanup and staging cleanup SHALL each be attempted once before the original panic resumes
- **THEN** cleanup failures or cleanup panics SHALL NOT replace the original panic payload

#### Scenario: Cancelled or failed download
- **WHEN** the user cancels, the network stalls, or parsing or health validation fails
- **THEN** the operation SHALL stop initiating new work and report the reason
- **THEN** cancellation SHALL wait for any active filesystem worker before cleanup
- **THEN** temporary cleanup SHALL be attempted, failures SHALL be reported, and the previous provider selection SHALL remain unchanged

### Requirement: Settings Progress and Provider Enablement

Settings SHALL show download state, downloaded and expected bytes, and errors
without blocking the UI. On every non-unwinding return, the workflow SHALL have
emitted exactly one terminal Complete, Failed, or Cancelled event. Any callback
or staged-operation unwind MAY prevent terminal notification; staged-operation
unwinds SHALL still follow the cleanup and original-payload requirements above.
Failure and cancellation events SHALL include a sanitized message. The user
SHALL be able to cancel an active download. A downloaded model SHALL become
selectable only after its final-path executable health check passes. Settings
SHALL persist the selected path and acknowledged content hash, not model weights.

#### Scenario: Progress and cancellation
- **WHEN** a download is active
- **THEN** settings SHALL report its progress and offer cancellation
- **THEN** cancelling SHALL stop the request and attempt temporary cleanup, with failures reported

#### Scenario: Health check fails
- **WHEN** the downloaded model cannot parse, execute, or satisfy its adapter contract
- **THEN** it SHALL NOT become available for provider selection
- **THEN** settings SHALL show the failure and preserve the previous working selection

#### Scenario: Restart after success
- **WHEN** Lumenark restarts after a verified download
- **THEN** the selected path and acknowledged hash SHALL be restored from settings
- **THEN** model availability SHALL still be determined by a current health check

### Requirement: No Automatic Model Updates

The system SHALL NOT check for, download, or install model updates in the
background. A new model version SHALL require explicit user review and consent,
and SHALL NOT silently replace an existing working model.

#### Scenario: New version becomes available
- **WHEN** a curated catalog contains a new model version
- **THEN** no download SHALL start automatically
- **THEN** the user MAY explicitly choose the new version after reviewing it

#### Scenario: Existing working version
- **WHEN** the user downloads a different version
- **THEN** the existing working model SHALL NOT be overwritten or removed implicitly
- **THEN** the previous selection SHALL remain until the new version passes validation

# MCP Server Spec Changes

## MODIFIED Requirements

### Requirement: Headless Mode

The system SHALL provide a headless `lumenark-mcp` binary for a specified
catalog, without desktop UI. Phase 2 uses stdio and one synchronized
catalog/library/preset owner. It SHALL hold advisory identity/path locks for
those files before catalog opening and until shutdown. Existing-file identity
locks SHALL unify symlink and hard-link aliases. Locks coordinate headless MCP
processes only; non-cooperating writers SHALL stay closed. Network transport
and desktop embedding remain follow-up work.

#### Scenario: Headless server
- **WHEN** a user runs `lumenark-mcp --catalog /path/to/catalog.lumcat`
- **THEN** the MCP server SHALL start without launching any UI
- **THEN** the Phase 1 and Phase 2 catalog operations SHALL be available

#### Scenario: Headless write server
- **WHEN** a user runs `lumenark-mcp --catalog /path/to/catalog.lumcat`
- **THEN** the MCP server SHALL start without launching any UI
- **THEN** the Phase 2 library, develop, resource, prompt, audit, and settings
  operations SHALL be available over `rmcp` stdio

#### Scenario: Reject a second headless owner
- **WHEN** a second headless server tries to open the same catalog or configuration files
- **THEN** the second server SHALL fail before catalog migration or serving requests
- **THEN** the first server SHALL retain ownership until it exits

#### Scenario: Reject an aliased headless owner
- **WHEN** two servers use symlink, hard-link, or pathname aliases for the same existing files
- **THEN** canonical paths and platform file identities SHALL map them to one lock and the second SHALL fail
- **THEN** file-backed construction SHALL acquire ownership before migration

### Requirement: Library Tools

The MCP server SHALL expose `library_search`, `library_get_image`,
`library_list_folders`, `library_create_folder`, `library_add_tags`,
`library_set_rating`, `library_set_label`, and `library_flag`. Phase 2 adds the
write operations and the list/filter data supported by the current catalog.
Camera/lens filters and search thumbnails require the explicitly tracked
metadata/rendering follow-up.

#### Scenario: Search via MCP
- **WHEN** an MCP client calls `library_search` with query "sunset rating>=4"
- **THEN** the server SHALL return matching image IDs and summary metadata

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

Phase 2 SHALL expose `develop_get_edit_graph`, `develop_apply_preset`,
`develop_create_layer`, and `develop_set_layer_param`. Every successful edit
SHALL be saved as at most one new edit-history step. `develop_export_render`
remains a rendering follow-up and SHALL NOT be represented by a placeholder.
Before history, the MCP-editable graph subset SHALL pass shared validation.
Unknown JSON fields SHALL be rejected rather than ignored.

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

### Requirement: MCP Resources

Phase 2 SHALL expose `lumenark://catalog/schema`,
`lumenark://image/{id}/edit-graph`, and `lumenark://presets`. The schema resource
SHALL describe the actual migrated database. Thumbnail resources remain a
rendering follow-up.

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
that belong to a follow-up phase instead of claiming those tools exist. Required
prompt arguments SHALL be present as non-empty strings; other supplied argument
values SHALL also be strings.

#### Scenario: List prompts
- **WHEN** an MCP client requests the prompt list
- **THEN** all three Phase 2 prompt names SHALL be returned

### Requirement: Authentication and Safety

Every Phase 2 write call whose DTO reaches a tool handler SHALL enter a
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

## ADDED Requirements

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

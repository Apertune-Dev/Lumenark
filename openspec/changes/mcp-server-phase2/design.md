# Design: MCP Server Phase 2

## State and frontend boundary

`lumenark-mcp` remains an `rmcp` frontend. A single `Mutex` protects a state
owner containing `Catalog`, `Library`, the develop/export `PresetStore`s,
pending audit finalization, and clean/committed/unknown operation tracking. Tool handlers are synchronous and never hold that
lock across an await. Every nested lock acquisition follows `state -> settings`;
the read-only check and mutation therefore cannot be overtaken by a settings
write. Session read-only tightening is atomic and occurs while the state lock is
held. Library mutations call `Library` methods, not bare catalog updates, so the
catalog, memory, and undo state change together.

Before opening or migrating a file-backed catalog, the server canonicalizes
existing paths (or canonical parents plus filenames for new files) and acquires
nonblocking advisory locks for the catalog and configured settings and preset
files. Existing files use platform-identity locks in the user cache, so symlink
and hard-link aliases cannot bypass ownership; new files use normalized path
sidecars. The same normalized paths are used for I/O. Guards live in the server
until after all catalog users drop. A second headless process using the same
files fails startup. Existing-catalog constructors are restricted to in-memory use;
file-backed embedders must use `LumenarkMcp::open`. These locks do not
control non-cooperating applications; the desktop must remain closed until it
joins the protocol or optimistic concurrency/reload is added.

The crate gains a library target so its server and configuration types can be
tested and reused by a later embedded frontend. The binary remains responsible
only for CLI parsing, logging to stderr, and serving stdio; `LumenarkMcp::open`
acquires file ownership before opening the catalog.

Develop writes use a new UI-free service command API. It loads the original
graph, applies and validates the MCP-editable subset (base/look adjustments,
nested layers, every adjustment category, curves, and mask geometry), and only
then initializes history with the original baseline before calling
`History::finish_step` and `Catalog::save_history`. Invalid operations therefore
cannot create entry 0. Repairs, lens, geometry, profiles, and plugin effects
are preserved but are not claimed to be validated in this phase. Table looks
are rejected. Preset application uses the same validator, and detailed command
outcomes distinguish `graph_changed` from `catalog_changed` and return a
created layer ID without a post-commit read. An identical graph with existing
history is a clean no-op; initializing a missing baseline still counts as a
catalog change. The API never calls
`Catalog::update_edit_graph` for an MCP edit. This phase owns no open
`ImageSession`; embedded mode must later route commands through the desktop's
open session instead of maintaining a second owner.

## Tools and data

Input/output DTOs use serde and `schemars::JsonSchema`; core domain types stay
decoupled from the protocol schema. UUIDs and enum values are validated before
mutation. Empty or duplicate ID batches, unknown IDs, invalid ratings,
non-finite or out-of-range numbers, unknown recursive JSON fields, invalid curve
invariants, non-normalized mask geometry, and unsupported mask/layer forms are
rejected. Batch responses identify partial failures instead of implying
atomicity across images. Smart rules use normalized recursive key checks so a
nested typo cannot become a match-all filter. Headless preset files use the
additive `PresetStore::load_strict`: I/O/JSON errors, unknown nested fields,
and empty/duplicate names fail startup instead of silently dropping presets.
The desktop's existing lenient loader is unchanged.

`library_search` maps structured filters to `PhotoFilter` and `Place`. The
Phase 1 text/min-rating behavior remains compatible. Query parsing for the
spec's `rating>=4` example is shared in the service layer. Camera/lens filters
are not accepted until those fields are persisted in the catalog.

`develop_apply_preset` resolves a named preset from the configured develop
preset store and applies it through the service history path. Layer creation
supports adjustment layers and validated non-AI masks. Layer parameter changes
support name, enabled, opacity, blend mode, and adjustments; plugin parameter
values need installed-manifest context and remain follow-up work. Each
successful call creates at most one history step.

## Audit and safety

A new appended catalog migration creates an audit table. Each decoded write
that reaches a handler first records a `started` attempt with transport `stdio`,
actor `local`, tool name, bounded target IDs, and bounded details. The same
record is finished once as `success`, `partial`, `error`, `rejected`, or
`unknown`; the SQL predicate prevents a second finish from replacing it. Direct
ID lookup does not depend on the latest 10,000 rows. A failed initial insert
blocks the write. Operations track clean, committed, or unknown status.
Deterministic validation errors stay clean; other service errors conservatively
become unknown, trigger library reconciliation, and poison further state access
if reconciliation fails. No-op service outcomes stay clean, including when audit
finalization fails. Post-commit and audit-finalization errors include status and
available partial results rather than advising a duplicate mutation. Deferred
batch item errors return an error response with every item result after the loop,
not an ordinary success. Read-only audit-finalization failures also report clean
structured status. Pending finalization is retried before the next write or audit
listing. After an ambiguous I/O error, retry reads the row and clears the pending
entry only when the finished outcome and bounded detail exactly match; mismatches
stay blocked. Status, deferred errors, reconciliation warnings, target notes,
and operation text have independent 128/768/768/256/2,048-character budgets.
Raw variable fields use 512 characters and ID collections 1,024, with explicit
ellipses; required counts and created-ID fields precede raw tags, names, and
values. One shared catalog helper applies these Unicode-safe field bounds and
the 4,096-character total at begin, finish, and recovery. On restart, rows left `started` are finished once as
`unknown` with explicit may-have-committed detail placed before older text so
bounding preserves the warning; success is never inferred. DTO decoding failures
inside `rmcp` occur before the handler and are outside this phase's audit
guarantee. Edit history is not a security audit log.

The headless settings default allows local stdio writes, but `--read-only` or
the operator's settings file can disable them. Rejected writes are audited. A
client can tighten `read_only` for its current session only, never loosen it or
persist it. File-backed policy and `audit_limit` are operator-only; the latter
is a default page size, while each audit request independently chooses up to
10,000 records. Settings files are read strictly and written through a synced
temporary sibling plus atomic replacement. CLI overrides stay out of the
file-backed struct. Each field records `default` or `file` provenance during
loading, with CLI/session overrides reported separately; `persisted` is true
only for values actually present in the file.

No destructive file operation is registered. Export/import are absent in this
phase, so their source-deletion and destination-overwrite options are not
exposed accidentally.

## Resources and prompts

The schema resource reads the actual migrated SQLite schema and version through
a public catalog API. The edit-graph resource and develop tool share one
serializer. The presets resource reports develop presets and built-in/user
export presets with their kind and origin. Resources use rmcp's manual
`ServerHandler` methods; prompts use static rmcp prompt responses and advertise
only workflows whose required tools exist or clearly identify follow-up steps.
Required prompt arguments are validated as non-empty strings. A well-formed
edit-graph URI for an unknown image returns `resource_not_found`; malformed
UUIDs remain `invalid_params`.

## Configuration

CLI options select the catalog, optional headless settings file, develop/export
preset files, and read-only mode. Default preset paths follow the desktop's
configuration directory; tests inject temporary paths or empty stores. Strict
preset or settings damage fails startup. The settings API exposes effective
values, persistence status, and source, but
cannot change file-backed policy, catalog/preset paths, or transport at runtime.
Its only mutation is session-local read-only tightening.

# Architecture

## High-Level Overview

Lumenark follows a **layered, modular architecture** with a strict separation
between the image processing engine, the data layer, the application logic, and
the presentation layer. This separation enables multiple frontends (desktop UI,
MCP server, CLI, future web frontend) to share the same core.

```
┌─────────────────────────────────────────────────────────────┐
│                      Frontends                              │
│  ┌──────────┐  ┌──────────────┐  ┌─────────────────────┐   │
│  │ Desktop  │  │  MCP Server  │  │  CLI (headless)     │   │
│  │ UI       │  │  (rmcp)      │  │  (lumenark-cli)     │   │
│  │ (egui)   │  │              │  │                     │   │
│  └────┬─────┘  └──────┬───────┘  └──────────┬──────────┘   │
└───────┼───────────────┼─────────────────────┼──────────────┘
        │               │                     │
┌───────▼───────────────▼─────────────────────▼──────────────┐
│              Application Layer (lumenark-services)          │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ LibrarySvc   │  │ DevelopSvc   │  │ ExportSvc        │  │
│  │ (catalog ops)│  │ (edit ops)   │  │ (render+write)   │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ ImportSvc    │  │ AISvc        │  │ TetherSvc        │  │
│  │ (ingest)     │  │ (provider    │  │ (camera ctl)     │  │
│  │              │  │  routing)    │  │                  │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└───────┼───────────────┼─────────────────────┼──────────────┘
        │               │                     │
┌───────▼───────────────▼─────────────────────▼──────────────┐
│                     Domain Layer                            │
│  ┌────────────────┐  ┌──────────────┐  ┌─────────────────┐ │
│  │ Catalog DB     │  │ Edit Graph   │  │ AI Provider     │ │
│  │ (SQLite)       │  │ (layers,     │  │ Trait + Registry│ │
│  │                │  │ masks, ops)  │  │                 │ │
│  └────────────────┘  └──────────────┘  └─────────────────┘ │
│  ┌────────────────┐  ┌──────────────┐  ┌─────────────────┐ │
│  │ Metadata       │  │ Job Queue    │  │ Plugin Host     │ │
│  │ (EXIF/IPTC/    │  │ (background  │  │ (WASM plugins)  │ │
│  │  XMP)          │  │  tasks)      │  │                 │ │
│  └────────────────┘  └──────────────┘  └─────────────────┘ │
└───────┼───────────────┼─────────────────────┼──────────────┘
        │               │                     │
┌───────▼───────────────▼─────────────────────▼──────────────┐
│                  Infrastructure Layer                       │
│  ┌────────────────┐  ┌──────────────┐  ┌─────────────────┐ │
│  │ RAW decoders   │  │ Image ops    │  │ Camera I/O      │ │
│  │ flashraw       │  │ (GPU via     │  │ libgphoto2      │ │
│  │                │  │  wgpu)       │  │ mtp-rs          │ │
│  └────────────────┘  └──────────────┘  └─────────────────┘ │
│  ┌────────────────┐  ┌──────────────┐  ┌─────────────────┐ │
│  │ Codecs         │  │ AI runtimes  │  │ File system     │ │
│  │ (JPEG/TIFF/    │  │ (tract,      │  │ watched folders │ │
│  │  PNG built in; │  │  HTTP        │  │                 │ │
│  │  HEIC/AVIF/    │  │  clients)    │  │                 │ │
│  │  WebP/JXL:     │  │              │  │                 │ │
│  │  system libs)  │  │              │  │                 │ │
│  └────────────────┘  └──────────────┘  └─────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Crate Structure

This is the authoritative crate list. Update it in the change that adds a crate.

| Crate | Responsibility | Status |
|---|---|---|
| `lumenark-core` | Domain types and edit graph, including validated revisioned photo comments. No I/O | Exists |
| `lumenark-image` | Decode photos and RAW files with built-in and system codecs (ADR-048), render on the GPU (`wgpu`) or CPU, encode | Exists |
| `lumenark-catalog` | SQLite schema, migrations, queries | Exists |
| `lumenark-services` | Workflows shared by all frontends (ADR-011), including imports from folders, watched folders, memory cards, and USB cameras, tethered sessions, and XMP sidecars | Exists |
| `lumenark-app` | Desktop frontend (egui). The only crate with UI dependencies | Exists |
| `lumenark-metadata` | EXIF/IPTC read and write. In `lumenark-image` and `lumenark-services` until then | Planned |
| `lumenark-plugin` | Reads plugins and runs them in a WebAssembly sandbox (ADR-031) | Exists |
| `lumenark-tether` | Controls cameras with libgphoto2, which it loads when needed (ADR-030). Empty on Windows | Exists |
| `lumenark-screen` | Asks the system for the color profiles of screens, and whether it converts colors itself (ADR-034, ADR-035) | Exists |
| `lumenark-people` | Finds people in photos, and their hair, skin, eyes, and other parts, blemishes of skin, red eyes, stray hairs, and also the sky, with small neural networks that are built in (ADR-045, 050) | Exists |
| `lumenark-pen` | Reads the pens and keys of drawing tablets on Wayland, where pens do not work like a mouse by themselves (ADR-043) | Exists |
| `lumenark-heif` | Reads HEIC and AVIF files. AVIF pixels, and HEIC on Linux, come from the system libheif (ADR-048) | Exists |
| `lumenark-hub` | Client for a Lumenark Hub: address, requests, events, and errors (ADR-056) | Exists |
| `lumenark-ai` | AI provider trait, registry, Ollama, hosted providers, and the list of models that can be downloaded. Local ONNX models run in `lumenark-services` | Exists |
| `lumenark-export` | Resizing, sharpening, watermarks, export presets. In `lumenark-image` and `lumenark-services` until then | Planned |
| `lumenark-mcp` | MCP server (rmcp) over stdio. Part of the app as `lumenark mcp`, and a program of its own that is only for tests | Exists |
| `lumenark-cli` | Headless CLI frontend | Planned |

**Dependency rule:** frontends → services → capability crates → core. A crate
never depends on one to its left. The services in the diagram above are modules
in `lumenark-services`. Their names there are only a sketch, and the real ones are below.

## Structure of `lumenark-services`

Each area has a file with an overview and a folder of the same name. Put new code into the area that it belongs to, and
directly into `src/` only what several areas use.

| Area | Contents |
|---|---|
| `import` | Finding, copying, and registering new photos, import jobs, USB cameras, watched folders |
| `library` | Organizing photos: search, undo, pairs, similar photos, missing files, trash, and comment workflows |
| `metadata` | Sidecars, XMP, custom fields, and the versioned comment envelope with merge/write guards |
| `develop` | Editing: session, history, layers, repairs, presets, templates, merging photos |
| `add_ons` | Looks, profiles, and plugins that users install |
| `export` | Exporting one photo or many, presets, and the queue |
| `ai` | Local models and their downloads |
| `hub` | Working with a Lumenark Hub: connecting this computer, with its key in the keychain, publishing photos to galleries, the feedback of visitors, and syncing shared projects and their files |
| `tethering` | Taking photos with a connected camera |
| `problem_report` | Logs of the last sessions, finding crashes, and the report that users can send |

## Structure of `lumenark-app`

The app has areas with a file and a folder as well. `app.rs` has the state of
the app and the window around the modules. Each module is shown by the view of its area.

| Area | Contents |
|---|---|
| `import` | Choosing and comparing new photos, the history of imports, watching a folder |
| `library` | Grid, sidebar, filter, details and comment editor, similar and missing photos |
| `develop` | Canvas, tools, and panels for editing the open photo |
| `export` | The Export module, and the galleries of a Lumenark Hub |
| `settings` | Settings, the window for them, profiles, the local Collaboration identity, and the connection to a Lumenark Hub |
| `screens` | Colors and dynamic range of screens, and the second window |
| `pen` | Pens and keys of drawing tablets |

What all areas use is directly in `src/`, such as `tasks.rs` and `background.rs` for work on other threads,
`shortcuts.rs`, `theme.rs`, and `localization.rs` with its `localization/` modules and the languages in
`locales/`. English is a part of the program, and the others are files that packages install (ADR-066).

## Key Architectural Decisions

### 1. Non-destructive editing model

- **Originals are immutable during editing.** The catalog stores file paths + content hashes.
  Only the explicit, confirmed OS-trash workflow may move them after import (ADR-036);
  virtual-folder and catalog-only operations never do.
- **Edits are data, not pixels.** Every adjustment is a node in an edit graph
  (layer stack). The graph is serialized to the catalog (SQLite) and can be
  exported to XMP sidecars.
- **Rendering is on-demand.** The preview pipeline evaluates the edit graph
  through a GPU compute pipeline (wgpu). Export re-renders at full resolution.

How `lumenark-image` renders:

1. `plan.rs` turns the edit graph into a flat list of steps and rejects edits that
   cannot be rendered yet. Both renderers run this plan.
2. `gpu/` runs it with one compute shader pass per step. The photo is uploaded once.
   Previews cover only the visible part at screen resolution. Exports are rendered in
   tiles. The desktop app usually passes in the device that draws its window, so previews
   are shown without copying them. When the user chooses a different graphics card for
   image processing (ADR-072), the app creates a second device on that card, and previews
   are read back to the CPU and uploaded to the window's device, because `wgpu` cannot
   copy textures between devices.
3. `cpu/` gives the same result without a GPU, and is the reference in tests.
4. `renderer.rs` chooses between them and falls back to the CPU on errors.

A new adjustment needs a step in `plan.rs`, an implementation in both renderers, and a
test that compares them.

### 2. Edit graph: layers as first-class citizens

Capture One's layer model is the primary editing paradigm:

```
EditGraph
├── Layer: Background (RAW decode + base development)
├── LayerGroup: "Portrait retouching"
│   ├── Layer: Exposure (+0.3 EV)     mask: subject_brush
│   ├── Layer: Skin smoothing          mask: ai_subject_skin
│   └── Layer: Eye sharpening          mask: radial_gradient × 2
├── Layer: Color grade (teal/orange)   mask: luminance_range
└── Layer: Vignette                    mask: radial_gradient (inverted)
```

Each layer has: an **operation** (exposure, color, blur, etc.), an optional
**mask** (brush, gradient, range, AI-generated), **opacity**, and a **blend mode**.
Layers can be grouped, reordered, toggled, and saved as presets.

A **node-based graph view** is an alternative to the stack view for power
users. Both show the same data.

### 3. Catalog storage

- **SQLite** (via `rusqlite`) as the catalog database. Single-file,
  portable, battle-tested, and handles millions of rows. A write-ahead log lets the
  window read while an import or a sync writes (ADR-059).
- Schema versioned with migrations. Catalog file is self-contained and
  backed up as a unit.
- The catalog also stores the version of the edit format that was used with it last, in
  `PRAGMA user_version`. If `EditGraph::CURRENT_VERSION` is higher, or a migration is pending, the
  catalog is backed up before it is opened. Increasing the version is enough for that.
- **XMP sidecars** written alongside originals for portability (opt-in
  in the settings). The catalog wins (ADR-027). Metadata of
  Lightroom/darktable is read from sidecars and photos when importing, but not
  their edits. Exports contain the metadata of the catalog, or a part of it.
- **Comment threads** are variant-scoped rows in `photo_comments`, with stable IDs,
  authors, multiline bodies, UTC creation times, revisions, and deletion tombstones
  (ADR-049). `lumenark-services` owns add/edit/delete and deterministic merges. The
  versioned `lumenark:Comments` XMP envelope carries the complete projection; automatic
  writes fail closed rather than erase unknown or newer work. Export filters out
  tombstones. The app contains only the Library editor and Collaboration settings UI.

- **Damaged catalogs** are found at the start, by reading the whole file in the background. `repair.rs` in
  `lumenark-catalog` copies all readable rows into a new catalog. If that fails, the app offers the latest good
  backup, or an empty library. The damaged file is kept.

#### Changing the database

Repairing a damaged catalog depends on its structure. When you add a step to `MIGRATIONS` in `schema.rs`, go through this
list, whether you are a person or an agent:

1. **A new table:** add it to `TABLES` in `repair.rs`, and choose what its loss means: `Own` for what somebody made, or
   `Rebuilt` for what the app can create again. `test_every_table_is_known` fails until you do
2. **A new column:** it is copied without changes in `repair.rs`. If the app cannot read a photo with an invalid value in it,
   check that `find_damage` and `remove_unreadable_photos` notice this. They use `image_from_row`
3. **Rows that belong to a photo, folder, or keyword:** use `REFERENCES`, so that nothing is left of lost ones. If only a
   trigger removes them, also remove them in `clean_up_after_loss`
4. **Rows that depend on each other in another way,** such as the current step of the history: make them consistent again in
   `salvage`
5. **Something that is sent to others or written to files:** a loss must not look like a decision of the user. See
   `leave_projects` and `clean_up_after_loss`
6. **A table without row numbers** (`WITHOUT ROWID`): an index with the other column first helps to find rows between damaged
   places
7. Add rows for the new table to the catalog in `repair/tests.rs` if one of the points 3 to 5 applies, and run
   `cargo test-crate lumenark-catalog repair`

If the catalog is ever split into several files or moved to another database, `repair.rs`, `backup.rs`, and the
requirement "Damaged Catalog" in the `library` spec have to be written again.

### 4. AI provider abstraction

All AI features route through a provider-agnostic trait. See
`docs/ai-integration.md` for the full design. Summary:

```rust
#[async_trait]
pub trait AiProvider: Send + Sync {
    fn id(&self) -> &str;
    fn capabilities(&self) -> &[AiCapability];
    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError>;
}
```

Providers are a simple built-in denoise, local ONNX models (`tract`), Ollama (local LLM
server), and hosted providers (Mistral, Anthropic, OpenAI-compatible) with keys in the keychain of the system (ADR-054). Users configure routing per capability in settings.

### 5. MCP server

The `lumenark-mcp` crate is a reusable `rmcp` frontend. Headless Phases 2 and 3
serve one catalog over stdio with one synchronized owner for the catalog,
library, and preset stores. They expose:

- **Tools:** library search/list/write operations, develop graph, preset and
  layer operations, strict rendered JPEG/PNG previews, imports in the background,
  AI edits and keywords, audit listing, and allowlisted headless settings.
- **Resources:** actual catalog schema, edit graphs, rendered JPEG thumbnails,
  and develop/export presets.
- **Prompts:** pre-built templates for culling, web-gallery, and batch-retouch
  workflows, with unavailable follow-up tools identified explicitly.

Decoded write calls that reach a handler are recorded in a persistent audit log
before handler validation or mutation. Canonical sidecar locks coordinate
headless processes, and state/settings locks have one acquisition order.
Operations track clean/committed/unknown status, reconcile uncertain library
writes or fail closed, and recover interrupted audit rows as `unknown` on
restart. Smart rules and headless presets load strictly. Library writes go
through `Library`; closed-graph develop writes validate the complete graph,
including looks, before history initialization and use the service history path.
Phase 3 rendering belongs to `lumenark-services`: it owns an image/graph
snapshot, verifies source identity, strictly decodes RAW without preview
substitution, strictly renders a bounded view through a complete-ordered-stack
repair cache in `lumenark-image`, and encodes in memory. The MCP frontend releases the
catalog state lock before blocking work, serializes active renders, validates
raw tool arguments against an explicit schema, and returns native image/blob
payloads without catalog, history, original, export, cache, or audit writes. A
JSON-span line codec validates exact render numbers before rmcp creates `Value`.
Its transport wrapper tracks outstanding IDs through response flushes, classifies
typed and raw custom render requests, measures exact JSON-RPC response frames,
and closes ambiguous or unechoable sessions instead of emitting an oversized or
invalid frame.

The app and the server are separate processes with the same catalog (ADR-055), and `lumenark mcp`
starts the server from the program of the app. `History::save` fails instead of replacing edits that
another process saved, the server reloads the library when SQLite reports other changes, and the app
follows the audit log with `AssistantWatch`, and lists its entries in a window. Imports use the same job store as the app,
and the choices for AI and imports come from its settings file (`AssistantSettings`). Export tools, HTTP
authentication, and remote confirmation are
follow-up phases. See `docs/mcp-server.md`, `docs/roadmap.md`, and
`openspec/specs/mcp-server/spec.md`.

### 6. Concurrency model

- **UI thread:** egui event loop — never blocks on I/O or compute.
- **Worker pool:** `tokio` runtime for async I/O (import, export, AI calls).
- **GPU pipeline:** `wgpu` compute shaders for ALL image operations — see
  `openspec/specs/gpu-compute/spec.md` for the full GPU compute specification.
  Supports NVIDIA (Vulkan/DX12/Metal), AMD (Vulkan/DX12/Metal), Intel
  (Vulkan/DX12/Metal/OpenGL ES), and Apple Silicon (Metal). The UI thread submits
  work without waiting for it, except for exports. A CPU fallback on multiple
  threads is used when no GPU is available.
- **Job queue:** persistent queue (SQLite-backed) for export batches, imports,
  and AI operations. Survives app restarts.

### 7. Plugin system

Plugins are WebAssembly files, which `lumenark-plugin` runs with `wasmtime` in a sandbox
(ADR-031). They add effects, which are layers. `lumenark-services` installs them and gives
their effects to `lumenark-image`. See [`plugins.md`](plugins.md) for the interface.

Export formats and AI providers as plugins are planned. They need permissions.
Not required for v1.0 but the architecture keeps the door open.

### 8. Lumenark Hub

A server that the user chose, for galleries and shared projects (ADR-056). It is optional: the catalog of each computer is
complete, and a lost connection only means that changes wait.

| Place | Contents |
|---|---|
| `lumenark-hub` | Requests, errors, limits, and the stream of events. No catalog |
| `lumenark-catalog` | `galleries.rs`, `feedback.rs`, and for shared projects `hub_projects.rs`, `hub_sync.rs`, `hub_values.rs`, `hub_files.rs`, and `hub_rights.rs` |
| `lumenark-services`, `hub` | `connection.rs` (key and setup), `gallery.rs`, `feedback.rs`, `sync.rs` (one sync), `project_watch.rs` (when to sync), `shared_files.rs`, `received_files.rs` |
| `lumenark-app` | `settings/hub_settings.rs`, `export/gallery.rs`, `library/feedback.rs`, `library/shared_projects/` |

**Records.** The Hub stores changes as a record, a field, and a payload that it does not read. All versions of Lumenark must
be able to read these payloads, so a change of their format needs a new version of it:

| `record_type` | Record | `field` | Payload |
|---|---|---|---|
| `project` | Folder | `name`, `folder` | Name, and the folder that it is in |
| `photo` | Photo | empty | File name, hash, size, format, and camera data. Without it, the photo was removed |
| `photo` | Photo | `in:<folder>`, `flag` | Whether it is in the folder, and the flag |
| `edit_graph` | Photo | `edits` | The whole edit graph, with its version |
| `rating`, `color_tag` | Photo | `rating`, `color` | Value |
| `keyword` | Photo | `keyword:<path>` | Whether the photo has it |
| `metadata_field` | Photo | `title`, `caption`, …, `custom:<field>` | Value, and the definition of a custom field |
| `comment` | Photo | `comment:<comment>` | As in ADR-049 |

**Order of a sync.** Triggers mark what changed, so changes of the app, of assistants, and those made while the Hub is off are
all found. Then:

1. Get the changes of others, and apply them where nothing changed here. The new position in the log is stored in the same
   transaction
2. Where both sides changed, keep both as a conflict. The user decides, never the sync
3. Send the other changes with fixed IDs, so that repeating a request is safe
4. Get the changes again. The Hub compares with everything after the known position, including our own changes. The position
   from an answer to sent changes must not be stored, because changes of others can be before it

Edits of others go through the history as a step with their name. The catalog itself refuses changes that a member may not
make (`hub_rights.rs`), so this also counts for assistants, pasted edits, and undo.

**Files** come from a member who has the original, through the Hub, and are checked with their hash. They are in the folder
`shared` next to the catalog. Only two things move them to the trash: the mark `delete_files` on a removal, which the Hub sets
if the owner turned on *Delete files for everyone*, and the user after their access has ended. Only the answer
`membership_ended` proves that, never a missing connection or an unknown project.

The random test in `hub/sync/tests.rs` syncs several catalogs with a simulated Hub. Run more of it with `FIRST_SEED` and
`SEEDS` after changing anything here.

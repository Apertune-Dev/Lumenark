# Design: Projects (Phase 1)

## Parts

| Part | File |
|---|---|
| `is_project` on `Folder` | `crates/lumenark-core/src/library.rs` |
| Migration v6: `is_project` column | `crates/lumenark-catalog/src/schema.rs` |
| Read/write `is_project` | `crates/lumenark-catalog/src/library.rs` |
| `create_project()` service | `crates/lumenark-services/src/library.rs` |
| Projects sidebar section | `crates/lumenark-app/src/library_sidebar.rs` |
| Project node rendering | `crates/lumenark-app/src/library_sidebar.rs` |

## Data Model

```rust
pub struct Folder {
    pub id: FolderId,
    pub parent: Option<FolderId>,
    pub name: String,
    pub rule: Option<SmartRule>,
    /// True for top-level projects. Projects are folders at the top level
    /// (parent = None) with this flag set.
    pub is_project: bool,
}
```

### Catalog Migration (v6)

```sql
ALTER TABLE folders ADD COLUMN is_project INTEGER NOT NULL DEFAULT 0;
```

### Invariants

- A project MUST have `parent_id = NULL` (top-level)
- A non-project folder CAN have `parent_id = NULL` (regular top-level folder)
- Moving a folder under a project is allowed (project contains folders)
- Moving a project under another folder is NOT allowed (projects are top-level)
- Deleting a project deletes its subfolders (CASCADE, same as folders)

## Sidebar Layout

```
[Import photos…]
─────────────────
All photos          (count)
In no folder        (count)
─────────────────
PROJECTS            [+]
  ▸ Wedding — Smith 2025
  ▸ Personal 2025
─────────────────
FOLDERS             [+]
  ▸ Trips
    ▸ Italy
─────────────────
KEYWORDS            [+]
  ▸ Places
    ▸ France
```

## Services API

```rust
impl Library {
    /// Create a top-level project. Adds a number if the name is taken.
    pub fn create_project(&mut self, catalog: &Catalog, name: &str)
        -> Result<FolderId, ServiceError>;

    /// All top-level projects, sorted by name.
    pub fn projects(&self) -> Vec<&Folder>;
}
```

## UI

- "Projects" header with "+" button (same pattern as "Folders" header)
- Project nodes rendered with a distinct icon (e.g., a folder with a star)
- Right-click context menu: Rename, Delete, New subfolder
- Drag photos onto projects (same as folders)

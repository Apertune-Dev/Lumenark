# Design: Smart Folder OR Conditions

## Parts

| Part | File |
|---|---|
| `match_any` field on `PhotoFilter` | `crates/lumenark-core/src/library.rs` |
| OR logic in `Condition::matches()` | `crates/lumenark-services/src/library.rs` |
| UI toggle in filter bar | `crates/lumenark-app/src/library_filter.rs` |

## Data Model

```rust
pub struct PhotoFilter {
    // ... existing fields ...
    /// When true, any active condition matches (OR). When false (default),
    /// all conditions must be met (AND).
    pub match_any: bool,
}
```

Serializable with `#[serde(default)]` — existing saved filters default to
`false` (AND), preserving backward compatibility.

## Matching Logic

In `Condition::matches()`:

1. The place/membership check is always ANDed (unchanged)
2. Collect each filter condition as an `Option<bool>`:
   - `None` = condition is inactive (default value, doesn't constrain)
   - `Some(true)` = condition is active and met
   - `Some(false)` = condition is active and not met
3. AND mode: all active conditions must be `Some(true)`
4. OR mode: at least one active condition must be `Some(true)`;
   if no conditions are active, match everything

### Condition Activity

| Field | Active when |
|---|---|
| `text` | non-empty after trim |
| `min_rating` | > 0 |
| `labels` | non-empty |
| `flag` | `Some` |
| `from` / `to` / `last_days` | `Some` |

## UI

A toggle in the filter bar next to the existing filter controls:
- "Match all" (default) — AND mode
- "Match any" — OR mode

Uses `egui::ComboBox` or radio buttons. The setting is part of `PhotoFilter`
and persists with smart folder rules.

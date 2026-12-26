# Design: Wire AI Capabilities to UI

## Parts

| Part | File |
|---|---|
| TaskResult::AiTagged variant | `crates/lumenark-app/src/tasks.rs` |
| PhotoAction::AutoTag variant | `crates/lumenark-app/src/library_view.rs` |
| "Auto-Tag" button | `crates/lumenark-app/src/library_details.rs` |
| start_auto_tag() method | `crates/lumenark-app/src/app.rs` |
| Result handling | `crates/lumenark-app/src/app.rs` |

## Auto-Tagging Flow

```
User selects photos → clicks "Auto-Tag"
  → for each photo:
      load thumbnail (RgbaImage)
      encode as PNG bytes
      create AiRequest { capability: AutoTagging, image: Some(png) }
      look up provider from routing["auto_tagging"]
      provider.run(request) on background thread
  → TaskResult::AiTagged { image_id, result }
  → on success: create/assign keywords in catalog
  → on error: show error in status bar
```

## TaskResult Addition

```rust
/// AI auto-tagging result for one photo.
AiTagged {
    id: ImageId,
    result: Result<Vec<String>, TaskError>,
},
```

## PhotoAction Addition

```rust
/// Auto-tag the selected photos using the assigned AI provider.
AutoTag,
```

## Provider Lookup

```rust
let key = "auto_tagging"; // snake_case of AiCapability::AutoTagging
let provider_id = settings.ai.routing.get(key)?;
let provider = ai_registry.get(provider_id)?;
```

## Cloud Warning

Before starting, check if the provider `is_remote()`. If so and the user hasn't
acknowledged the cloud warning, show an error directing them to Settings.

## Keyword Application

For each returned tag:
1. Check if keyword exists (by name)
2. If not, create it (supporting "Parent/Child" hierarchy)
3. Assign to the photo via `catalog.add_keyword(keyword_id, &[image_id])`

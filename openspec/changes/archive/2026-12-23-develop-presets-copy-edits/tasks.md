# Tasks: Develop Presets and Copy/Paste Edits

## 1. Core: Category-Filtered Adjustments

- [ ] 1.1 Add `Adjustments::selective_copy(&self, categories) -> Self` in `adjustments.rs`
- [ ] 1.2 Add `Adjustments::apply_selective(&mut self, source, categories)` in `adjustments.rs`
- [ ] 1.3 Add `Adjustments::non_neutral_categories(&self) -> Vec<AdjustmentKind>`
- [ ] 1.4 Add tests for selective copy/apply

## 2. Services: Preset Types and Storage

- [ ] 2.1 Create `crates/lumenark-services/src/develop_preset.rs`
- [ ] 2.2 Define `DevelopPreset` struct (name, categories, adjustments)
- [ ] 2.3 Define `CopiedAdjustments` struct (categories, adjustments)
- [ ] 2.4 Define `PresetStore` with load/save/add/remove/find
- [ ] 2.5 Add `apply_preset_to_graph()` and `paste_to_graph()` functions
- [ ] 2.6 Add `copy_from_graph()` to create CopiedAdjustments from an EditGraph
- [ ] 2.7 Export from `lib.rs`
- [ ] 2.8 Add tests

## 3. App: Copy/Paste Shortcuts

- [ ] 3.1 Add `CopyAdjustments`, `CopyAdjustmentsSelective`, `PasteAdjustments` to `ShortcutAction`
- [ ] 3.2 Add default bindings (Ctrl+C, Ctrl+Shift+C, Ctrl+V)
- [ ] 3.3 Add `copied_adjustments: Option<CopiedAdjustments>` field to `LumenarkApp`
- [ ] 3.4 Handle copy shortcut in Develop (copy from current session's graph.base)
- [ ] 3.5 Handle paste shortcut in Develop (paste onto current session's graph.base, save)
- [ ] 3.6 Show status message on copy/paste

## 4. App: Presets Panel

- [ ] 4.1 Add `PresetStore` field to `LumenarkApp`, load on startup
- [ ] 4.2 Add presets section to Develop module (panel or tab)
- [ ] 4.3 "Save current as preset…" with name input
- [ ] 4.4 Click preset to apply to current photo
- [ ] 4.5 Delete preset button
- [ ] 4.6 Save PresetStore when presets change

## 5. App: Library Batch Operations

- [ ] 5.1 Add `PhotoAction::PasteAdjustments` variant
- [ ] 5.2 Add `PhotoAction::ApplyPreset(String)` variant
- [ ] 5.3 Add context menu items (visible when clipboard/presets available)
- [ ] 5.4 Implement batch paste as background task
- [ ] 5.5 Implement batch apply preset as background task

## 6. Polish

- [ ] 6.1 Update `docs/roadmap.md`
- [ ] 6.2 Run `cargo fmt --all -- --check`
- [ ] 6.3 Run `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] 6.4 Run `cargo test --workspace --all-targets`

## Archived

Everything was implemented, but the tasks were never ticked off.

# Tasks: Global Watermark

- [x] Create OpenSpec change
- [x] Add `WatermarkSettings { enabled, config }` to Settings (serde) + Default
- [x] Consolidate project dialog watermark state into a `WatermarkConfig`
- [x] Add shared `ui_watermark_fields()` helper (text, position, size, opacity, color)
- [x] Add `Settings::ui_watermark()` + "Watermark" section in the Settings window
- [x] Add `current_watermark()` / `resolve_watermark()`: project watermark overrides global
- [x] Use `current_watermark()` in single + mass export
- [x] Tests: resolution order (project over global, global fallback, none) + settings persistence
- [x] Update roadmap + text-watermark deferred list

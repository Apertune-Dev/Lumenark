# Tasks

## Specification and design

- [x] Inspect existing template, preset-store, file-exchange, and UI patterns
- [x] Add and strictly validate the proposal, design, tasks, and presets delta spec

## Service workflow

- [x] Add the versioned `.lumtemplate` envelope and template-file error type
- [x] Implement bounded, eager, all-or-nothing import validation and conflict renaming
- [x] Implement validated atomic export for one or all templates
- [x] Add focused round-trip, validation, conflict, mask, and failure-preservation tests

## Desktop UI

- [x] Add always-available Import and enabled Export all/Manage actions
- [x] Add per-template Export, Export all, and Import to the manager without changing Develop presets
- [x] Add sanitized file pickers, persistence, status, errors, and mask-review guidance

## Documentation and verification

- [x] Update the roadmap and related template documentation; confirm no dependency or NOTICE change is needed
- [x] Run formatting, Clippy, full workspace tests, strict OpenSpec validation, NOTICE/packaging checks, and diff review
- [x] Obtain an independent read-only review, fix export-size and conflict-suffix findings, and receive approval on re-review

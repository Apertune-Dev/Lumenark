## Specification and design

- [x] Inspect the existing Lensfun parser, correction pipeline, persistence, backup, and UI patterns
- [x] Add and strictly validate the proposal, design, tasks, and develop delta spec

## Profile parsing and registry

- [x] Add strict, bounded-input-compatible Lensfun XML import validation for every supported calibration model
- [x] Add a separate imported-profile registry with owned search choices, origin markers, conservative matching, and conflict naming
- [x] Add focused parser, matching, interpolation, and name-conflict tests

## Service workflow

- [x] Implement complete gzip reading, DOM and library size limits, content hashing, no-clobber persistence, duplicate repair, and fail-closed reloads
- [x] Integrate valid imported profiles with photo loading and `ImageSession` lens selection
- [x] Include validated lens-profile files in add-on backup and safe restore
- [x] Add service tests for round-trips, failures, duplicates, reload, and backup safety

## Desktop UI

- [x] Add the Lens-tab Import action, file filters, background tasks, spinner, imported list markers, and status/error reporting
- [x] Preserve transient panel reset behavior and existing manual correction controls

## Documentation and verification

- [x] Update the roadmap and related lens/backup documentation; confirm no dependency changes and regenerate NOTICE for the embedded Lensfun README
- [x] Run formatting, Clippy, full workspace tests, strict OpenSpec validation, NOTICE/packaging checks, and diff review
- [x] Obtain an independent read-only review and address its findings
- [x] Record the remaining real-desktop test with a lens absent from the bundled database

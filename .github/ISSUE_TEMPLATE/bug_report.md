---
name: Bug report
about: Report a crash, incorrect behavior, or data safety issue
title: "[Bug]: "
labels: ["bug", "needs-triage"]
assignees: ""
---

## Description

<!-- What happened? What did you expected to happen instead? -->

## Steps to reproduce

1. <!-- First step -->
2. <!-- Second step -->
3. <!-- ... -->

## Expected behavior

<!-- What should have happened? -->

## Actual behavior

<!-- What actually happened? Include error messages if any. -->

## Environment

- **OS:** <!-- e.g. Fedora 45, Windows 11, macOS 15 -->
- **GPU:** <!-- e.g. NVIDIA RTX 5070, AMD RX 7900, Intel Arc, Apple M3, none -->
- **Lumenark version:** <!-- e.g. 1.0.0-alpha1, or commit hash -->
- **Install method:** <!-- e.g. cargo install, pre-built binary, built from source -->

## Photo details (if applicable)

- **Format:** <!-- e.g. CR3, NEF, ARW, DNG, JPEG, TIFF -->
- **Camera:** <!-- e.g. Canon EOS R5, Nikon Z6, Sony A7 IV -->
- **File size:** <!-- e.g. 45 MB -->
- **Resolution:** <!-- e.g. 8192 x 5464 -->

## Logs

<!--
Run with `RUST_LOG=debug cargo run -p lumenark-app` and paste relevant
log lines here. Remove any personal information (file paths, names).
-->

```
<!-- paste logs here -->
```

## Data safety

<!-- If this bug could affect your original files or catalog, describe the risk. -->
- [ ] Original files were NOT modified
- [ ] Catalog database was NOT corrupted
- [ ] This bug involves potential data loss or corruption

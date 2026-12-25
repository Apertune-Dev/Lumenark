## Specification

- [x] Record the audit findings and approve guidance plus remediation scope
- [x] Define generated NOTICE, release inclusion, and verification requirements
- [x] Incorporate independent-review findings for provenance, unsafe paths, multi-application archives, CI aggregation, installer scope, archive aliases, and SRPM coverage

## Inventory and guidance

- [x] Add the pinned `cargo-about` configuration and deterministic NOTICE generator
- [x] Generate the root `NOTICE` for runtime crates, bundled assets, standard crate files, and reviewed additional notices
- [x] Preserve generated upstream whitespace with a narrow `.gitattributes` exception instead of normalizing license texts
- [x] Require per-crate reviewed provenance for canonical fallbacks and validate every harvested source path, rejecting symlink escapes, external ownership, and unreviewed legacy encodings
- [x] Update `AGENTS.md` with NOTICE preservation and redistribution responsibilities
- [x] Update `docs/dependencies.md` with tooling, scope, installer locations, and special obligations

## Release packaging

- [x] Include `NOTICE` in cargo-dist archives alongside the automatic root `LICENSE`
- [x] Include `LICENSE` and `NOTICE` in macOS application resources before signing
- [x] Install `LICENSE` and `NOTICE` in the RPM license directory and `%files`
- [x] Stage the SRPM root license pair and add Fedora SRPM extraction with embedded-source `--single-root` verification
- [x] Add exact, idempotent shell, PowerShell, and Homebrew installer customizations with a `--check` mode and mixed-marker rejection
- [ ] Execute the global installer customization and verification in the release workflow and resolve any resulting findings

## Verification

- [x] Add generator, package-check, and installer fixtures with local tests (42 tests)
- [x] Add a pinned-tool CI freshness job and include it in the required `all` aggregate
- [x] Add independent exact-path checks for every application archive and isolated extraction directories
- [x] Reject archive aliases, duplicate members, non-regular ZIP files, multi-root npm packages, and mixed installer markers
- [x] Run fresh generation twice, all Python tests, `dist plan`, real Linux archive checks, macOS layout checks, and RPM/SRPM staging checks
- [ ] Reverify source/global artifacts after the `NOTICE` commit and run actual RPM/SRPM/global-installer CI
- [ ] Execute or manually record shell, PowerShell, and Homebrew installer runtime checks in `docs/release-checklist.md`
- [x] Run formatting, workspace clippy, all workspace tests, OpenSpec validation, workflow parsing, and `git diff --check` after the final edits
- [x] Obtain independent re-review and resolve every finding

Local evidence includes fresh generation, real Linux archives rebuilt after
reconciling with `origin/main` at `55afce9`, a macOS bundle-layout check with mock
signing/archive tools, and RPM/SRPM staging checks. The checklist auto-merged while
retaining both the newer `main` items and the notice items. Actual RPM/SRPM execution
remains for CI. Global generation and installer customization were executed, but
cargo-dist source archives read `HEAD`, so complete source/global verification must
be repeated after the `NOTICE` commit and in CI. Shell, PowerShell, and Homebrew
installers have not been executed locally or by the current workflow: the workflow
is the authoritative static artifact check, while runtime verification remains a
platform/manual item in `docs/release-checklist.md`. Earlier parallel runs produced
an intermittent `lumenark-image` GPU SIGSEGV; the final reconciled parallel suite
passed. No related Rust test or renderer code was changed in this packaging branch.

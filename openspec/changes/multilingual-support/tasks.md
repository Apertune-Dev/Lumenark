# Tasks: Multilingual Support

## Specification and review assumptions

- [x] Define translatable app-owned UI text, language selection, OS matching, final English fallback, catalog validation, and layout requirements
- [x] Record that this proposal supplies localization infrastructure and a complete English source catalog; it does not assume an unnamed production translation
- [x] Record that language is local to the user/computer and excluded from settings profiles and `.lumprofile` files, so default profiles cannot override it
- [x] Record that **Reset interface** restores **System default**, with direct re-resolution in the reset path and persistence after restart
- [x] Record that OS matching is refreshed at startup or when **System default** is selected again
- [x] Record that native/toolkit/plugin-owned text, right-to-left mirroring, and locale-specific number/date formats are outside this change
- [ ] Review and approve the proposal and deltas before implementation; select the first production translation catalogs separately when reviewed translations are available

## 1. Message infrastructure

- [ ] Add the app-owned message registry, stable message IDs, named argument handling, and bundled catalog loader in `lumenark-app`
- [ ] Add the complete English source catalog and per-message active-language → English fallback, using the source catalog's plural/select rules
- [ ] Use the proposed Fluent format after selecting and reviewing the exact Rust crates; update `docs/dependencies.md`, licensing notes, and NOTICE as required
- [ ] Store status messages and other localization-dependent cached text as message IDs plus arguments or presentation-neutral descriptors; key or invalidate remaining caches by language
- [ ] Add tests for registry coverage, Unicode, argument ordering, plural/select messages, source-locale fallback formatting, partial catalogs, and English fallback

## 2. Local preference and OS matching

- [ ] Add the backward-compatible `System` / `Explicit(tag)` language preference to local `Settings`, defaulting a missing field to `System` and retaining existing damaged-settings recovery
- [ ] Exclude the preference from profile save (`WITHOUT`) and export/import (`LOCAL`), and enforce apply-time filtering or explicit preservation for legacy/default profiles, switches, changed-profile checks, direct `Settings` apply callers, and Undo snapshots
- [ ] Implement catalog registration with normalized BCP 47 tags and autonyms; keep English always available but only as the final fallback after all OS preferences fail
- [ ] Implement exact and progressively less specific matching, ordered OS preferences, unavailable-explicit fallback without rewriting the stored preference, and English fallback
- [ ] Implement the specified Linux `LC_ALL`/`LC_MESSAGES`/`LANG`/`LANGUAGE` precedence, macOS preferred languages, and Windows preferred UI languages
- [ ] Add the required direct target-specific dependencies/features for the existing macOS and Windows platform crates, with small documented lint-compliant wrappers for foreign calls
- [ ] Bootstrap English and resolve the local language before app-owned startup errors or native filter labels are shown
- [ ] Resolve at startup, explicit selection, **System default** re-selection, backup restoration, and reset; preserve the current catalog without an OS read during profile-only switches and Undo, and call the shared helper directly from `reset_interface`
- [ ] Test old and damaged settings, explicit persistence, unavailable saved catalogs, legacy profiles containing language, language changes before Undo, OS changes before profile-only switches versus restarts, reset followed by restart, regional matching, ordered preferences with English installed, conflicting Linux variables, `C`/`POSIX`, and detection failure

## 3. Settings and reset

- [ ] Add the Language selector to the General settings page with **System default**, English, autonyms, and effective-language/fallback helper text
- [ ] Apply changes immediately without resetting the open photo, selection, edits, running jobs, settings page, or scroll positions
- [ ] Test stored-preference preservation and effective-catalog behavior separately for in-process profile switches/Undo versus default-profile startup, including an OS language change between runs
- [ ] Make **Reset interface** restore **System default**, directly re-resolve and repaint, update its confirmation text, and test immediate reset plus stored-preference survival and normal OS resolution after restart with a default profile

## 4. Catalog safety and validation

- [ ] Add automated checks for malformed syntax, duplicate/unknown IDs, missing English registry entries, and named-argument mismatches
- [ ] Allow valid target-language plural categories and incomplete non-English catalogs
- [ ] Make a broken non-English catalog unavailable without preventing startup; log the problem and retain English
- [ ] Test that adding a catalog requires no widget or service changes

## 5. Migrate desktop UI areas and generated text

- [ ] Migrate the application shell, window-title suffixes, app-supplied native-dialog labels, startup errors, menus, About, status/error presentation, and Settings
- [ ] Separate stable page/widget/scroll-area IDs from localized labels, starting with Settings navigation
- [ ] Migrate Library and Import views, dialogs, tooltips, and status messages
- [ ] Migrate Develop panels, tools, tabs, and errors; convert history steps to structured descriptors and format them in the app
- [ ] Migrate Export and Print views, presets, progress, and errors
- [ ] Migrate the remaining Backup, Color, Pen, Collaboration, AI, Hub, Codec, Plugin, and Shortcut settings and dialogs; leave plugin-provided content under plugin control
- [ ] Inventory displayed errors; map structured errors to stable app messages and use localized generic wrappers with identified technical details for unstructured diagnostics
- [ ] Audit every desktop UI area for remaining point-of-use app-owned UI literals and localization-dependent caches

## 6. Layout, fonts, and input

- [ ] Make labels and settings navigation wrap or scroll so long translations remain reachable at minimum window size and 200 percent text
- [ ] Preserve the selected settings page and scroll position across language changes; never use translated labels as widget identities
- [ ] Verify font coverage for every shipped catalog; review and document any new font asset and its NOTICE requirements
- [ ] Keep shortcut actions bound to stable IDs and test that translated labels do not change their keys or gestures
- [ ] Do not ship a catalog as supported for a right-to-left or regional-format locale until the separate follow-up design is implemented

## 7. Verification and documentation

- [ ] Add or update contributor documentation for message IDs, translator context, catalog structure, placeholder rules, structured descriptors, and adding a reviewed language
- [ ] Test visible history, status text, structured and unstructured errors, Settings navigation, and scroll state after a language change
- [ ] Test app-owned startup/native labels and English bootstrap failure behavior
- [ ] Manually verify OS-language defaults and fallback on Linux, macOS, and Windows
- [ ] Manually review every production translation and its long/non-Latin layout at minimum window size and 200 percent text
- [ ] Run `cargo fmt --all -- --check`
- [ ] Run `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] Run `cargo test --workspace --all-targets`
- [ ] Run `python3 scripts/check_docs.py`
- [ ] Update `docs/roadmap.md` with the implemented status and any remaining language-specific gaps, then archive this change with its merged deltas

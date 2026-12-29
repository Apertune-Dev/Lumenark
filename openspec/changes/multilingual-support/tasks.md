# Tasks: Multilingual Support

## Specification and review assumptions

- [x] Define translatable app-owned UI text, language selection, OS matching, final English fallback, catalog validation, and layout requirements
- [x] Review and approve the proposal and deltas for implementation
- [x] Limit the European list to official/de facto national languages; exclude regional/minority-only languages, dependent territories, constructed languages, and unlisted dialects or script variants
- [x] Rank the non-European top 15 by total speakers using the current Ethnologue (2026) table republished by Wikipedia; treat Turkish and Russian as European and count each language once
- [x] Allow unreviewed AI-assisted catalogs only with the visible **AI draft** label; after native review retain permanent AI origin with **AI-assisted · reviewed**, and never falsely claim review or production readiness
- [x] Include RTL layout and bidirectional text work before affected catalogs are presented as supported, while preserving fixed docks, module-switcher geometry, and switch knob/text placement
- [x] Separate permanent catalog origin, current native-review status, and technical availability; technically validated AI drafts may be visible before native review, with post-review labels defined
- [x] Define the complete origin/review/technical matrix: English is `english-source` + `reviewed` + `validated` with label **Source**, validated human-unreviewed catalogs are **Unreviewed**, unvalidated catalogs are hidden, and other English-source combinations are invalid
- [x] Require AI-output, catalog, font, source-data, and vendor provenance plus redistribution/commercial-output, About-credit, dependency, and NOTICE review before bundling or archiving
- [x] Record that language is local to the user/computer and excluded from settings profiles and `.lumprofile` files, so default profiles cannot override it
- [x] Record that **Reset interface** restores **System default**, with direct re-resolution in the reset path and persistence after restart
- [x] Record that OS matching is refreshed at startup or when **System default** is selected again
- [x] Record that native/toolkit/plugin-owned text and locale-specific number/date formats are outside this change

## Approved catalog scope

The country set follows the sovereign-state table in [Nations Online — European Languages by Countries](https://www.nationsonline.org/oneworld/european_languages.htm): Albania, Andorra, Austria, Belarus, Belgium, Bosnia and Herzegovina, Bulgaria, Croatia, Cyprus, Czech Republic, Denmark, Estonia, Finland, France, Germany, Greece, Hungary, Iceland, Ireland, Italy, Latvia, Liechtenstein, Lithuania, Luxembourg, North Macedonia, Malta, Moldova, Monaco, Montenegro, Netherlands, Norway, Poland, Portugal, Romania, Russia, San Marino, Serbia, Slovakia, Slovenia, Spain, Sweden, Switzerland, Turkey, Ukraine, United Kingdom, and Vatican City. Dependent territories and regional-only official languages are excluded. Kosovo is not in that table, but Albanian and Serbian are already included. Caucasus countries and Kazakhstan are not in the cited table and are not silently added.

The non-European ranking uses the current [Ethnologue (2026) table republished by Wikipedia](https://en.wikipedia.org/wiki/List_of_languages_by_total_number_of_speakers), which cautions that language/dialect boundaries and second-language counts affect rankings. European national languages are removed, Turkish is treated as European, and each language is counted once. All non-English catalogs below have status **AI draft — unreviewed**. English is the complete source catalog.

### European national catalogs (40 catalogs, 39 languages)

| Tag | Language / autonym | Unicode script / variant / direction | Notes |
|---|---|---|---|
| `sq` | Albanian / Shqip | Latn / LTR | AI draft |
| `ca` | Catalan / Català | Latn / LTR | AI draft; national in Andorra |
| `de` | German / Deutsch | Latn / LTR | AI draft |
| `be` | Belarusian / Беларуская | Cyrl / LTR | AI draft |
| `ru` | Russian / Русский | Cyrl / LTR | AI draft |
| `nl` | Dutch / Nederlands | Latn / LTR | AI draft |
| `fr` | French / Français | Latn / LTR | AI draft |
| `bs` | Bosnian / Bosanski | Latn / LTR | AI draft |
| `hr` | Croatian / Hrvatski | Latn / LTR | AI draft |
| `sr` | Serbian / Српски | Cyrl / LTR | AI draft; script variants need review |
| `bg` | Bulgarian / Български | Cyrl / LTR | AI draft |
| `el` | Greek / Ελληνικά | Grek / LTR | AI draft |
| `tr` | Turkish / Türkçe | Latn / LTR | AI draft; treated as European |
| `en` | English / English | Latn / LTR | **Source**; origin `english-source`, review `reviewed`, technical `validated`; label **Source** |
| `cs` | Czech / Čeština | Latn / LTR | AI draft |
| `da` | Danish / Dansk | Latn / LTR | AI draft |
| `et` | Estonian / Eesti | Latn / LTR | AI draft |
| `fi` | Finnish / Suomi | Latn / LTR | AI draft |
| `sv` | Swedish / Svenska | Latn / LTR | AI draft |
| `hu` | Hungarian / Magyar | Latn / LTR | AI draft |
| `is` | Icelandic / Íslenska | Latn / LTR | AI draft |
| `ga` | Irish / Gaeilge | Latn / LTR | AI draft |
| `it` | Italian / Italiano | Latn / LTR | AI draft |
| `lv` | Latvian / Latviešu | Latn / LTR | AI draft |
| `lt` | Lithuanian / Lietuvių | Latn / LTR | AI draft |
| `lb` | Luxembourgish / Lëtzebuergesch | Latn / LTR | AI draft |
| `mk` | Macedonian / Македонски | Cyrl / LTR | AI draft |
| `mt` | Maltese / Malti | Latn / LTR | AI draft |
| `ro` | Romanian/Moldovan / Română | Latn / LTR | AI draft; `ro-MD` and `mo` use this catalog |
| `cnr` | Montenegrin / Crnogorski | Latn / LTR | AI draft |
| `nb` | Norwegian Bokmål / Norsk bokmål | Latn / LTR | AI draft; `no` aliases to `nb` |
| `nn` | Norwegian Nynorsk / Nynorsk | Latn / LTR | AI draft |
| `pl` | Polish / Polski | Latn / LTR | AI draft |
| `pt` | Portuguese / Português | Latn / LTR | AI draft |
| `sk` | Slovak / Slovenčina | Latn / LTR | AI draft |
| `sl` | Slovenian / Slovenščina | Latn / LTR | AI draft |
| `es` | Spanish / Español | Latn / LTR | AI draft; regional languages not added for Spain |
| `rm` | Romansh / Rumantsch | Latn / LTR | AI draft |
| `uk` | Ukrainian / Українська | Cyrl / LTR | AI draft |
| `la` | Latin / Latina | Latn / LTR | AI draft; Vatican |

### Top 15 non-European catalogs by total speakers

| Outside rank | World rank | Tag | Language / autonym | Unicode script / variant / direction | Total speakers (millions) |
|---|---:|---|---|---|---:|
| 1 | 2 | `zh` | Mandarin Chinese / 中文（简体） | Hans / Simplified / LTR | 1,183 |
| 2 | 3 | `hi` | Hindi / हिन्दी | Deva / LTR | 611 |
| 3 | 5 | `ar` | Modern Standard Arabic / العربية | Arab / RTL | 335 |
| 4 | 7 | `bn` | Bengali / বাংলা | Beng / LTR | 274 |
| 5 | 9 | `id` | Indonesian / Bahasa Indonesia | Latn / LTR | 255 |
| 6 | 10 | `ur` | Urdu / اردو | Arab / RTL | 246 |
| 7 | 13 | `ja` | Japanese / 日本語 | Jpan / LTR | 126 |
| 8 | 14 | `pcm` | Nigerian Pidgin / Naijá | Latn / LTR | 121 |
| 9 | 15 | `arz` | Egyptian Arabic / مصرى | Arab / RTL | 118 |
| 10 | 16 | `mr` | Marathi / मराठी | Deva / LTR | 99 |
| 11 | 17 | `vi` | Vietnamese / Tiếng Việt | Latn / LTR | 97 |
| 12 | 18 | `te` | Telugu / తెలుగు | Telu / LTR | 96 |
| 13 | 19 | `sw` | Swahili / Kiswahili | Latn / LTR | 95 |
| 14 | 20 | `ha` | Hausa / Harshen Hausa | Latn / LTR | 94 |
| 15 | 22 | `pnb` | Western Punjabi / پنجابی (Shahmukhi) | Arab / Shahmukhi / RTL | 90 |

Every entry in this second table is an **AI draft — unreviewed**. Mandarin uses Simplified Chinese, Hausa uses Latin rather than Ajami, and Western Punjabi uses Shahmukhi rather than Eastern Punjabi/Gurmukhi. These initial script choices require native review and do not claim to cover every variety.

**Total: 54 languages in 55 catalogs — 40 European catalogs including English and two Norwegian written standards, plus 15 non-European catalogs. There are 54 AI-assisted draft catalogs and one English source catalog.**

## 1. Message infrastructure

- [x] Add the app-owned message registry, stable message IDs, named argument handling, and bundled catalog loader in `lumenark-app`
- [ ] Add the complete English source catalog and per-message active-language → English fallback, using the source catalog's plural/select rules
- [x] Use the proposed Fluent format after selecting and reviewing the exact Rust crates; update `docs/dependencies.md`, licensing notes, and NOTICE as required
- [ ] Store status messages and other localization-dependent cached text as message IDs plus arguments or presentation-neutral descriptors; key or invalidate remaining caches by language
- [ ] Add tests for registry coverage, Unicode, argument ordering, plural/select messages, source-locale fallback formatting, partial catalogs, and English fallback

## 2. Local preference and OS matching

- [x] Add the backward-compatible `System` / `Explicit(tag)` language preference to local `Settings`, defaulting a missing field to `System` and retaining existing damaged-settings recovery
- [x] Exclude the preference from profile save (`WITHOUT`) and export/import (`LOCAL`), and enforce apply-time filtering or explicit preservation for legacy/default profiles, switches, changed-profile checks, direct `Settings` apply callers, and Undo snapshots
- [ ] Implement catalog registration with normalized BCP 47 tags, autonyms, Unicode scripts, optional variants, directions, permanent origins, current review statuses, technical statuses, and aliases (`no` → `nb`, `cmn` → `zh`, `mo` → `ro`); keep English always available but only as the final fallback after all OS preferences fail
- [x] Implement exact and progressively less specific matching, ordered OS preferences, unavailable-explicit fallback without rewriting the stored preference, and English fallback
- [x] Implement the specified Linux `LC_ALL`/`LC_MESSAGES`/`LANG`/`LANGUAGE` precedence, macOS preferred languages, and Windows preferred UI languages
- [x] Add the required direct target-specific dependencies/features for the existing macOS and Windows platform crates, with small documented lint-compliant wrappers for foreign calls
- [x] Bootstrap English and resolve the local language before app-owned startup errors or native filter labels are shown
- [x] Resolve at startup, explicit selection, **System default** re-selection, backup restoration, and reset; preserve the current catalog without an OS read during profile-only switches and Undo, and call the shared helper directly from `reset_interface`
- [ ] Test old and damaged settings, explicit persistence, unavailable saved catalogs, legacy profiles containing language, language changes before Undo, OS changes before profile-only switches versus restarts, reset followed by restart, registered aliases, regional matching, ordered preferences with English installed, conflicting Linux variables, `C`/`POSIX`, and detection failure

## 3. Settings and reset

- [x] Add the Language selector to the General settings page with **System default**, English, autonyms, effective-language/fallback helper text, and the complete origin/review/technical label matrix (**Source**, **AI draft**, **AI-assisted · reviewed**, **Unreviewed**, or **Reviewed**); hide technically unvalidated catalogs independently of native-review status
- [x] Apply changes immediately without resetting the open photo, selection, edits, running jobs, settings page, or scroll positions
- [ ] Test stored-preference preservation and effective-catalog behavior separately for in-process profile switches/Undo versus default-profile startup, including an OS language change between runs
- [ ] Make **Reset interface** restore **System default**, directly re-resolve and repaint, update its confirmation text, and test immediate reset plus stored-preference survival and normal OS resolution after restart with a default profile

## 4. Catalog safety and validation

- [x] Select `crates/lumenark-app/src/locales/` and Fluent `.ftl` as the bundled catalog location and format, and define every catalog as untrusted input
- [x] Define the AI catalog provider as the producing agent, require its provenance report through `provenance.md` and `AGENTS.md`, and keep unclear model/output rights as a bundling blocker
- [x] Reject malicious literal and Fluent-escaped control, format, private-use, unassigned, noncharacter, separator, and bidi input with the contextual lexer before parsing, and reject malformed or over-limit ASTs before bundle construction, while preserving legitimate Unicode and ZWNJ/ZWJ shaping
- [x] Enforce the normative raw-source, UTF-8, nesting, AST-pattern, ABNF canonical-header, tag/autonym/metadata, identifier, and bounded-diagnostic limits in `design.md`; reject a malicious optional catalog as a whole and retain English
- [x] Apply the raw byte limit before source `String` allocation, use `include_bytes!` with fallible UTF-8 decoding and one `FluentResource` parse, and validate the same runtime AST added to the bundle; bound parser allocation dimensions and parser/AST/resolver recursion as specified
- [x] Add adversarial rejection tests and legitimate non-Latin/combining-mark/emoji/CJK/ZWNJ/ZWJ acceptance tests, including exact limit/limit-plus-one cases, backslash parity, `\{` and unknown escapes, malformed hex, surrogates, out-of-range scalars, no recursive decoding, bounded diagnostics, and proof that rejected catalogs never become available
- [x] Differential-test every accepted escape form against actual `FluentBundle` formatting so parser/runtime decoder disagreement or U+FFFD substitution can never pass as valid text
- [x] Add automated checks for malformed syntax, duplicate/unknown IDs, missing English registry entries, named-argument mismatches, and missing origin, review, technical, script, variant, or direction metadata
- [x] Require permanent origin and current review/technical markers in registry metadata and file headers; show **AI draft** only for unreviewed AI-assisted catalogs and **AI-assisted · reviewed** after native review
- [x] Validate the complete origin/review/technical matrix, including English as `english-source` + `reviewed` + `validated` with label **Source**, validated human-unreviewed as **Unreviewed**, hidden unvalidated catalogs, and rejection of every other English-source combination
- [x] Allow valid target-language plural categories and incomplete non-English catalogs
- [x] Make a broken non-English catalog unavailable without preventing startup; log the problem and retain English
- [x] Test that adding a catalog requires no widget or service changes

## 5. Migrate desktop UI areas and generated text

- [ ] Migrate the application shell, window-title suffixes, app-supplied native-dialog labels, startup errors, menus, About, status/error presentation, and Settings
- [x] Separate stable page/widget/scroll-area IDs from localized labels, starting with Settings navigation
- [x] Migrate Library and Import views, dialogs, tooltips, and status messages
- [x] Migrate Develop panels, tools, tabs, and errors; convert history steps to structured descriptors and format them in the app
- [ ] Migrate Export and Print views, presets, progress, and errors
- [ ] Migrate the remaining Backup, Color, Pen, Collaboration, AI, Hub, Codec, Plugin, and Shortcut settings and dialogs; leave plugin-provided content under plugin control
- [ ] Inventory displayed errors; map structured errors to stable app messages and use localized generic wrappers with identified technical details for unstructured diagnostics
- [ ] Audit every desktop UI area for remaining point-of-use app-owned UI literals and localization-dependent caches

## 6. Layout, fonts, and input

- [ ] Make labels and settings navigation wrap or scroll so long translations remain reachable at minimum window size and 200 percent text
- [ ] Preserve the selected settings page and scroll position across language changes; never use translated labels as widget identities
- [ ] Verify font coverage for every shipped catalog; review and document any new font asset and its NOTICE requirements
- [ ] Keep shortcut actions bound to stable IDs and test that translated labels do not change their keys or gestures
- [ ] Implement catalog-declared text direction and mirror appropriate Settings navigation and other non-fixed layouts without changing stable widget identities or open work; keep fixed docks, module-switcher location/order, and switch knob/text placement unchanged
- [ ] Pursue an upstream-first central `epaint`/`egui` bidi patch, with `egui_dock` and menu patches where required; use a temporary vendor patch only if upstream cannot land it, record its upstream status, and test compatibility with `vendor/egui-wgpu`
- [ ] Record every temporary vendor component's upstream URL, revision, license, local changes, and upstream-submission status, with dependency and NOTICE documentation
- [ ] Add direct `unicode-bidi` and script itemization to the text-layout owner, pass catalog language/script into HarfRust, preserve Arabic joining across runs, include direction/locale/script in cache keys, and implement logical↔visual maps for glyphs, carets, selection, IME, and AccessKit
- [ ] Specify and test first-strong user-paragraph direction, active-UI fallback for neutral-only paragraphs, UAX #9 N1/N2 neutral resolution, and presentation-only first-strong/left-to-right argument isolates; include the logical `[Arabic A][LRI "photo.jpg" PDI][Arabic B]` visual-run and caret/selection example
- [ ] Land RTL preparation in increments: metadata and reviewed fonts; Settings navigation and other non-fixed chrome; then a no-wrap label and logical `TextEdit` slice covering pointer selection, arrows, copy/paste/undo, IME, and AccessKit
- [ ] Expose `ar` as technically validated after the text-engine slice passes, still as **AI draft**; keep `ur`, `arz`, and `pnb` technically unvalidated and unavailable until their own shaping, font, mixed-input, and layout checks pass at 800×600 and 200% text; native review separately controls only the change to **AI-assisted · reviewed**
- [ ] Verify that photo pixels, crop and mask coordinates, layer geometry, canvas content, exports, catalog data, and automation payloads are never mirrored; do not use string reversal or a root visual transform
- [ ] Keep affected catalogs labeled **AI draft** and do not present them as supported until shaping, fonts, direction, and layout checks pass
- [ ] Keep locale-specific number, date, and collation formats as a separately designed follow-up

## 7. Production catalogs

- [ ] For every AI translation batch, record a unique batch ID, the producing agent as provider, its model/version or an explicit unresolved-identity blocker, generation date, immutable source-message revision, per-file SHA-256, output terms, commercial-output and redistribution rights, distribution license, and privacy constraints; do not send private user data
- [ ] Record every translation batch and artifact version in `provenance.md`; unclear output rights or model identity block bundling, and the producing agent cannot approve its own output, technical status, or native review
- [ ] Require producer output to start only as `ai-assisted + unreviewed + unvalidated` outside the bundled catalog directory; an independent safety validator records technical validation, an independent rights reviewer approves distribution, and an independent native reviewer changes review status, each with identity and date linked to the batch and exact artifact-version hashes
- [ ] Version and re-hash every content or status transition; after the last status edit, repeat independent safety validation and rights approval against the exact final per-file hashes before promotion or replacement in `locales/`
- [ ] Review Nations Online, Wikipedia/Ethnologue, catalog, font, and toolkit-source provenance and required attribution; add every required About credit
- [ ] Complete `docs/dependencies.md`, `docs/licensing.md`, and NOTICE review/regeneration for every crate, font, catalog asset, and vendor component before bundling or archiving
- [ ] Add registry entries and catalog files for all 55 approved tags only after their independent gates pass, with autonyms, aliases, Unicode scripts, optional variants, directions, permanent origins, current review statuses, and technical statuses exactly as listed above
- [ ] Stabilize the complete English message registry before generating drafts; record the immutable source revision used for each translation batch
- [ ] Instruct each producing AI agent with `provenance.md` and generate AI-assisted drafts in batches only after the corresponding UI messages are migrated and catalog-safety checks pass; the producer records only permanent `ai-assisted` origin, current `unreviewed` review status, and `unvalidated` technical status
- [ ] Obtain independent safety validation of every catalog for message coverage, named arguments, plural/select behavior, script, direction, safety limits, and per-message English fallback, plus independent rights approval before promotion into `locales/`
- [ ] Record each completed batch below; do not mark the approved catalog scope complete until all 54 non-English drafts exist, pass independent validation, and have distribution rights approval
- [ ] Keep native-language review and review of initial script/variant choices as separate independent follow-up for every draft

### Batch log

- [ ] European Latin-script drafts
- [ ] European Cyrillic and Greek drafts
- [ ] Non-European left-to-right drafts
- [ ] Arabic, Urdu, Egyptian Arabic, and Shahmukhi Punjabi RTL drafts after RTL validation
- [ ] Full 55-catalog registry, metadata, and fallback audit

## 8. Verification and documentation

- [ ] Add or update contributor documentation for message IDs, translator context, catalog structure, placeholder rules, structured descriptors, draft labeling, and adding a reviewed language
- [ ] Verify all 55 approved registry entries and that selector labels match origin, review status, and technical status; hide unvalidated catalogs and never represent an unreviewed catalog as reviewed or production-ready
- [ ] Test visible history, status text, structured and unstructured errors, Settings navigation, and scroll state after a language change
- [ ] Test RTL layout and mixed-direction input with Arabic, Urdu, Egyptian Arabic, and Shahmukhi Punjabi, and verify that photo content and edit coordinates are not mirrored
- [ ] Test app-owned startup/native labels and English bootstrap failure behavior
- [ ] Manually verify OS-language defaults and fallback on Linux, macOS, and Windows
- [ ] Obtain native review for every AI-assisted draft before changing its review status; until then retain **AI draft**, and afterwards retain AI-assisted origin with the **AI-assisted · reviewed** label
- [ ] Manually review every draft's long/non-Latin layout at minimum window size and 200 percent text without treating that layout check as native language review
- [ ] Run `cargo fmt --all -- --check`
- [ ] Run `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] Run `cargo test --workspace --all-targets`
- [ ] Run `python3 scripts/check_docs.py`
- [ ] Update `docs/roadmap.md` with the implemented status and any remaining language-specific gaps, then archive this change with its merged deltas

## Implementation log

- **2026-12-28 — Catalog safety and AI-catalog provenance accepted by focused independent reviews.** Kept bundled catalogs in `crates/lumenark-app/src/locales/` as Fluent `.ftl`, added `provenance.md` and mandatory `AGENTS.md` producer instructions, and defined every catalog as untrusted input. The producing AI agent reports batch/model/source/privacy/terms facts and starts only as `ai-assisted + unreviewed + unvalidated`; independent safety, rights, and native reviewers record separate approvals. Every content or status transition is versioned and re-hashed, with final safety and rights approvals tied to the exact final bytes. No production output rights are approved by this policy alone.
  - **Implementation:** added bounded raw-byte and fallible UTF-8 loading through `include_bytes!`, a contextual pre-parser Fluent scanner, literal and escaped Unicode/bidi/noncharacter policy, depth-32 parser/AST/resolver bounds, canonical ABNF metadata headers shared with registry validation, bounded control-safe diagnostics, and fail-closed optional-catalog fallback. The loader parses one `FluentResource`, checks its runtime AST and lexer/parser string-literal agreement, then adds that same resource to the bundle. Accepted escapes are differential-tested against actual formatting; parser-accepted but runtime-ambiguous `\{`, unknown escapes, invalid scalars, and U+FFFD substitution are rejected. Direct `unicode-general-category` 1.1.0 pins the Unicode 16.0.0 data and is recorded in the dependency/licensing documents; NOTICE was already current.
  - **Review:** final specification review reported **Blockers: none**. Focused kernel review found one registry-side metadata gap for technically unvalidated entries; shared registry/header value validation and direct dangerous-value regression tests fixed it, and re-review reported **Blockers: none**.
  - **Verification:** formatting, workspace Clippy with warnings denied, documentation checks, NOTICE freshness, and `git diff --check` passed. Stable and Rust 1.100.1 each passed **319 app tests**; `cargo +1.100.1 check --workspace --all-targets` passed. The final serial workspace run passed **24 suites with 1,905 passed, 0 failed, and 2 ignored**. The registry/English audit found **1,051/1,051 unique IDs with an exact 1:1 match**. This includes 9 focused scanner tests and 28 focused catalog tests.
  - **Parallel-test caveat:** the default parallel workspace command is not claimed as passing because of known timing-sensitive, untouched `lumenark-services` tests; the complete serial workspace command above is the verification used for this increment.
  - **Not completed by this increment:** Develop, Export/Print, remaining Settings/dialogs and the complete English-registry migration; production generation of the 54 non-English catalogs and their independent batch safety/rights/native approvals; RTL/bidi layout and fonts; long/non-Latin layout and native review; roadmap completion and OpenSpec archiving. **No production non-English translation batch was generated or bundled.**
- **2026-12-28 — Localization kernel vertical slice accepted by independent code review.** Implemented the typed registry for exactly four startup messages, named arguments, catalog metadata and file-header cross-checks, strict automated registry validation, startup skipping of invalid optional catalogs without losing English, Fluent loading and formatting, per-message active-catalog → English fallback with the supplying catalog's plural rules, Unicode language-tag validation, aliases, ordered preferences, rightmost-subtag truncation, and final English fallback. The main window title and app-owned startup error use this kernel, with current English output byte-identical to the previous literals. Numeric literals and numeric variant keys are rejected until a checked formatting path exists; Fluent formatting errors fall back instead of exposing partial text.
  - **Not completed by this increment:** the complete English UI message registry, Settings language preference and selector, OS language adapters, production non-English catalogs, RTL/bidi layout, and the approved 55-catalog scope. Broad tasks above remain unchecked.
  - **Review and licensing:** three independent review rounds found no remaining technical blockers in the final diff. The user explicitly approved the Apache-2.0 election for `self_cell` 1.3.0 and the exact canonical Apache-2.0 fallbacks for `fluent-langneg` 0.13.1 and `intl_pluralrules` 7.0.2 on 2026-12-28; the approvals are recorded in the dependency, licensing, and packaging files.
  - **Verification:** stable formatting, workspace Clippy, `check_docs`, and NOTICE freshness passed; 248 app tests passed on stable and Rust 1.100.1; `cargo +1.100.1 check --workspace --all-targets` passed; the final `RUST_TEST_THREADS=1 cargo test --workspace --all-targets` run passed all 24 suites with 1,803 passed and 2 ignored; all 43 packaging tests passed.
  - **Parallel-test caveat:** three earlier default `cargo test --workspace --all-targets` attempts during review failed only in untouched, timing-sensitive `lumenark-services` import tests under parallel test threads. Those tests passed in isolation and serially, and `lumenark-services` has no diff. The final code passes the complete serial workspace run; the default parallel command is not recorded as a passing check in this working session.
- **2026-12-28 — Local language preference and profile invariant accepted by independent review.** Added serde-backed `System` / `Explicit(tag)` with missing-field default and existing whole-settings damage recovery, local save/restart persistence including regional tags, and Reset interface restoring `System`. New profiles exclude language through `WITHOUT`; `.lumprofile` export/import excludes it through `LOCAL`. Every app apply and changed-profile path filters legacy or hand-edited language keys before deserialization, the next profile-store write scrubs those keys, and Undo restores other fields with the then-current language. Backup restoration remains able to replace local settings. Independent review found no correctness blockers; 250 app tests, focused services profile tests, workspace Clippy, and documentation checks passed. Effective-catalog preservation and OS re-resolution remain the next increment.
- **2026-12-28 — OS adapters and startup resolution accepted by independent review.** Added the specified Linux gettext precedence, macOS `NSLocale.preferredLanguages`, and Windows thread preferred UI languages with LANGID → LCID → locale-name fallback and bounded buffer-race retries. Startup loads settings and applies a default profile once before `NativeOptions`, then shares one `Arc<Localizer>` among the native title, app, and startup errors. Only `System` reads the OS. Profile switches and Undo preserve the current catalog; backup restoration and reset re-resolve and request repaint. Review findings about reset repaint and Windows buffer growth were fixed and re-reviewed with no remaining blockers.
  - **Verification:** 253 app tests and 48 localization tests passed on stable; the app check and localization tests also passed on Rust 1.100.1. Workspace Clippy, documentation checks, and NOTICE regeneration/freshness passed. The actual adapter sources compiled in a Rust-only harness for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin`; the full Windows app cross-check was environmentally blocked in unrelated `blake3`/`aws-lc-sys` C builds. An isolated real startup with temporary XDG directories logged English fallback for unavailable `de-at`, preserved that explicit preference, and ran until an intentional 20-second timeout without touching user data.
  - **Not completed by this increment:** the Settings selector and its explicit/System reselection UI, complete UI message migration, production non-English catalogs, and RTL/bidi layout.
- **2026-12-28 — Settings language selector accepted by independent review.** Added the General-page selector with System default, sorted autonyms, complete origin/review/technical labels, effective-language and fallback notes, and native-title updates. Every System choice re-resolves, including System reselection; explicit tags reload only when changed and are never rewritten on fallback. Selection saves through `SettingsFile` and does not call `use_settings`, preserving editors and open work. Backup/reset re-resolve and repaint, while profile switches and Undo remain reload-free. Settings pages now use stable IDs, responsive wrapped navigation, and stable scroll areas. Independent review found no blockers; 256 app tests, 44 focused settings tests, workspace Clippy, documentation checks, and Rust 1.100.1 checks passed. Complete UI message migration, production catalogs, and RTL remain pending.
- **2026-12-28 — Initial UI foundation accepted by independent review.** Expanded the typed registry and complete English source to 151 messages, consolidated through one `define_messages!` invocation so the enum, `ALL`, stable IDs, and argument shapes cannot drift separately. Migrated the app-shell menus/modules/About/version/device-loss and exit errors, shell statuses and plural photo count, Settings-window-owned headings/General/reset/Import-wrapper text, language-selector labels and notes, shortcut hint wrapper, and app-owned profile controls/statuses/errors/native filter labels. Added owned message arguments and a `StatusMessage` cache that re-renders localized statuses and profile problems after language changes; unmigrated areas retain explicit legacy raw paths. Repeated renderer notices remain separate raw technical details. Rejected profile setting keys now remain verbatim with underscores rather than being presented as translated prose.
  - **Review fixes:** independent review found that localized window titles could change egui identities and that profile Undo/Switch/Import could hide apply errors behind success messages. About and Settings now use `egui::Id::unique` with their exact legacy English identity sources. Undo and Switch preserve and present apply problems, and Import suppresses its success status when Switch failed; store-save errors still surface. Re-review confirmed both blockers resolved with no remaining concrete blocker in the fixes.
  - **Verification:** 263 app tests passed on stable in the full workspace run and on Rust 1.100.1; the Rust 1.100.1 app check, formatting, workspace Clippy with warnings denied, and documentation checks passed. `RUST_TEST_THREADS=1 cargo test --workspace --all-targets` passed all 24 suites with 1,819 passed, 0 failed, and 2 ignored. Tests format every registered message with its registered arguments and cover exact language notes, English singular/plural/1,000-photo output without added grouping, owned-argument lifetime, status/problem re-rendering, partial-catalog fallback, and repeated notices. The default parallel workspace command is still not claimed as passing; the earlier timing-sensitive parallel-test caveat remains.
  - **Not completed by this increment:** opening/photo dialogs and reports, keyboard/assistant statuses, common color/watermark controls and child Settings pages, other UI areas, structured service-error and generated-text descriptors, the complete English-registry audit, production non-English catalogs, RTL/bidi layout, native review, and the approved 55-catalog scope. Broad migration and final tasks above remain unchecked.
- **2026-12-28 — Common Settings controls accepted by independent review.** Added 21 messages (172 total) for black-point compensation, soft proof and its complete no-profile/profile labels, ICC file-filter label, rendering-intent select, gamut warning, and global/project watermark controls. Rendering intent, all nine watermark positions, and both colors use stable app-side select keys without changing core enums or serialization. Shared call sites in Settings, Export black-point/global-watermark controls, and the project watermark dialog use the same messages; unrelated Export and project-dialog literals remain pending. Widget salts and ICC extensions are unchanged. The watermark size slider clones egui's `NumberFormatter` and passes its exact numeric text through a complete `{scale}` message, preserving trailing zeroes while allowing translated word order.
  - **Verification:** independent review reported no blockers in registry arguments, select coverage/fallback, shared calls, numeric formatting, localizer freshness, or borrows. All 266 app tests passed on stable and Rust 1.100.1; the Rust 1.100.1 app check, formatting, workspace Clippy with warnings denied, and documentation checks passed. Tests cover every select key and exact English label plus size values with trailing zeroes. `RUST_TEST_THREADS=1 cargo test --workspace --all-targets` passed all 24 suites with 1,822 passed, 0 failed, and 2 ignored. The default parallel workspace command remains subject to the earlier caveat.
  - **Not completed by this increment:** opening/photo dialogs and reports, keyboard/assistant text, other Export and project-dialog literals, remaining child Settings pages and UI areas, structured service-error and generated-text descriptors, the complete English-registry audit, production catalogs, RTL, native review, and final archiving.
- **2026-12-28 — Assistant and compare feedback accepted by independent review.** Added 18 messages (190 total) for the assistant Settings panel, library/photo change notifications, author fallback, read errors, and before/after compare on/off. Zero changes uses a separate complete library message because English Fluent plural rules have no numeric zero category; nonzero counts use numeric one/other forms. MCP/client-settings JSON and CLI data remain unchanged. Added a pure app-boundary `service_error_message` with owned arguments: `EditedElsewhere` maps to a complete structured message, while other service errors retain their operation wrapper and raw technical details. Silent `ImageNotFound` behavior is unchanged.
  - **Verification:** independent review reported no registry, argument, error-semantics, English-regression, or borrow blockers. All 268 app tests passed on stable and Rust 1.100.1; the Rust 1.100.1 app check, formatting, workspace Clippy with warnings denied, and documentation checks passed. Tests cover exact 0/1/2/1,000 assistant statuses without added digit grouping and direct structured-versus-fallback error formatting. `RUST_TEST_THREADS=1 cargo test --workspace --all-targets` passed all 24 suites with 1,824 passed, 0 failed, and 2 ignored. The default parallel workspace command remains subject to the earlier caveat.
  - **Not completed by this increment:** opening/photo dialogs and their report caches, remaining structured error variants, other UI areas and child Settings pages, generated-text descriptors, the complete English-registry audit, production catalogs, RTL, native review, and final archiving.
- **2026-12-28 — Opening and photo reports accepted by independent review.** Added 15 messages (205 total) for photo filters, opening/loaded/compare statuses, project presets, save confirmation, shared original-needed text, opening report titles, and structured open errors. `LoadedPhotoStatus` keeps filename, dimensions, and raw foreign-field vectors as presentation-neutral data and joins fields only at render. Opening report summaries now use `StatusMessage` descriptors and re-render through `reload_report` on language changes; older import-job summaries remain explicit legacy values. The save confirmation preserves its exact two newlines through Fluent Unicode escapes. The old `NEEDS_ORIGINAL` constant was replaced by a shared localized helper. The app-boundary error mapper now also covers missing/changed files, missing photos, no original, shared-project permission, and image-not-in-catalog with owned raw arguments.
  - **Verification:** independent review found no technical blockers in registry coverage, re-render paths, legacy summaries, owned arguments, or error styling. All 272 app tests passed on stable and Rust 1.100.1; the Rust 1.100.1 app check, formatting, workspace Clippy with warnings denied, and documentation checks passed. Tests cover English and German loaded-status re-rendering with raw field order, every report-kind combination, exact dialog newlines, and table-driven structured errors. `RUST_TEST_THREADS=1 cargo test --workspace --all-targets` passed all 24 suites with 1,828 passed, 0 failed, and 2 ignored. The default parallel workspace command remains subject to the earlier caveat.
  - **Not completed by this increment:** the Import report window title and section bodies, remaining Import/Library views and generated summaries, other UI areas and child Settings pages, remaining generated-text descriptors, the complete English-registry audit, production catalogs, RTL, native review, and final archiving.
- **2026-12-28 — Import, Library, and Tether UI increment accepted by focused independent reviews.** Expanded the typed registry and complete English source to **1,051 messages and 1,051 entries**, including 49 Tether-specific messages. The branch was rebased onto `origin/main` at `bea8fff`, preserving its 18 print messages and print-status reload. Migrated Import and Library views, reports, history, dialogs, tooltips, generated summaries, and statuses, plus Tethered Import settings, start/next-photo dialogs, live view, and errors. The Library and Import migration row above is checked; the separate all-area error inventory and audit rows remain open. Stable widget/window/scroll identities, open work, stored history/catalog/session formats, the `Session %Y-%m-%d` default name, and camera contract values are preserved. Complete Fluent messages replace concatenated fragments; owned arguments and presentation-neutral descriptors re-render visible text after language changes. Library undo uses 33 stable step kinds, missing-codec guidance uses explicit stable kinds at production codec sites, and raw user data or unstructured diagnostics remain verbatim and are identified as technical details at migrated display points.
  - **Verification:** focused independent reviews of the Library integration, the narrow Tether integration, and the final rebase reported **Blockers: none**. The final review independently confirmed **1,051/1,051 unique IDs**, all 18 print IDs and 49 Tether IDs, with no missing, extra, duplicate, or argument-shape mismatches and intact print call sites. `cargo fmt --all -- --check`, workspace Clippy with warnings denied, `check_docs.py`, NOTICE freshness, and `git diff --check` passed. `RUST_TEST_THREADS=1 cargo test --workspace --all-targets` passed all 24 suites with **1,885 passed, 0 failed, and 2 ignored**. `cargo +1.100.1 check --workspace --all-targets` passed, and all **299 app tests** passed on stable and Rust 1.100.1. Tests cover exact English, every new select key, structured-versus-raw errors, owned-argument German re-rendering with reordered Import summary arguments, stored-name invariance, and platform codec guidance. Physical-camera behavior was not manually exercised.
  - **Parallel-test caveat:** the default parallel workspace command is not claimed as passing because of known timing-sensitive, untouched `lumenark-services` import-test flakes. The complete serial workspace run above is the verification used for this increment.
  - **Not completed by this increment:** Develop, Export/Print, remaining Settings/dialogs and the complete all-area literal audit; the separate structured-error inventory and neutral persisted Import/job problem descriptors; pre-existing `ImportReport.custom_metadata_issues` report/history coverage, which is still not rendered or persisted; temporary compatibility wrappers still used by out-of-scope callers; production non-English catalogs and native review; RTL/bidi layout; roadmap completion; and OpenSpec archiving. Existing stored formats are unchanged.
- **2026-12-28 — Develop UI and generated history text accepted by focused independent reviews.** Migrated the Develop panels, adjustment/color/lens/look/preset/layer tools, layers/masks/nodes/people, crop/repair, canvas/focus/loupe/camera-JPEG views, filmstrip, tool bar, tabs, statuses, and errors. Generated history crosses the service boundary as presentation-neutral descriptors and is formatted by the app; cached statuses use owned arguments or descriptors and re-render after catalog changes. Stored functional names, raw user/product values, diagnostics, serialization, and widget/window/scroll identities remain unchanged. The final audit migrated the last Develop slider caller and replaced capture-time suffix joining with one complete Fluent message using raw values and stable presence/provenance keys. After rebasing onto current `main` at `dbe644c`, which includes the catalog-safety change and 35 newer Import messages, the combined registry and English source finish at **1,695 unique messages and 1,695 entries**, exact 1:1.
  - **Fixture provenance:** removed the unapproved natural-German and DE-prose Develop fixtures. The shared test fixture now contains **28 SYNTHETIC token-only entries**: the original 17 independently validated by `develop-lens-review` (`child-93c6484dff4450eac8853e88`) and 11 new entries independently validated by `develop-final-review` (`child-a269571c160a7132068be980`), both on 2026-12-28. The final reviewer confirmed that the approval applies to the exact final fixture bytes. Validation is limited to formatting structure, arguments, existing reordering, and exercised select/plural keys; it is not native-language, rights, production, or complete branch-coverage approval, and review remains `unreviewed`. No production non-English catalog was created.
  - **Verification:** independent reviews of the presets, lens/look, layers/masks/nodes/people, crop/repair, canvas/view, filmstrip/tool-bar, and final-audit diffs reported **Blockers: none**. After the rebase, the shared synthetic fixture was migrated to the byte-source `CatalogEntry` API without changing its approved catalog bytes. `cargo fmt --all -- --check`, workspace Clippy with warnings denied, `check_docs.py`, NOTICE freshness, `git diff --check`, and the combined registry/English unique 1:1 audit passed. `RUST_TEST_THREADS=1 cargo test --workspace --all-targets` passed all **25 suites with 2,045 passed, 0 failed, and 2 ignored**. All **453 app tests** passed on stable and on Rust 1.100.1 with serial test threads, and `cargo +1.100.1 check --workspace --all-targets` passed. Tests cover exact English matrices, select/plural keys, owned-argument re-rendering, structured-versus-raw errors, stored-name invariance, and stable identities.
  - **Parallel-test caveat:** the default parallel workspace command is not claimed as passing because of known timing-sensitive, untouched `lumenark-services` tests. The complete serial workspace run above is the verification used for this increment.
  - **Not completed by this increment:** Export/Print, remaining Settings and other desktop areas, the separate displayed-error inventory and all-area literal/cache audit (rows 138/139), compatibility wrappers still used by out-of-area callers, production catalogs and native review, RTL/bidi layout and long/non-Latin layout checks, roadmap completion, and OpenSpec archiving.

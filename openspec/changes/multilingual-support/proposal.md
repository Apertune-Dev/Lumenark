# Proposal: Multilingual Support

**Status: approved; implementation in progress**

## Why

Lumenark currently embeds English UI text at the point of use. People who do not read English cannot use the application comfortably, and contributors cannot translate it without changing Rust code in every panel and dialog.

The application needs a localization layer that makes app-owned UI text translatable while keeping photo data, automation interfaces, native system components, and other frontends independent of the desktop UI language.

## What Changes

1. **Translatable UI** — app-owned labels, window titles, menus, buttons, tooltips, dialogs, settings, status messages, history labels, and errors use stable message identifiers and translation catalogs instead of literals at the point of use. Catalogs support Unicode, translator context, named arguments, and plural/select messages.
2. **Language setting** — the General page of Settings offers **System default**, English, and every available translation. An explicit choice applies immediately and persists across restarts. **System default** remains the default and can be selected again to return to automatic matching.
3. **Operating-system language** — with **System default**, Lumenark reads the preferred UI language or languages on Linux, macOS, and Windows. Registered aliases and regional tags match exactly and then by progressively less specific language tags. If nothing matches, or the OS language cannot be determined, it uses English after all OS preferences have been tried.
4. **Safe fallbacks** — a missing message in an otherwise available translation falls back to that message's English text and English formatting rules. English is always bundled and complete. Every catalog is untrusted input: bounded UTF-8 decoding, contextual lexical checks, one syntax parse, and AST/shape validation reject malicious literal or escaped content, excessive size/nesting, and invalid metadata before bundle construction or availability, with bounded logs and no silent rewriting. Invalid optional catalogs or an unavailable saved language must not prevent startup.
5. **Local preference** — language belongs to the current user/computer. Settings profiles and `.lumprofile` files do not capture, import, or apply it, so a default profile cannot override an explicit choice or undo **Reset interface** after a restart.
6. **Translation-ready layout** — controls and settings navigation remain usable with longer translations, Unicode scripts, and the existing text-size range. Localized labels never become widget identities, and keyboard shortcuts continue to invoke the same actions.
7. **Initial catalog scope** — add 54 languages in 55 catalogs: 39 European national languages and the top 15 non-European languages by total speakers, with separate Norwegian Bokmål and Nynorsk catalogs. The exact list, sources, tags, autonyms, and initial script choices are recorded in `tasks.md`.
8. **Honest draft status and RTL** — non-English catalogs begin as AI-assisted, unreviewed drafts and are visibly labeled **AI draft** in Settings after technical validation. Permanent origin, current review status, and technical availability are separate: native review changes the label to **AI-assisted · reviewed** without hiding AI provenance or controlling availability. Catalogs declare Unicode script, optional variant, and direction. Right-to-left layout and bidirectional text handling are implemented before affected catalogs are presented as supported; fixed docks, module-switcher geometry, and switch placement remain unchanged, and photo pixels, edit coordinates, exports, and automation data are never mirrored.

English is the complete source catalog. The other 54 catalogs are drafts, not claims of native review or production readiness. Native review remains required before a draft can be marked reviewed.

## Out of Scope

- Falsely presenting unreviewed AI-assisted translations as native-reviewed, hiding required draft or origin status, or downloading catalogs at runtime; technically validated AI-assisted catalogs may complete native review and retain permanent AI origin with the **AI-assisted · reviewed** label
- Regional/minority-only European languages outside the recorded national list, constructed languages, and unlisted dialect or script variants
- Translating user content, photo metadata, comments, file names, AI output, or plugin-provided content
- Changing catalog, XMP, MCP, plugin, or log formats to carry UI translations
- Text owned by native OS dialogs, window chrome, or UI-toolkit internals, which follows that component's own locale behavior; app-supplied titles, filter names, and message wrappers remain in scope
- Locale-specific number, date, and collation formats, which need a separate design

## Impact

- **Specs:** adds localization, draft-label, alias-matching, and RTL requirements to `ui-framework`, adds a local-language exclusion to `platform` settings profiles, and modifies **Resetting the Interface** so reset restores **System default**.
- **Code:** localization and catalogs belong to `lumenark-app`. Services keep stable domain data, generated-text descriptors, and error identities; the app maps them to localized messages at the UI boundary.
- **Settings:** adds a backward-compatible local language preference whose default is **System default**. Existing settings remain readable. Profile save/apply/export/import/Undo paths explicitly preserve it, including legacy profile data.
- **Dependencies:** Fluent-style catalogs are the proposed format. Exact Rust crates must pass the dependency and licensing review. OS detection and any bidirectional text support add direct target-specific use of existing platform crates and features where possible, with small documented unsafe wrappers only where required.
- **UI toolkit:** current egui/epaint lacks the required paragraph bidi and editing maps. Full RTL needs an upstream-first central `epaint`/`egui` patch and direct bidi/script processing; a temporary vendor patch requires recorded upstream status and compatibility with the existing HDR fork. Layout-only changes are not sufficient.
- **Provenance and licensing:** the AI catalog provider is the agent producing the text. Every AI batch records a unique batch ID, that agent, model/version or an unresolved-identity blocker, output terms, immutable source revision, versioned per-file SHA-256 hashes, privacy, and redistribution/commercial-output rights in `provenance.md`. Producer output starts only as unreviewed and unvalidated; independent safety, rights, and native reviewers record their own approvals, with final safety and rights approval tied to the exact final artifact hashes after every status transition. Catalog, ranking-source, font, and vendor provenance, required About credits, dependency documentation, and NOTICE review are blocking gates before bundling or archiving.
- **Network and privacy:** catalogs are bundled and used offline. This change adds no translation service, telemetry, or runtime download.
- **Assets:** fonts must cover every script in the recorded catalog list, including Arabic/Shahmukhi, Devanagari, Bengali, Telugu, Cyrillic, Greek, Chinese, and Japanese. New fonts follow the existing dependency, licensing, and NOTICE rules.

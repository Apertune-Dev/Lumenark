# Proposal: Multilingual Support

**Status: draft**

## Why

Lumenark currently embeds English UI text at the point of use. People who do not read English cannot use the application comfortably, and contributors cannot translate it without changing Rust code in every panel and dialog.

The application needs a localization layer that makes app-owned UI text translatable while keeping photo data, automation interfaces, native system components, and other frontends independent of the desktop UI language.

## What Changes

1. **Translatable UI** — app-owned labels, window titles, menus, buttons, tooltips, dialogs, settings, status messages, history labels, and errors use stable message identifiers and translation catalogs instead of literals at the point of use. Catalogs support Unicode, translator context, named arguments, and plural/select messages.
2. **Language setting** — the General page of Settings offers **System default**, English, and every available translation. An explicit choice applies immediately and persists across restarts. **System default** remains the default and can be selected again to return to automatic matching.
3. **Operating-system language** — with **System default**, Lumenark reads the preferred UI language or languages on Linux, macOS, and Windows. It matches regional tags exactly and then by progressively less specific language tags. If nothing matches, or the OS language cannot be determined, it uses English after all OS preferences have been tried.
4. **Safe fallbacks** — a missing message in an otherwise available translation falls back to that message's English text and English formatting rules. English is always bundled and complete. Invalid catalogs or an unavailable saved language must not prevent startup.
5. **Local preference** — language belongs to the current user/computer. Settings profiles and `.lumprofile` files do not capture, import, or apply it, including legacy profile data and Undo. A default profile cannot override the stored choice or undo **Reset interface**; **System default** still resolves the then-current OS language at each startup.
6. **Translation-ready layout** — controls and settings navigation remain usable with longer translations, Unicode scripts, and the existing text-size range. Localized labels never become widget identities, and keyboard shortcuts continue to invoke the same actions.

This proposal specifies the capability and the English source catalog. It does not assume a particular production language beyond English; reviewed translations can be added as catalogs without redesigning widgets or services.

## Out of Scope

- Machine translation, a translation-management UI, and downloading catalogs at runtime
- Translating user content, photo metadata, comments, file names, AI output, or plugin-provided content
- Changing catalog, XMP, MCP, plugin, or log formats to carry UI translations
- Text owned by native OS dialogs, window chrome, or UI-toolkit internals, which follows that component's own locale behavior; app-supplied titles, filter names, and message wrappers remain in scope
- Right-to-left layout mirroring and locale-specific number, date, or collation formats; these need a separate design before catalogs for affected locales are shipped as supported

## Impact

- **Specs:** adds localization requirements to `ui-framework`, adds a local-language exclusion to `platform` settings profiles, and modifies **Resetting the Interface** so reset restores **System default**.
- **Code:** localization and catalogs belong to `lumenark-app`. Services keep stable domain data, generated-text descriptors, and error identities; the app maps them to localized messages at the UI boundary.
- **Settings:** adds a backward-compatible local language preference whose default is **System default**. Existing settings remain readable. Profile save/apply/export/import/Undo paths explicitly preserve it, including legacy profile data.
- **Dependencies:** Fluent-style catalogs are the proposed format. Exact Rust crates must pass the dependency and licensing review. OS detection adds direct target-specific use of existing platform crates and features where needed, with small documented unsafe wrappers only where required.
- **Network and privacy:** catalogs are bundled and used offline. This change adds no translation service, telemetry, or runtime download.
- **Assets:** any font needed by a shipped translation must cover its script and follow the existing dependency, licensing, and NOTICE rules.

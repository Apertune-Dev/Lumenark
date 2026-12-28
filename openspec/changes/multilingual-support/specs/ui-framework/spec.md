# Delta: UI Framework

## ADDED Requirements

### Requirement: Translatable UI Text

All app-owned user-facing text in the desktop application SHALL be obtained through the localization layer by a stable message identifier. This includes labels, window-title suffixes, app-supplied native-dialog filter names, menus, buttons, tooltips, dialogs, settings, status messages, generated history labels, and errors. User content, photo metadata, comments, file names, AI output, and plugin-provided content SHALL NOT be translated by this layer. Text owned by the operating system, window chrome, a native third-party dialog, or UI-toolkit internals SHALL follow that component's locale behavior and need not use the application catalogs.

Catalogs SHALL support Unicode, translator context, named arguments, and plural/select messages. A translation SHALL be able to reorder named arguments, and the UI SHALL NOT assemble a sentence by concatenating independently translated fragments.

#### Scenario: Change language with windows open
- **WHEN** a user changes the UI language while settings or another dialog is open
- **THEN** visible app-owned UI text SHALL update without an application restart
- **AND** the open photo, selection, edits, running jobs, and scroll positions SHALL remain unchanged

#### Scenario: Missing translation
- **WHEN** the active catalog does not contain a message that the English catalog contains
- **THEN** the English message SHALL be shown with the supplied arguments
- **AND** English plural/select formatting rules SHALL be used for that fallback message

#### Scenario: Reordered dynamic text
- **WHEN** a translated message contains dynamic values
- **THEN** the translation SHALL control their order and placement through named arguments
- **AND** each value SHALL appear in the correct role

#### Scenario: Plural message
- **WHEN** a message has singular and plural forms
- **THEN** the plural rules of the catalog supplying that message SHALL select the appropriate form

#### Scenario: App-owned startup error
- **WHEN** an app-owned startup error is shown before the main window opens
- **THEN** its title and message wrapper SHALL use the bootstrapped UI language or English fallback
- **AND** native buttons and window chrome MAY follow the OS language

### Requirement: Language Selection

The General page of Settings SHALL provide a Language selector with **System default**, English, and every loadable translation catalog. **System default** SHALL be the default choice. Language names SHALL be shown as autonyms, and the selector SHALL show the effective language whenever automatic matching or fallback differs from the stored choice.

An explicit language choice SHALL apply immediately and persist across restarts. Selecting **System default** SHALL restore automatic OS-language matching immediately and for subsequent startups. The preference SHALL be local to the current user/computer and SHALL NOT be captured or applied by settings profiles, including a default profile.

The effective catalog SHALL be resolved at startup, after backup restoration, after interface reset, and when **System default** is selected again. An in-process profile-only switch or Undo SHALL preserve the current effective catalog and SHALL NOT read OS preferences again unless the local preference itself changed.

#### Scenario: Fresh settings
- **WHEN** no language preference has been saved, including when upgrading from an older settings file
- **THEN** **System default** SHALL be selected
- **AND** the OS-language matching requirement SHALL determine the effective language

#### Scenario: Explicit override
- **WHEN** a user selects a language different from the OS language
- **THEN** the selected language SHALL be used regardless of the OS language or a default settings profile
- **AND** it SHALL still be used after a restart

#### Scenario: Return to automatic language
- **WHEN** a user changes an explicit choice back to **System default**
- **THEN** the current OS-language match SHALL apply immediately
- **AND** subsequent startups SHALL resolve the OS language again

#### Scenario: Switch settings profile while running
- **WHEN** a user applies or undoes a settings profile without changing the local language preference
- **THEN** the stored preference and current effective catalog SHALL remain unchanged
- **AND** OS preferences SHALL NOT be read again

#### Scenario: Default profile at startup
- **WHEN** the application starts with a default profile after the OS language changed since the previous run
- **THEN** the stored local preference SHALL remain unchanged
- **AND** **System default** SHALL resolve the then-current OS language, so the effective catalog MAY differ from the previous run

#### Scenario: Saved catalog is unavailable
- **WHEN** a valid saved explicit language no longer has a loadable catalog
- **THEN** matching SHALL continue through progressively less specific tags and finally English
- **AND** the stored preference SHALL remain unchanged and the selector SHALL show the effective fallback
- **AND** application startup SHALL continue

### Requirement: System Language Matching

With **System default**, the application SHALL read the operating system's preferred UI language or ordered language list on Linux, macOS, and Windows. Locale identifiers SHALL be normalized to BCP 47 tags and matched case-insensitively against available catalogs.

For each OS preference in order, matching SHALL try the complete tag and then progressively less specific tags by removing the rightmost subtag. The first OS preference with a matching catalog SHALL win. English SHALL be the final fallback only after every OS preference fails; it SHALL NOT short-circuit the list after each unsupported preference.

#### Scenario: Exact regional match
- **WHEN** the OS prefers `pt-BR` and a `pt-BR` catalog is available
- **THEN** the `pt-BR` catalog SHALL be used

#### Scenario: Less specific match
- **WHEN** the OS prefers `de-AT` and no `de-AT` catalog exists but a `de` catalog is available
- **THEN** the `de` catalog SHALL be used

#### Scenario: Ordered OS preferences with English installed
- **WHEN** the OS prefers unsupported `fr-CA` followed by `de-DE`, a `de` catalog is available, and English is also installed
- **THEN** the `de` catalog SHALL be used
- **AND** final English fallback SHALL NOT win before the second preference is tried

#### Scenario: No match
- **WHEN** no OS preference has a matching catalog
- **THEN** English SHALL be used

#### Scenario: Detection failure or neutral locale
- **WHEN** the OS language cannot be read or reports only `C` or `POSIX`
- **THEN** English SHALL be used
- **AND** application startup SHALL continue

### Requirement: Translation Catalog Validation

A complete English source catalog SHALL be bundled with the application. Every registered UI message SHALL have an English entry. Other catalogs MAY be incomplete and SHALL use per-message English fallback.

Each catalog SHALL declare a valid BCP 47 tag and an autonym. Automated checks SHALL reject malformed catalogs, duplicate or unknown message IDs, missing English entries for registered messages, and named-argument mismatches. Plural categories MAY differ when required by the target language's rules.

#### Scenario: New UI message
- **WHEN** a developer registers a UI message without adding its English catalog entry
- **THEN** the automated catalog check SHALL fail

#### Scenario: Partial translation
- **WHEN** a valid non-English catalog omits some messages
- **THEN** the catalog SHALL remain loadable
- **AND** omitted messages SHALL use English while present messages use the translation

#### Scenario: Invalid translated message
- **WHEN** a present translation omits a required named argument or contains an unknown message ID
- **THEN** the automated catalog check SHALL fail

#### Scenario: Broken catalog at startup
- **WHEN** a non-English catalog cannot be parsed or loaded
- **THEN** that catalog SHALL be unavailable and the problem SHALL be logged
- **AND** English SHALL remain usable and application startup SHALL continue

### Requirement: Localized Layout and Input

The UI SHALL remain operable with longer translations and Unicode scripts at supported window sizes and text sizes, up to the existing 200 percent text-size setting. Wrapping or scrolling SHALL keep every control reachable, including settings navigation. Every shipped catalog SHALL have font coverage for its script.

Translated labels SHALL NOT become widget or scroll-area identities. Translating a label SHALL NOT change the action associated with a keyboard shortcut, button, menu item, or gesture, and SHALL NOT reset the selected settings page or scroll position.

#### Scenario: Long translation
- **WHEN** a translation is longer than its English source and the window is at its supported minimum size with 200 percent text
- **THEN** controls and settings navigation SHALL NOT overlap or become unreachable
- **AND** wrapping or scrolling SHALL expose all text and actions

#### Scenario: Non-Latin catalog
- **WHEN** a shipped catalog uses a non-Latin script
- **THEN** its text SHALL be rendered without missing-glyph placeholders

#### Scenario: Translated shortcut label
- **WHEN** a command's label is translated
- **THEN** its existing keyboard shortcut SHALL still invoke the same command

#### Scenario: Language change in Settings
- **WHEN** the language changes while a settings page is scrolled
- **THEN** the same page and scroll position SHALL remain selected
- **AND** widget identities SHALL NOT depend on the translated labels

### Requirement: Localization Boundary

The desktop frontend SHALL own UI translation catalogs and message formatting. Core and service crates SHALL NOT depend on those catalogs. Generated UI text SHALL cross the frontend boundary as presentation-neutral descriptors with stable kinds and named values, not as preformatted sentences.

App-owned errors SHALL have stable message identities. Structured service errors SHALL be mapped from stable domain types or identifiers. Unstructured diagnostic text MAY be supplied as a named technical-details argument to a localized generic wrapper and SHALL NOT be represented as translated.

The UI language setting SHALL NOT change catalog data, stored history, XMP sidecars, MCP contracts, plugin interfaces, exported user content, or log identifiers.

#### Scenario: Structured service error
- **WHEN** a service returns a structured error that the desktop UI displays
- **THEN** the frontend SHALL render the corresponding message in the active UI language
- **AND** the service SHALL retain its stable error identity

#### Scenario: Unstructured diagnostic
- **WHEN** an OS or third-party error has no stable domain message identity
- **THEN** the UI MAY show a localized generic wrapper with the original text identified as technical details
- **AND** the raw diagnostic SHALL NOT be claimed as translated

#### Scenario: Generated history label
- **WHEN** the language changes while edit history is visible
- **THEN** the frontend SHALL format the structured history descriptors in the new language
- **AND** stored history SHALL remain unchanged

#### Scenario: Automation after a language change
- **WHEN** the desktop UI language changes
- **THEN** MCP and plugin contracts SHALL remain unchanged
- **AND** catalog, history, and sidecar data SHALL NOT be rewritten for translation

## MODIFIED Requirements

### Requirement: Resetting the Interface

The settings SHALL have a button that puts the user interface back to how it looked at first: the theme, the text size, the language preference, the layout and sizes of the panels, the filmstrip, the histogram, the size of thumbnails, and what the app starts with.

#### Scenario: Ask first
- **WHEN** a user clicks the button
- **THEN** the system SHALL say what changes and what stays, including the language reset, and SHALL only continue if the user confirms it

#### Scenario: Other settings stay
- **WHEN** the interface was reset
- **THEN** photos, edits, saved themes, settings profiles, shortcuts, and all other settings SHALL be the same as before

#### Scenario: No restart
- **WHEN** the interface was reset
- **THEN** it SHALL change right away, and the stored settings SHALL stay so after a restart
- **AND** the effective language under **System default** SHALL still resolve the then-current OS language at startup

#### Scenario: Restore automatic language
- **WHEN** a user confirms the interface reset while an explicit language is selected
- **THEN** the language preference SHALL return to **System default**
- **AND** the UI SHALL immediately re-resolve the OS-language match or English fallback
- **AND** the stored **System default** preference SHALL survive a restart even when a default settings profile exists
- **AND** a later startup SHALL resolve the then-current OS language rather than freezing the previous effective catalog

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

The General page of Settings SHALL provide a Language selector with **System default**, English, and every technically validated, loadable translation catalog. **System default** SHALL be the default choice. Language names SHALL be shown as autonyms, and the selector SHALL show the effective language whenever automatic matching or fallback differs from the stored choice. Selector labels SHALL follow this complete origin/review/technical matrix:

| Origin | Review | Technical | Selector treatment |
|---|---|---|---|
| `english-source` | `reviewed` | `validated` | Show **Source** |
| `ai-assisted` | `unreviewed` | `validated` | Show **AI draft** |
| `ai-assisted` | `reviewed` | `validated` | Show **AI-assisted · reviewed** |
| `human` | `unreviewed` | `validated` | Show **Unreviewed** |
| `human` | `reviewed` | `validated` | Show **Reviewed** |
| any | any | `unvalidated` | Hide as technically unavailable |
| `english-source` | any other combination | any | Invalid; reject the metadata |

Native review SHALL NOT control technical availability, and no unreviewed catalog SHALL be presented as reviewed or production-ready.

An explicit language choice SHALL apply immediately and persist across restarts. Selecting **System default** SHALL restore automatic OS-language matching immediately and for subsequent startups. The preference SHALL be local to the current user/computer and SHALL NOT be captured or applied by settings profiles, including a default profile.

The effective catalog SHALL be resolved at startup, after backup restoration, after interface reset, and when **System default** is selected again. An in-process profile-only switch or Undo SHALL preserve the current effective catalog and SHALL NOT read OS preferences again unless the local preference itself changed.

#### Scenario: Fresh settings
- **WHEN** no language preference has been saved, including when upgrading from an older settings file
- **THEN** **System default** SHALL be selected
- **AND** the OS-language matching requirement SHALL determine the effective language

#### Scenario: AI-assisted draft catalog
- **WHEN** a user opens the Language selector and chooses a technically validated catalog marked as an AI-assisted draft
- **THEN** the selector SHALL display **AI draft** with that catalog's autonym
- **AND** the application SHALL NOT claim that the catalog was native-reviewed

#### Scenario: AI-assisted catalog completes native review
- **WHEN** a technically validated AI-assisted catalog completes native review
- **THEN** its label SHALL change to **AI-assisted · reviewed** and its AI-assisted origin SHALL remain visible
- **AND** its technical availability SHALL NOT change

#### Scenario: Technically unvalidated catalog
- **WHEN** a catalog is unvalidated or broken
- **THEN** it SHALL NOT appear in the selector
- **AND** its native-review status SHALL NOT make it available

#### Scenario: Source and human review labels
- **WHEN** the selector contains the English source and a technically validated human catalog that is unreviewed or reviewed
- **THEN** English SHALL be labeled **Source** and the human catalog SHALL be labeled **Unreviewed** or **Reviewed** according to its current review status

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

For each OS preference in order, matching SHALL try registered aliases and the complete tag, then progressively less specific tags by removing the rightmost subtag and repeating the alias and catalog lookup. The first OS preference with a matching catalog SHALL win. English SHALL be the final fallback only after every OS preference fails; it SHALL NOT short-circuit the list after each unsupported preference.

#### Scenario: Exact regional match
- **WHEN** the OS prefers `pt-BR` and a `pt-BR` catalog is available
- **THEN** the `pt-BR` catalog SHALL be used

#### Scenario: Less specific match
- **WHEN** the OS prefers `de-AT` and no `de-AT` catalog exists but a `de` catalog is available
- **THEN** the `de` catalog SHALL be used

#### Scenario: Registered language alias
- **WHEN** the OS prefers `no`, `cmn`, or `mo` and the corresponding registered alias targets `nb`, `zh-hans`, or `ro`
- **THEN** the aliased catalog SHALL be used before less specific matching or English fallback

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

Each catalog SHALL declare a valid BCP 47 tag, an autonym, its Unicode script, any variant such as Shahmukhi, its text direction, permanent origin, current review status, and technical status. AI-assisted origin SHALL remain recorded after review, and an unreviewed AI-assisted catalog SHALL carry its draft marker in both registry metadata and the catalog file header. Automated checks of the shipped catalogs SHALL reject malformed catalogs, duplicate or unknown message IDs, missing English entries for registered messages, named-argument mismatches, missing origin, review, technical, script, variant, or direction metadata, and origin/review/technical combinations outside the selector matrix, including `english-source` without `reviewed` + `validated`. Plural categories MAY differ when required by the target language's rules.

Catalogs SHALL be Fluent `.ftl` files in `crates/lumenark-app/src/locales/`. English SHALL be embedded in the program, and every other catalog SHALL be loaded from a file as described in **Language Files**. Every catalog SHALL be treated as untrusted input and SHALL remain a candidate until every check passes. The loader SHALL use this pipeline:

1. Bound raw source bytes and decode the embedded or read source as UTF-8. Invalid UTF-8 and a BOM SHALL be rejected at load time rather than causing an optional file to fail compilation.
2. Inspect literal Unicode and run a bounded contextual lexer over placeables, strings, comments, and Fluent string escapes. The lexer SHALL enforce nesting depth before recursive parsing and SHALL decode an escape exactly once only in a Fluent string-literal context. Only `\\`, `\"`, and fixed-width `\u`/`\U` escapes SHALL be accepted. Backslash parity, malformed hex, surrogates, values above U+10FFFF, `\{`, and unknown escapes SHALL be rejected: fluent-bundle 0.16 does not faithfully decode parser-accepted `\{` and substitutes U+FFFD for invalid scalars, which SHALL be treated as rejection rather than successful sanitization. Metadata and comments are not string-literal contexts; escapes SHALL NOT be recursively decoded, and lexer/parser string-literal disagreement SHALL reject the catalog.
3. Parse once into `FluentResource`, validate its AST and every message/argument shape, then construct the bundle from that same resource. Raw source limits SHALL bound parser allocation; AST pattern limits SHALL be checked before bundle construction or availability.
4. Only after every check passes SHALL the catalog enter the available-catalog map, language index, aliases, or selector.

The raw byte limit SHALL be applied before allocating the source `String`. Every parser entry, pattern element, variant, and call argument consumes at least one source byte, so this cap SHALL bound every parser allocation dimension by a fixed function of 4 MiB; unsupported call arguments SHALL be rejected lexically. Depth 32 SHALL apply to the recursive parser, every AST walker, and the bundle resolver, bounding their call stacks as well.

The normative limits are:

| Input | Required limit and measurement |
|---|---|
| Catalog source | 4,194,304 raw bytes (4 MiB), measured before UTF-8 decoding |
| Nested placeable expressions, including selects and nested placeables | Depth 32, excluding strings and comments, checked by the raw lexer and every AST walker |
| Message static pattern | 65,536 bytes (64 KiB), summed over AST text, string-literal, identifier, and variant-key slices across every select variant and placeable; comments and grammar whitespace are excluded, and escape bytes are measured before decoding |
| Metadata header | 512 raw bytes per `# lumenark:` line, excluding its LF/CRLF terminator, and at most 16 fields; the canonical grammar below is required rather than silent trimming |
| Tag or alias | 64 UTF-8 bytes, in addition to normalized BCP 47 validation |
| Autonym | 128 Unicode scalar values and 256 UTF-8 bytes, measured directly on the raw value; trimming is forbidden and surrounding Unicode whitespace SHALL be rejected |
| Other metadata values | 64 UTF-8 bytes each; script SHALL remain exactly four ASCII letters |
| Message, argument, and variant identifiers | 128 UTF-8 bytes before registry lookup or formatting |
| Diagnostics | One fail-fast error per catalog and at most 512 UTF-8 bytes per formatted error, with stable reason codes, validated identifiers, offsets, and limits rather than raw catalog/parser text |

Metadata headers SHALL use this normative grammar; the last line MAY end at EOF instead of a line ending:

```abnf
header-line = "# lumenark: " key " = " value line-ending
key         = 1*64(ALPHA / "-")
value       = 1*OCTET
line-ending = LF / CRLF
```

The key SHALL then be exactly one of `tag`, `autonym`, `script`, `variant`, `direction`, `origin`, `review`, or `technical`; unknown keys and duplicate keys SHALL be rejected. There SHALL be exactly one ASCII space after the colon and one on each side of `=`, with no other delimiter whitespace. Values are unquoted raw UTF-8: quoting and escaping have no special meaning, and an interior `=` or space is value content. Empty values, HTAB/CR/LF in a value, and leading or trailing Unicode whitespace SHALL be rejected. Value length SHALL be measured directly on those raw bytes/scalars; trimming is forbidden, not performed before measurement. A line that starts with one or more ASCII spaces or HTABs followed by `# lumenark:` SHALL be malformed rather than an indented header.

Raw LF and tab SHALL be accepted; raw CR SHALL be accepted only in CRLF. Escaped LF and tab, including `\u000A`, SHALL be accepted, while escaped CR SHALL be rejected. Control (`Cc`), format (`Cf`), private-use (`Co`), unassigned (`Cn`), line/paragraph-separator (`Zl`/`Zp`), and noncharacter input SHALL be rejected except for those whitespace rules and ZWNJ U+200C/ZWJ U+200D, which SHALL be preserved for legitimate shaping. The `Cn` rule SHALL use Unicode 16.0.0 data through `unicode-general-category` 1.1.0. Noncharacters U+FDD0–U+FDEF and every codepoint ending in FFFE or FFFF SHALL be rejected independently by range. Bidirectional controls U+061C, U+200E–U+200F, U+202A–U+202E, and U+2066–U+2069 SHALL always be rejected in catalog source and metadata; ordinary R/AL letters SHALL NOT be rejected. Runtime-only presentation isolates are exempt from this source ban.

Safety validation SHALL fail closed: a malicious optional catalog SHALL be rejected as a whole, logged with bounded control-safe details, and made unavailable rather than partially integrated or silently rewritten. Catalog text SHALL be rendered as plain text, SHALL NOT become a widget identity or automation/log identifier, and SHALL NOT gain filesystem, shell, SQL, HTML, function, message-reference, term-reference, or numeric-literal capabilities. The English source SHALL pass the same automated checks before integration.

#### Scenario: New UI message
- **WHEN** a developer registers a UI message without adding its English catalog entry
- **THEN** the automated catalog check SHALL fail

#### Scenario: Partial translation
- **WHEN** a valid non-English catalog omits some messages
- **THEN** the catalog SHALL remain loadable
- **AND** omitted messages SHALL use English while present messages use the translation

#### Scenario: Invalid translated message
- **WHEN** a present translation in a shipped catalog omits a required named argument or contains an unknown message ID
- **THEN** the automated catalog check SHALL fail

#### Scenario: Missing catalog metadata
- **WHEN** a catalog lacks required origin, review, technical, script, variant, or direction metadata, or an unreviewed AI-assisted catalog lacks its draft marker
- **THEN** the automated catalog check SHALL fail
- **AND** the catalog SHALL NOT be presented as reviewed or supported

#### Scenario: Invalid source metadata
- **WHEN** an `english-source` catalog is not both `reviewed` and `validated`, or any origin/review/technical combination is outside the selector matrix
- **THEN** the automated catalog check SHALL fail
- **AND** the invalid catalog SHALL NOT be shown as a source or reviewed catalog

#### Scenario: Broken catalog at startup
- **WHEN** a non-English catalog cannot be parsed or loaded
- **THEN** that catalog SHALL be unavailable and the problem SHALL be logged
- **AND** English SHALL remain usable and application startup SHALL continue

#### Scenario: Malicious catalog text
- **WHEN** a catalog contains a dangerous literal or Fluent-escaped control, bidi spoofing, private-use/unassigned/noncharacter input, excessive size, or excessive nesting
- **THEN** lexical threats SHALL be rejected before recursive parsing and every rejected catalog SHALL be rejected before bundle construction or availability
- **AND** the catalog SHALL NOT become available or be silently rewritten
- **AND** an optional catalog's rejection SHALL be logged with bounded control-safe details while English remains usable

#### Scenario: Legitimate Unicode text
- **WHEN** a catalog contains ordinary non-Latin text, combining marks, CJK, emoji variation selectors, or ZWNJ/ZWJ shaping sequences
- **THEN** validation SHALL preserve the text and SHALL NOT reject it merely for being non-ASCII
- **AND** intentional LF, tab, and CRLF handling SHALL remain covered by tests

#### Scenario: Runtime escape agreement
- **WHEN** a string literal uses an accepted `\\`, `\"`, `\u`, or `\U` escape
- **THEN** validation SHALL decode it exactly once and actual `FluentBundle` formatting SHALL produce the validated text
- **AND** `\{`, unknown escapes, invalid scalars, and U+FFFD substitution SHALL be rejected rather than accepted as decoder agreement

### Requirement: Language Files

Every release package SHALL contain the `.ftl` files of all shipped languages, including the English source for translators, in a folder that the application finds without configuration. The application SHALL also load `.ftl` files from a folder of the user, next to the catalog. The General page of Settings SHALL offer to open that folder.

If several files have the same language, the first one that can be used SHALL win, with files of the user before shipped ones. The embedded English texts SHALL NOT be replaced by a file. The number and size of files that are read SHALL be limited, and the application SHALL NOT download or change language files.

A file from a folder can be older or newer than the application. A message in it that is unknown, has no text, or has other arguments than registered SHALL be left out, so that English is used for it. Safety checks SHALL still cover those messages and reject the whole file.

Settings SHALL show which files cannot be used and why, how many messages of a file do not fit, and how many messages the effective language translates if it is incomplete. A language with right-to-left direction SHALL NOT be offered until the application can show it.

#### Scenario: Add a language
- **WHEN** a user puts a valid language file into the folder and chooses a language again, or restarts the application
- **THEN** the new language SHALL be in the selector

#### Scenario: Correct a shipped language
- **WHEN** the folder of the user has a file for a shipped language
- **THEN** the file of the user SHALL be used
- **AND** the shipped file SHALL be used if the file of the user is rejected

#### Scenario: File for another version
- **WHEN** a language file has messages that this version does not know, or that use other arguments
- **THEN** English SHALL be used for these messages, and the others SHALL be translated
- **AND** Settings SHALL show how many messages do not fit

#### Scenario: Mistake in a file
- **WHEN** a language file cannot be parsed
- **THEN** Settings SHALL name the file and the line of the problem
- **AND** the application SHALL continue with the other languages

#### Scenario: No files
- **WHEN** no folder with languages exists
- **THEN** the application SHALL start in English

### Requirement: Translation Catalog Provenance

`docs/translating.md` SHALL record for every shipped language who or what wrote its first version, when, and whether somebody who speaks the language well has read it. AI-assisted catalogs SHALL start as `ai-assisted` and `unreviewed`. An AI agent SHALL NOT mark a catalog as reviewed. Private data SHALL NOT be used for translations.

The automated checks SHALL pass for a catalog before it ships, and the project owner SHALL accept it by merging it. A review SHALL change only the label of a language, not whether it is available.

#### Scenario: Agent-produced draft
- **WHEN** an AI agent adds a language
- **THEN** it SHALL be recorded, marked as `ai-assisted` and `unreviewed`, and shown as **AI draft**

#### Scenario: Review
- **WHEN** somebody who speaks the language well has read all texts of an AI-assisted catalog
- **THEN** its label SHALL become **AI-assisted · reviewed**

### Requirement: UI Code Without Text

An automated check SHALL fail if UI code passes text to users that does not come from a catalog. The German catalog SHALL translate every message, so that it can serve as a sample.

#### Scenario: Forgotten text
- **WHEN** a developer adds a button with a literal label
- **THEN** the check SHALL fail and name the file and line

### Requirement: Localized Layout and Input

The UI SHALL remain operable with longer translations and Unicode scripts at supported window sizes and text sizes, up to the existing 200 percent text-size setting. Wrapping or scrolling SHALL keep every control reachable, including settings navigation. Every shipped catalog SHALL have font coverage for its script. If the user chose a language whose script shares characters with other languages, such as Chinese, the system font SHALL be chosen for that language, and not for the language of the operating system.

Translated labels SHALL NOT become widget or scroll-area identities. Translating a label SHALL NOT change the action associated with a keyboard shortcut, button, menu item, or gesture, and SHALL NOT reset the selected settings page or scroll position.

#### Scenario: Long translation
- **WHEN** a translation is longer than its English source and the window is at its supported minimum size with 200 percent text
- **THEN** controls and settings navigation SHALL NOT overlap or become unreachable
- **AND** wrapping or scrolling SHALL expose all text and actions

#### Scenario: Non-Latin catalog
- **WHEN** a shipped catalog uses a non-Latin script
- **THEN** its text SHALL be rendered without missing-glyph placeholders

#### Scenario: Chinese on a system in another language
- **WHEN** the user chooses Simplified or Traditional Chinese in Settings, the system is in English, and its fonts have Chinese and Japanese shapes
- **THEN** the text SHALL have the shapes of the chosen language, without a restart

#### Scenario: Translated shortcut label
- **WHEN** a command's label is translated
- **THEN** its existing keyboard shortcut SHALL still invoke the same command

#### Scenario: Language change in Settings
- **WHEN** the language changes while a settings page is scrolled
- **THEN** the same page and scroll position SHALL remain selected
- **AND** widget identities SHALL NOT depend on the translated labels

### Requirement: Right-to-Left Layout and Bidirectional Text

Catalogs SHALL declare their text direction. For a right-to-left catalog, app-owned text SHALL use the correct reading direction and appropriate settings navigation and other non-fixed app-owned layouts SHALL be mirrored without changing stable widget identities or open work. Existing fixed geometry SHALL remain unchanged: docked panel positions, the module switcher's top-right location and order, and switch knob/text placement SHALL NOT be mirrored by this change.

App-message paragraphs SHALL use the supplying catalog's direction. User-content paragraphs SHALL use first-strong automatic direction, falling back to the active UI direction when no strong character exists. Neutral characters SHALL follow UAX #9 N1/N2 rules. Paths, URLs, endpoints, and technical identifiers SHALL use presentation-only left-to-right isolates; user-text arguments SHALL use first-strong isolates; ordinary numbers SHALL follow paragraph bidi rules. Isolate controls SHALL NOT be persisted.

Bidirectional display and text input SHALL preserve mixed left-to-right and right-to-left content, including file names, paths, numbers, and named arguments. Photo pixels, crop and mask coordinates, layer geometry, canvas content, exported images, catalog data, and automation payloads SHALL NOT be mirrored. An affected catalog SHALL NOT be presented as supported until its shaping, fonts, direction, layout, and native-review checks pass.

#### Scenario: RTL settings
- **WHEN** a user selects a right-to-left catalog while Settings is open
- **THEN** app-owned text and appropriate navigation SHALL use right-to-left reading order
- **AND** the selected page, scroll position, and open work SHALL be preserved
- **AND** the list of pages SHALL be on the right, rows SHALL start on the right, and choices in a bar SHALL go from right to left

#### Scenario: Fixed geometry is preserved
- **WHEN** a right-to-left catalog is active
- **THEN** docked panel positions, the module switcher's top-right location and order, and switch knob/text placement SHALL remain unchanged

#### Scenario: Mixed-direction input
- **WHEN** a user edits text containing Arabic, Urdu, Egyptian Arabic, or Shahmukhi Punjabi together with a Latin file name, path, number, or named argument
- **THEN** each run of text SHALL retain its correct direction and character shaping
- **AND** the values SHALL remain associated with the correct message arguments

#### Scenario: Logical isolate mapping
- **WHEN** an RTL paragraph contains the logical segments `[Arabic A][LRI "photo.jpg" PDI][Arabic B]`
- **THEN** visual runs SHALL place A at the right, the unchanged left-to-right `photo.jpg` isolate in the middle, and B at the left
- **AND** caret and selection mapping SHALL preserve the original logical text and argument boundaries

#### Scenario: Photo content is not mirrored
- **WHEN** a right-to-left UI language is active and a user views or edits a photo
- **THEN** the photo pixels, crop and mask coordinates, layer geometry, and exported image SHALL remain unchanged
- **AND** only appropriate app-owned navigation and text SHALL change direction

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

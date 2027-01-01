# Tasks: Content Credentials (C2PA)

## 0. Before the start
- [x] The project owner decides the four points in `design.md`
- [x] ADR: what is signed, with whose key, and that nothing is asked on the internet for checking (ADR-065)
- [x] Use the newest release of `c2pa` from crates.io, and repeat the tests of `design.md` with it
  - Checked on 2027-01-01: the newest release on crates.io is still 0.92.10, the exact version
    whose tests are recorded in `design.md` (2026-12-29), so those results carry over
- [x] `docs/dependencies.md`, `NOTICE`, and `deny.toml`, with the reason and the end of the exception
  - `deny.toml` ignores RUSTSEC-2023-0071 for `rsa` 0.9 (checking only, never signing with RSA;
    ends when `c2pa` allows `rsa` 0.10). `cargo deny check` passes
  - `packaging/notices.toml` gained the reviewed fallback entries for the sourceless crates that
    come with `c2pa` (25 under Apache-2.0, `brotli-decompressor 4.0.3` under MIT); each license was
    verified against cargo metadata on 2027-01-01. `NOTICE` is regenerated and `--check` passes
- [x] Measure how much larger the app gets, and how much longer builds take
  - Release binary of `lumenark-app`: 142.1 MB before, 165.0 MB with `c2pa` (+23 MB, about +16%;
    the "before" binary was built on 2026-12-28, so part of the delta may be other changes)
  - An incremental release build with the new crates took 6m57s on this machine; no baseline was
    measured
  - The lock file grows from 920 to 1054 crates (+134)

## 1. See credentials
- [x] Read them in `lumenark-services`, with own types, limits for the size, and without connections
  - `crates/lumenark-services/src/credentials.rs`: own types (`CredentialsState`, `Credentials`,
    `SignatureState`, `IngredientCredentials`), texts cut to 256 characters, decompressed
    manifest stores limited to 8 MB, `c2pa` compiled without HTTP features, remote manifests not
    fetched, nothing stored in the catalog. Eleven tests sign real JPEGs with made certificates
    (rcgen) and check the states of the signature; the states of earlier versions (ingredients)
    are the separate unchecked task below
  - Decisions found while implementing:
    - A v2 claim has no `claim_generator` string; the name of the device or program comes from
      `claim_generator_info`
    - A manifest can carry several actions assertions (created and gathered lists); all are read
    - Test certificates must fit the C2PA certificate profile: key usage digitalSignature, the
      EKU of C2PA claim signing (1.3.6.1.4.1.62558.2.1), and an authority key identifier
    - A validation state of Invalid maps to "changed after signing"; credentials that cannot be
      parsed at all map to "cannot be read"
  - Corrections that became checks:
    - `c2pa` turns on the `preserve_order` feature of `serde_json`, which Cargo unifies for the
      whole workspace. `settings_profile::apply` relied on the sorted key order of
      `serde_json::Map` and broke; it now sorts the rejected keys itself, and its existing test
      pins the order
    - Found by the review: the 8 MB limit is the setting `core.max_decompressed_manifest_size_in_mb`
      of `c2pa`, which bounds only brotli-compressed manifest stores (decompression bombs); an
      uncompressed store is bounded only by the size of the file. The test
      `a_compressed_manifest_larger_than_the_limit_is_unreadable` proves the enforced path, and
      the limit is a known gap for uncompressed stores (below)
  - Known limits: the C2PA context (with its certificates) is built on every call. If reading
    credentials in the background proves slow, cache it per trust list. The 8 MB limit does not
    bound uncompressed manifest stores (see above); a limit for them needs own parsing of the
    JUMBF box per format
- [x] Trust lists with their date and license, and a script that updates them for a release
  - `assets/c2pa/`: both PEM lists, the CC BY 4.0 license text, a README with the issue date
    2026-12-21, and `update.sh`, which downloads the lists and prints their issue dates. The
    services module bundles them with `include_str!` and shows the date
- [x] Setting for updating the lists, off by default, with "Update now", the date, and the last problem
  - `ContentCredentialsSettings` in the app settings, off by default; its key is in `WITHOUT` of
    `settings/profiles.rs`, so a profile neither contains it nor turns it on (test
    `test_profiles_do_not_turn_on_credential_updates`)
  - New settings page "Content Credentials": description (where the lists come from, that nothing
    about photos is sent), the toggle, "Update now" (only while updates are on), the issue date of
    the list in use, and the last problem. Texts in `en.ftl` and `de.ftl`
  - At the start, the app downloads newer lists in the background if updates are on and the list
    in use is older than a week, never because a photo is shown
  - Tried in the running app on the owner's Fedora/Wayland/GNOME desktop on 2027-01-01: the page
    shows the description, the toggle (off by default), and the date of the list in use. "Update
    now" downloaded the real lists from the C2PA address and stored them in
    `config_dir/c2pa/lists.json`; the remote list had the same issue date 2026-12-21 as the
    bundled one, so the display correctly stayed unchanged (only a newer list replaces the
    bundled one)
  - Correction from that try, made a check: an update whose downloaded list is not newer than
    the one in use now says so explicitly ("The list in use is already the newest", new message
    `content-credentials-already-newest`, en + de), and such a list is not stored at all, so an
    older list can never replace a newer downloaded one (before, the store was overwritten
    unconditionally). `update_trust_lists` returns `TrustListUpdate::Updated` or `::NotNewer`.
    Tests: `an_older_list_does_not_replace_a_newer_downloaded_one` (same date and older date
    after a newer downloaded list), and `a_downloaded_list_that_is_not_newer_is_not_used` now
    also checks that nothing is stored
  - Tried in the running app on the owner's desktop on 2027-01-01: after "Update now", the app
    says explicitly that the list in use is already the newest (from 2026-12-21) and that
    nothing was changed
  - Correction from the review, made a check: turning updates off removed nothing, so a
    downloaded list stayed in use, against the scenario "Turn off updates". The toggle-off now
    removes the stored lists (`remove_stored_trust_lists`, test
    `turning_updates_off_goes_back_to_the_release_list`), a hand-edited store date that is not
    YYYY-MM-DD is not used, and the settings page shows the remembered date of the list in use
    instead of reading the stored lists on the UI thread on every repaint
  - Correction from the second review, made a check: an update that finished after the user
    turned updates off wrote the store again. `finished_update` decides the outcome (test
    `an_update_that_finishes_after_turning_updates_off_is_discarded`): a kept update only while
    updates are on, otherwise the store is removed again
- [x] Download with HTTPS only, limits, and a check before a list is used. Tests with a local server: damaged, too large, and
  interrupted lists, a signer that was taken off, and no connection while only reading
  - `credentials/update.rs`: HTTPS only (plain HTTP accepted solely on loopback, for the tests;
    production passes `TRUST_LIST_BASE_URL`), no redirects, timeouts, 1 MB limit per file,
    validated by loading them as trust anchors before use, stored atomically in
    `config_dir/c2pa/lists.json`, complete replacement
  - Decisions found while implementing:
    - The PEMs carry no date; the issue date comes from their JSON companions, so four files are
      downloaded. The newest list wins by comparing ISO dates as strings
    - `trust_lists(config_dir)` only reads from disk and never connects; the app calls the update
      solely when the setting is on
  - Fifteen tests with a local server: valid update end to end (a signed photo becomes trusted),
    signer taken off (becomes unknown signer), damaged, too large, interrupted, server error,
    missing issue date, not-newer list, older list after a newer downloaded one, turn-off removes
    the store, damaged store (also with a hand-edited date), HTTPS enforcement, no store without
    an update, and `reading_the_lists_never_connects` (the read path asks the server nothing)
- [ ] The states of `design.md`, also for credentials of earlier versions
- [x] Info panel and window with the details, in the background
  - Implemented in `develop/credentials.rs`: the mark in the info of the Develop module (History
    tab), read in the background when the info is shown, and a window with the details (state,
    signer, issuer, time, device or program, edits, AI use, earlier versions with their states,
    date of the trust list). Texts in `en.ftl` and `de.ftl`; all names from the file stay raw
    values shown as plain text. All automated checks pass (643 app tests, 21 credentials tests,
    clippy, fmt, check_docs)
  - Tried in the running app on the owner's Fedora/Wayland/GNOME desktop on 2027-01-01, with the
    signed test photo from `target/try-app/photos/` (unknown signer): the mark "Signed by an
    unknown signer" shows in the info of the History tab after the background read, and clicking
    it opens the "Content Credentials" window with the details. The other states have their
    service tests; trying each of them in the app is the separate task below
  - Correction from the owner's try, made a check: the first testing instructions pointed to the
    wrong tab, and the owner could not find the details window. The mark lives below the camera
    data in the History tab; `docs/release-checklist.md` now names that place for the hand check
    (a feature-map row follows when the specs are merged at the archive, because
    `check_docs.py` validates its requirement names only against `openspec/specs/`)
- [ ] Damaged, very large, and misleading credentials as tests
- [x] Export tab and report: number of photos whose credentials are not kept
  - The Export tab warning is implemented: `has_credentials` in `lumenark-services` reads the
    manifest without verifying it (cheap enough for every queued photo), and the export settings
    panel warns above the export button when queued photos have credentials that the export does
    not keep. DNG exports are unchanged copies and get no warning; publishing to a gallery alone
    gets none either. The check runs in the background and is keyed to the queue and the format.
    Texts in `en.ftl` and `de.ftl` (plural on the count). All automated checks pass.
  - The report repetition is implemented too: when the export finishes and the check found
    credentials that were not kept, the status summary uses a new variant
    (`export-status-summary-credentials-lost`) that appends "Content Credentials not kept (N)".
    New message key, so other locales fall back to English; en.ftl and de.ftl are complete.
    Formatting tested in `test_summary` and the messages tests.
  - Tried in the running app on the owner's Fedora/Wayland/GNOME desktop on 2027-01-01: with the
    signed test photo in the queue, the warning shows above the Export button, and after the
    export the status summary carries "Content Credentials not kept (N)". The headless try-app
    route stays blocked (the owner declined installing the packages it needs); the DNG exemption
    and the plural forms are covered by the automated tests
  - Correction from the review, made a check: the report counted the lost credentials only when
    the background check still matched the current queue and format, so an export could lose
    credentials with no warning and no report note. Now the count is computed on the export
    thread from the photos that are exported and travels with the result, and the export buttons
    (also Continue and Retry in the status bar) start only once the check for the current queue
    and format is final. Tests: `test_dng_exports_keep_credentials` (the DNG exemption wins even
    over a positive count) and `test_credentials_lost_warning_plural` (one/other). Known limit:
    with "Camera JPEG" for RAW+JPEG pairs the count reads the queued photo's own path, not the
    companion JPEG
  - Correction from the second review: the publish dialog (export and publish) now also waits
    for the final check before its Publish button starts the export, and the Export button shows
    the disabled hint while the check is pending that is exported
- [ ] Try files of real cameras and other programs, and note which ones

## 2. Certificate
- [ ] Part 1 was released, and users asked for signing
- [ ] Choose certificate and key, check them, and explain each reason for a refusal, such as RSA or an end in the past
- [ ] Key in the keychain, and tests that it is not in profiles, backups, logs, and shared projects
- [ ] Say before whether checking tools will recognize the signer
- [ ] Remove the certificate and its key

## 3. Sign exports
- [ ] Find the names in the standard for all edits, also those of AI and plugins, with a test that finds edits without one
- [ ] Sign as the last step, check the result, and replace an existing file only after that
- [ ] Original with and without credentials, and without them if metadata is left out
- [ ] HDR in JPEG: a correct list of pictures, or no signature with a hint before
- [ ] Export tab, export presets, and the queue after a restart
- [ ] Galleries with their own choice
- [ ] Time stamps with an address of the user
- [ ] Check signed files of each format with a public checking tool

## 4. Finish
- [ ] Merge the specs, archive the change, and update the roadmap and the release checklist

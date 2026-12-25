ADR-021 remains in force. The bundled Lensfun data stays a separate CC BY-SA 3.0 work; its LGPL library is not used. `lumenark-image` owns XML parsing and correction math. `lumenark-services` owns import, persistence, detection, and backup workflows. `lumenark-app` owns only the file picker, lens-panel controls, background-task wiring, and status messages.

An imported profile is converted to the same `LensProfile` as a built-in profile when selected. The evaluated values remain in the edit graph, so later database or profile-file changes do not alter finished edits. No edit-graph version change is needed.

## Profile Registry

Extend `LensDatabase` with a separate collection of imported databases. Lookup iterates bundled and imported entries without mutating the bundled vectors. The process-wide database is protected by an `RwLock`; lookups hold a read guard only while cloning the selected name or calculated profile. Startup loading and import publication use a write guard. Poisoned locks are recovered rather than panicking.

Each imported lens and camera records its origin so the service can return owned `LensChoice { name, imported }` values. Owned values avoid returning references into a lock guard. Detection is calculated in `open_loaded`, not stored in `LoadedPhoto`, so pending and read-ahead reads cannot retain stale identities. Already-open sessions refresh detection after import without changing their edit graphs.

## XML Validation

Accept a `<lensdatabase>` root and the Lensfun elements already understood by the parser. Plain XML and gzip-compressed XML are decoded to UTF-8 text. `MultiGzDecoder` reads every member and rejects malformed members and trailing non-gzip data, preventing valid-looking prefixes from being accepted.

Reject invalid XML, a wrong root, empty files, files with no usable lens, malformed required fields, non-finite or non-positive dimensions/focal lengths/apertures, unsupported calibration models, and invalid calibration values. Validate every lens/camera/mount entry before publishing any part of a file; unknown unrelated root elements may be ignored for forward compatibility. Generic bundled lens entries without calibration remain valid but are not usable profiles.

The service reads at most 16 MiB of input and 64 MiB of decoded XML. `roxmltree::ParsingOptions::nodes_limit` caps each imported DOM at 250,000 nodes; the bundled file has about 73,000 nodes. DTD and external entities remain disabled. A library is limited to 1,024 files and 256 MiB of decoded XML in total. Backup decompression uses the same total budget and moves buffers into validation instead of cloning them.

The supported models are `ptlens`, `poly3`, and `poly5` distortion; `linear` and `poly3` TCA; and `pa` vignetting. Converted coefficients are checked for overflow. `profile_checked` tests the default correction at the actual photo size; later slider changes are validated again for their actual settings rather than rejecting a valid profile for a hypothetical combination of every extreme. Shared warp validation uses signed bounds for the complete continuous sampling domain, including interior pixels and filter margins, conservative bounds for every polynomial intermediate and corrected coordinate, and exact cubic light extrema from derivative roots for a dependency-free gain-sign bound. Negative or non-finite gain is rejected. There is no arbitrary f16-sized gain ceiling: finite positive output above that range is clipped to finite f16 values by CPU/GPU rendering as a final safeguard. CPU rendering rechecks each actual calculation. GPU frame construction retains the whole-domain early bound, and the sample compute shader also checks its actual f32 intermediates, gain, and corrected coordinates. Invalid shader samples set an atomic flag; after submission the renderer reads that flag back and returns `ImageError::LensCorrection` before returning any texture, so GPU rounding cannot silently clamp an invalid correction into a seemingly valid image. This readback waits only for passes with lens correction enabled. Warp construction, rendering, upright/subject/template searches, repair searches, coordinate/color pickup, and library/look/layer thumbnails return `ImageError::LensCorrection` rather than converting failure to a neutral correction or quiet placeholder. `open_loaded` and renderer plans also validate saved or newly edited corrections, and the desktop shows the error.

## Names and Matching

Profile display names must be unambiguous for manual selection. Same-name entries may share a resolved group only when they are exact duplicates or have different sensor crop factors. Different measurements for the same name and crop factor reject the complete file. If a resolved name is already used by the bundled database or an earlier import, assign one free `Name 2`, `Name 3`, … name to the group. Never replace an existing entry. Original Lensfun names remain available for metadata scoring.

Automatic matching remains conservative. Equal competing lens matches and disagreeing duplicate camera mounts or crop factors produce no detection. A known camera without adapter data does not fit every mount; only an unknown camera retains that fallback. The fixed-lens shortcut is restricted to bundled cameras and bundled lenses, so imported lowercase mounts cannot bypass name scoring. Detection never enables correction by itself.

## Persistence and Backup

Store each validated file as normalized UTF-8 XML named `<sequence>-<blake3-hash>.xml` in a `lens-profiles` folder next to the default catalog. Sequences are contiguous from one, preserving import order and conflict names. The hash deduplicates plain and gzip inputs with identical text and is verified against the content on every load and restore.

Write through a temporary file in the same folder and persist without clobbering an existing destination. This is a no-overwrite guarantee, not an unconditional atomicity or power-loss durability claim on every filesystem. Reimporting identical text does not publish a duplicate. Every sequence path for that content is tracked; after a complete preflight, all externally deleted paths are recreated, with cleanup if a later write fails.

Loading is all-or-nothing. Invalid XML, unreadable files, invalid filenames, hash mismatches, excessive totals, and sequence gaps leave the previous imported collection unchanged and are logged. This prevents a damaged or deleted early file from renumbering later profiles. Directory enumeration stops at the file limit instead of buffering an excessive folder, and comparisons with existing files read at most one byte more than expected. Backup creation fails rather than silently omitting a damaged part of the library.

Add the folder to the existing add-on backup/restore workflow under `lens-profiles/`. Backup packs the exact validated byte snapshot rather than reopening paths, so later external changes cannot alter or omit content. Restore validates safe filenames, hashes, XML, file count, and total decoded bytes without overwriting existing files. It restores each exact sequence name, including when different sequence files contain identical XML, preserving contiguous sequences and conflict-name order. If the resulting library cannot be loaded, files created by that restore are removed, successful-addition counts are rolled back, and the previous library remains active. Lens corrections do not depend on the file after their values have been saved in an edit graph, so they are not reported as missing add-ons.

## UI and Tasks

Add **Import…** next to **Choose lens…** in the Lens panel. The picker accepts `.xml` and `.xml.gz` and allows multiple files. Each file is read and validated in a background task. The panel shows a spinner while imports are running and reports imported lens counts, renamed names, duplicates, or the file-specific error in the status bar. Importing refreshes detection in open sessions without changing their edit graphs or automatically applying a profile.

The searchable list returns owned choices and marks imported entries. Changing photos resets only transient search/selection state, not the persisted library.

## Dependencies and Compatibility

No new dependencies are required: `roxmltree`, `flate2`, `blake3`, `tempfile`, and `rfd` are already present. `docs/dependencies.md` records the separate terms of user-supplied profiles. `NOTICE` is regenerated because it embeds `assets/lensfun/README.md`; no crate or license coverage changes. Linux, macOS, and Windows use the same service code and file-dialog path.

## Tests

Cover plain, split-member, malformed, and trailing gzip data; every supported calibration model; malformed XML/root/fields; unsupported models; non-finite and downstream overflow, including vignetting intermediates and interior-only overflow; DOM, per-file, total-library, and directory-enumeration limits; duplicate content, external deletion/growth, and validated backup snapshots; same-sensor and camera ambiguities; fixed mounts; contiguous reloads and hash mismatches; no-clobber failures; duplicate-content round-trips and reimport repair; and backup restore cleanup/reporting. Verify imported and built-in search/selection, fresh detection at session opening, focal/aperture interpolation, continuous-domain safety for actual slider settings and outside-photo views, finite f16 output, visible errors for invalid saved graphs across rendering/tool/thumbnail paths, and preservation of saved `LensProfile` values. App tests cover owned list choices and import status where practical. Real desktop testing with a lens absent from the bundled database remains required.

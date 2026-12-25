## Summary

Let photographers import their own Lensfun XML lens profiles for lenses that are absent from the bundled database.

## Why

The bundled Lensfun database covers many lenses, but not every lens, adapter, or privately measured profile. Photographers currently cannot use their own measurements without changing the application's built-in data.

## What Changes

- Add **Import…** beside lens selection in the Develop Lens tab.
- Accept Lensfun XML (`.xml`) and gzip-compressed XML (`.xml.gz`) files containing one or more lenses.
- Validate the complete file before changing the local profile library.
- Keep imported profiles separate from the bundled database, persist them across restarts, and include them in catalog backups.
- Make imported lenses available in the searchable lens list and in metadata matching, with imported entries identified in the UI.
- Preserve the existing rule that a detected profile is not applied until the user enables it.
- Resolve display-name conflicts with numbered names instead of replacing an existing profile.

## Decisions

- Reuse the existing Lensfun parser, correction math, GPU rendering, and `LensProfile` values saved in the edit graph.
- Support the calibration models already implemented by Lumenark: `ptlens`, `poly3`, and `poly5` distortion; `linear` and `poly3` TCA; and `pa` vignetting.
- Store validated, normalized XML under the user's Lumenark data directory, content-addressed by a hash so reimporting the same file is idempotent.
- Bound input, DOM nodes, and total library size, parse imports off the UI thread, and write through temporary files without clobbering existing files.
- Do not add Adobe LCP or another profile format in this change.

## Out of Scope

- Automatically applying a correction without the existing user action.
- Replacing or editing the bundled Lensfun database, or downloading database updates.
- Adobe LCP, DCP, or proprietary lens-profile formats.
- A profile manager with rename/delete controls; these can be a later change.
- Changing correction formulas, edit-graph versions, or original image files.

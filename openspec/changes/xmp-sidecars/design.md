# Design: XMP Sidecars

ADR-027 decides who wins and which fields are used. This describes the rest.

## Changing files of other applications

A sidecar often contains hundreds of settings of Lightroom or the history of darktable. Writing a
new file would delete them. Lumenark therefore finds its properties with `roxmltree`, which is a
dependency already, and replaces only their text. Everything else stays byte for byte.

- Replaced: `xmp:Rating`, `xmp:Label`, `dc:subject`, `lr:hierarchicalSubject`, and everything in
  the namespace `lumenark:`
- The result is read again before it is written. If it does not contain what it should, or the
  existing file is damaged, the file does not change and the user is told
- Files are replaced completely or not at all, and only if their content changes

## Names

| Name | Used by | Written |
|---|---|---|
| `photo.cr3.xmp` | darktable, digiKam | By default |
| `photo.xmp` | Lightroom, Capture One | If it exists, or if chosen in the settings (RAW only) |

`photo.xmp` belongs to the RAW file if there is also a JPEG with that name. If both sidecars exist,
the latest one is read and both are written.

## Noticing changes

Triggers in the catalog count the changes of each photo in the table `sidecars`. No code that
changes photos can forget it, and nothing is lost if the app ends early. A background task writes
the outdated ones, a few seconds after a change and before the app asks about a backup.

Photos that were in the library before are outdated as well, so turning the setting on creates
sidecars for all photos with ratings, keywords, or edits.

## Sidecars that nobody read

ADR-027 lets the catalog win. A photo that was imported by an earlier version can have a sidecar
that Lumenark never read, for example with keywords from Lightroom. Overwriting it would delete
them although nobody made a decision. If such a file contains something that the catalog does not,
it stays as it is and the settings list it. The user can re-import it or overwrite it.

## Re-import

Replaces rating, label, flag, and keywords. Edits are replaced only by those of Lumenark, as a new
step in the history. Virtual copies have no sidecar, so nothing happens to them.

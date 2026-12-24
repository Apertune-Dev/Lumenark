# Design: XMP Sidecars

ADR-027 decides who wins and which fields are used. This describes the rest.

## Changing files of other applications

A sidecar often contains hundreds of settings of Lightroom or the history of darktable. Writing a
new file would delete them. Lumenark therefore finds its properties with `roxmltree`, which is a
dependency already, and replaces only their text. Everything else stays byte for byte.

- Replaced: `xmp:Rating`, `xmp:Label`, `dc:subject`, `lr:hierarchicalSubject`, and everything in
  the namespace `lumenark:`
- Replaced only if the catalog has another value: title, caption, copyright, creator, location, and
  capture time. Files can contain more than the catalog, such as translations and time zones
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

## Saving on request

The menu of the selected photos saves their edits and metadata to sidecars, also if writing is off
in the settings, and even if nothing changed since the last time. Unsaved edits of the open photo
are saved first. It uses the same rules as writing after changes: other content of the files stays,
and files that nobody read are only overwritten after asking. Photos without anything to save get
no file, and virtual copies are left out. The status bar tells how many there were of each.

It runs as the same background task as writing after changes, so both never write a file at once.

## Re-import

Replaces all metadata, like a new import of the photo. Edits are replaced only by those of Lumenark, as a new
step in the history. Virtual copies have no sidecar, so nothing happens to them.

If the first entry of a photo was removed, a virtual copy takes its place. `lumenark:VariantId`
shows that the sidecar has the edits of the removed entry, so the copy keeps its own.

## Sources of an import

1. The sidecar
2. XMP inside of the photo
3. EXIF data: creator, copyright, location, capture time, and the rating if there is no XMP

The first file with XMP provides rating, label, flag, keywords, and edits, even if it has none.
Otherwise, a keyword that was removed in Lightroom would come back from the photo. Texts, location,
and capture time are filled from the next source, because darktable and others leave them out.

The caption of EXIF data is ignored, because many cameras write their own name there. The
modification time of a file, which replaces a missing capture time, is never written to XMP.

Photos without a sidecar do not get one because of an import. Later changes write everything.

## Exports

| Choice | Content |
|---|---|
| All (default) | EXIF data of the camera and the metadata of the catalog |
| None | Only the color profile |
| Custom | Camera and date, location, title and caption, copyright and creator, keywords, rating and label, edits |

- The catalog wins: EXIF data that contradicts it is left out
- XMP, IPTC data, and resources of Photoshop inside of the original are never copied. They could
  contain a location that the user excluded, or old values
- Notes of the camera manufacturer have an unknown format, so they are only kept with all metadata
- Flags are only useful in the library and are not exported
- Edits are not part of all metadata. Exported ones are marked with `lumenark:AlreadyApplied`,
  because importing the photo must not apply them twice
- A copy of the original (DNG) stays unchanged. The app says that it includes the location

`image` supports XMP in none of its encoders. TIFF and WebP use `tiff` and `image-webp` directly.
JPEG, PNG, and AVIF files are completed after encoding.

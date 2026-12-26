# Design: Presets and Keywords on Import

## Adding to a photo

What comes from the file and what the import adds stay separate in `NewPhoto`. The catalog first
stores the photo as its file and sidecar describe it. Then it adds the keywords and edits, in the same
transaction. The edits are a step of the history, so the user can undo them. Both mark the sidecar as
outdated, like any other change.

Photos whose sidecar contains edits of Lumenark keep these. They still get the keywords. Photos that
the library has already are not changed.

## The previous photo

The watcher remembers the last new photo and reads its adjustments from the catalog before the next
import, so later changes of the user count. If the user removes the photo from the library, its last
known adjustments are used.

Files that are imported together all start with the adjustments of the photo before them.

## RAW and JPEG

If the JPEG arrives first, both photos start with the same edits. Combining them asked about every
JPEG with edits. Now it asks only if these differ from the edits of the RAW photo.

## Import presets

An import preset refers to a develop preset by its name, so changes of that one apply. If it does not
exist any more, the import does not start, and the user sees why. Import presets are saved next to the
other presets and are a part of backups.

The choices are not remembered for the next import. Keywords of another client would be easy to miss.

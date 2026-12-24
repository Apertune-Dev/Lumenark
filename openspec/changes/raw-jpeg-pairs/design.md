# Design: RAW and JPEG Pairs

## The JPEG is not a photo

The table `companions` has the path and the hash of a JPEG for the path of a RAW file (ADR-028).
Virtual copies of the RAW photo share it. Triggers keep the table correct when a RAW file moves, and
when its last copy is removed from the library.

## Which files belong together

When importing, files with the same name in the same folder belong together, if there is exactly
one RAW and one JPEG file. Upper and lower case do not matter. Memory cards and cameras use their
own folders for the comparison, so that numbers that repeat do not mix up photos.

In the library, the user selects the photos. The files may be in different folders then, if the
capture times that the camera stored are the same, with a tolerance of two seconds.

## Importing

- Each JPEG comes right after its RAW file. It gets the same folder and name, also if the RAW file
  got a number because its name was taken
- The JPEG is imported as a photo of its own if the RAW file failed, if the RAW photo has another
  JPEG already, or if a sidecar of the JPEG has edits of Lumenark
- Files that the library has already stay as they are. Importing a folder again does not combine
  photos that the user separated
- Ratings, labels, keywords, and texts that only the JPEG has are added to a new RAW photo
- Like other files, a moved JPEG is found again by its content

## Combining and separating in the library

- The RAW photo stays, with the folders and keywords of both. What only one of them has is kept
- If both have different ratings, labels, flags, or texts, or if the JPEG has edits, the user
  chooses which ones to keep. Edits of the JPEG become a new step in the history of the RAW photo
- JPEG photos with virtual copies are not combined, because the edits of the copies would be lost
- When separating, the JPEG becomes a photo with the same metadata and folders, without edits
- No file is moved, changed, or deleted

Sidecars are written for the RAW file only. Backups contain the pairs, because they are in the
catalog.

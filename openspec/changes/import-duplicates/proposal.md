# Proposal: Choices for Duplicates When Importing

## Why

- Files that the library had already were always skipped. The spec asks for a choice between
  skipping, importing as a variant, and replacing
- A better file of the same shot, for example a larger export, was added without telling the user
  that the library has another one
- Nobody can decide without seeing the photos

## What Changes

- The import view marks photos that the library may have: identical files, and other files with the
  same name and capture time
- A comparison shows the new file next to the photo of the library, with synchronized zoom, the
  differences between the files, and thumbnails of all versions and virtual copies
- The user chooses for each photo, or for all similar ones: skip, replace, or keep both
- A replaced photo keeps its edits, rating, keywords, folders, and virtual copies

## Not Included

- Finding photos that only look similar
- Choices for watched folders and tethering, where nobody is asked. They skip identical files
- Deleting files that were replaced
- Undoing a replacement in the Library

## Impact

- No change of the catalog format. Without a choice, an import does the same as before

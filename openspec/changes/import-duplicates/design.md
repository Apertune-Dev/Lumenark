# Design: Choices for Duplicates When Importing

## What counts as a duplicate

| | Same content | Same shot |
|---|---|---|
| Folder | Same BLAKE3 hash | Same name and capture time, other content |
| Camera | Same name, size, and time, because the content is unknown until the download | Same name and time, other size |
| Without a choice | Skipped | Imported as another photo |

- The number that an import adds to a name that is taken is ignored. Photos of a series have
  different names, so they do not match, even if they were taken in the same second
- For folders, the capture time must be stored in the file. The date of a file says too little
- A RAW file only matches RAW files, because the same edits look completely different on a JPEG
- If the library uses the very file at the source, there is nothing to decide

## Replacing

- The catalog entry gets the new path, format, hash, and size. Virtual copies share the file, so
  they change as well. Edits use fractions of the photo and fit to another size
- The capture time comes from the new file, unless the user has changed it
- The previous file is never deleted. The user may have other uses for it, and it is the only way
  back
- XMP sidecars of the new file are not read or moved, because the library has the metadata that counts
- Only one file can replace a photo. Choosing a second one resets the first one to "Skip"
- For a RAW and JPEG pair, the choice for the RAW file is about both files

## Comparison

- It replaces the grid of the import view. The choices for the import stay visible
- While "Replace" is chosen, the new file is shown with the edits of the library, so that the user
  sees the result
- Photos on a camera cannot be opened, so only their small preview is shown

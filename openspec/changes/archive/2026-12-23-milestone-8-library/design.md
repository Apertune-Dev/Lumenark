# Design: Milestone 8 — Library

## Catalog
Schema version 3 adds `captured_at`, `rating`, `label`, and `flag` to `images`, and the
tables `folders` (a tree) and `folder_images` (which photos are shown where). Deleting
a folder or photo deletes its rows in `folder_images`, never a photo. Virtual copies
start in the folders of the photo they were made from.

## Import
`ImportJob` runs on another thread with a connection of its own to the catalog. For each
file:

1. Skip it if its content is in the library (BLAKE3). Only add the photo to the folder.
   If the file of that photo is missing, the photo uses the imported file from now on
2. Create the file in the destination. This fails if the name is taken, so no
   file can be overwritten, and a number is added
3. Copy, write to disk, read the copy again, and compare the hash
4. Add the photo to the catalog
5. Delete the source if the user chose it

The source is deleted last, so the photo is never only half stored. Duplicates, failed
files, and other formats stay on the memory card. Deleting is off until the user
switches it on.

A folder is on a camera if it is in a `DCIM` folder or contains one. Those files
must be copied, because the card will be removed.

## Library
`Library` keeps all rows except for edits in memory. Filtering and counting need no
database access. Changes are written to the catalog first.

## Thumbnails
384 pixels, with edits, stored as JPEG in the cache folder. The name contains a hash of
the file hash and the edits, so an outdated one is never shown after a
restart. The grid requests only visible ones, at most three at a time, because each
needs memory for the whole photo.

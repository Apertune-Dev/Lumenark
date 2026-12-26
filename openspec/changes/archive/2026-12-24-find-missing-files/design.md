# Design: Find Missing Files

## Which files are missing

A background task checks all files when the app starts, after importing, restoring a backup, or
finding files, and when the user asks for missing photos. It runs again when the window gets the
focus while files are missing, because a disk may have been connected. Files in a folder that does
not exist are not checked one by one, which is faster if a disk is not connected.

"Missing" is a state of the computer and not of the photo. It is not stored in the catalog, and
smart folders cannot use it.

## Finding files

A file is only connected with a photo if its content is the same (BLAKE3 hash). A file that belongs
to another photo of the library is never used.

- **Choose the file of one photo:** the difference between the old and the new path tells which
  folder was moved. All other missing files from there are looked for at the new place, also in
  subfolders. The file may have a new name
- **Search a folder:** all missing files are looked for by name in a folder and its subfolders. If
  several files have the same name and content, the one with the most similar path is used

JPEG files that belong to a RAW photo are found in both cases. No file is moved or changed. Edits,
metadata, and virtual folders stay as they are. The search can be stopped, and what was found until
then stays.

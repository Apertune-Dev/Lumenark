# Design: Similar Photos

## Two kinds of hashes

| | BLAKE3 | Perceptual hash |
|---|---|---|
| Describes | The bytes of a file | What the photo looks like |
| Same hash | The files are identical | The photos may be similar |
| Used for | Skipping duplicates, as before | Suggestions, which the user confirms |

Nothing is skipped, replaced, or deleted because of a perceptual hash.

## The hash

1. The brightness (linear light, Rec. 709) of the photo without edits is averaged in a square of
   64 × 64 parts, whatever the shape of the photo, and encoded like sRGB with 12 bits. Transparent
   parts are black
2. A discrete cosine transform describes the square with 16 × 16 waves
3. Each of the 255 bits tells whether a wave is positive. The average brightness is left out

- The usual pHash compares waves with their median. Their signs need no median, and are the reason
  why the hashes of the turned and mirrored photo follow from the bits: mirroring inverts every second
  column or row, and turning also swaps both directions. One stored hash is enough
- After averaging, only integers are used, and a test checks one hash bit by bit. The result does not
  depend on the computer
- Photos with fewer than 96 strong waves have no hash. These are black frames, clear skies, or simple
  drawings, which would be similar to many others. Identical files are still found by BLAKE3
- It needs about 40 lines of code and no new crate

`PerceptualHash` in `lumenark-core` is the type, with its version, the format for storing it, and the
comparison. `perceptual_hash` in `lumenark-image` calculates it from pixels.

## Limits

Up to 72 different bits count as similar, and up to 40 if one photo was turned or mirrored. The
[evaluation](evaluation.md) explains why.

## Known limits

- Removing 10% or more of the width and height, or tilting by several degrees, changes too many bits
- Photos of a burst are as similar as copies. Together with the capture time, the application can tell
  the user which of both is likely, but not decide it
- A very different development of a RAW photo can look too different from the JPEG of the camera

## Hashes in the catalog

- The table `perceptual_hashes` (catalog version 19) has one row for each content (BLAKE3) with the version
  of the algorithm. Virtual copies and identical files share it, and replaced files need a new one
- A photo that shows too little has a row without a hash, so that it is not decoded again
- Triggers delete a row with the last photo that has the content. If the deletion is undone, the hash is
  calculated again
- Rows of another version or with damaged content count as missing

## Calculating them

`calculate_perceptual_hashes` gets the photos that the user wants to compare, and only decodes those whose
content has no hash.

- Up to three photos are decoded at the same time, because each needs memory for a complete photo. One
  processor core is left for the application
- Every hash is stored at once. After cancelling or a crash, the next call continues with the rest
- The content of each file is compared with the catalog first. A file that another program changed gets no
  hash, because it would belong to another photo
- Missing, changed, and unreadable files are reported and tried again the next time: a drive may be
  connected, or a decoder for HEIC installed until then
- It does not start by itself. Decoding a large library takes long, so the user decides when that happens

## Groups

`find_similar_photos` compares all given photos. Files with the same content belong together even without a
perceptual hash, which also applies to videos.

- Similarity is not transitive: A can be similar to B, and B to C, but not A to C. Each group needs one
  member that is similar to all others, so that a series cannot connect photos that have nothing in common
- The most similar photos are combined first, so that two copies are never separated by a third photo that is
  only a bit similar
- A photo between two groups is only in one of them. In rare cases, a photo stays alone although it is
  similar to a member of a group. Searching again after deciding about the group finds it
- Each photo remembers its 32 nearest partners. A time lapse has millions of pairs otherwise
- RAW photos come first in a group, then those with the most pixels. This is only an order, not a
  recommendation to delete the others

Measured with generated hashes on four cores, in a release build:

| Photos | Time |
|---|---:|
| 10,000 without similar ones | 0.5 s |
| 20,000 that are all similar | 7 s, with 76 MB of memory in total |
| 100,000 without similar ones | 38 s |

## Import view

- "Look for similar photos" is off at first, because every new photo must be decoded for it. Only photos that
  are not identical and not the same shot are compared
- The library is compared as far as its hashes are known. The view says how many photos are missing, and that
  "Find similar photos…" calculates them. The import does not do that itself, because it can take long
- Similar photos are the third kind of match, after identical files and files with the same name and time. They
  use the same comparison and choices. Without a choice, they are imported
- There is no button to decide about all similar photos at once. It stays for the other two kinds
- The view gives the import what it found out: the perceptual hash of each new photo that was compared, by its
  BLAKE3 hash. The import stores it with the photo, so that the next search does not decode it again. A file that
  changed in the meantime has another BLAKE3 hash, so it cannot get a wrong one
- For this, new photos are also decoded if the library has nothing to compare them with
- A RAW file and another format cannot replace each other, because the same edits look different
- Photos on a USB camera are not compared, because only a small preview can be read before the import

## Library

- "Find similar photos…" searches what the grid shows, so folders and filters limit it. The status bar shows the
  progress and can stop it. If the user does something else in the meantime, a button there opens the result
- One photo of each group stays, and the others are compared with it side by side. The user can swap them
- The choices are the same as for imports: remove the photo, let the one that stays use its file, or keep both.
  Both stay until the user decides otherwise
- Nothing changes before "Apply choices…" and a confirmation. Closing with open choices asks as well. Only keeping
  photos needs no confirmation
- Removed files stay on disk unless the user chooses the trash in the confirmation. The trash uses the same checks
  and report as "Delete from disk…"
- Virtual copies share the file, so they are removed with it

## Using the file of another photo

- `Catalog::resolve_similar` removes the other photo and changes the file of the one that stays in one
  transaction. Edits, rating, keywords, folders, and virtual copies of the photo that stays do not change
- It keeps its capture time if the user changed it, or if the other file only has an estimated one
- The step can be undone, because the catalog knows everything about both files. Moving files to the trash clears
  the undo steps, as before
- Not possible for RAW photos with a JPEG companion, which would not belong to the new file
- The sidecar of the new file counts as unknown, because it was written for the other photo

## Photos that the user keeps

"Keep both" is remembered, so that a burst is only shown once. Photos without a choice are undecided and are found
again.

- A decision is a list of file contents that all stay next to each other (`kept_decisions` and `kept_files`, catalog
  version 21). A burst of 100 photos needs 100 rows, not one for each of its 4,950 pairs
- The search does not count two photos of one decision as similar. A new photo is still compared with all of them, and
  the group marks the others as "Kept before". Keeping the new one next to one of them is enough for the whole group
- Identical files have the same content, so a decision also has their number. One more copy is a new question
- Contents, not photos: virtual copies share it, a photo that gets another file is a new question, and a photo that was
  removed and comes back is still known. Nothing deletes decisions with their photos
- It is a part of the same undo step as the other choices. "Show … kept before…" searches without the decisions, for
  example to remove a photo after all
- The import view stores it for a photo with an explicit "Keep both", next to each photo that it was compared with. A
  photo that is imported without a choice is undecided
- Stored imports contain the hashes and these photos, so that they are not lost if the import continues later. Both are
  optional there. If storing them fails, the import still succeeds, and the next search asks again

## New photos among each other

- The scan already knows the BLAKE3 and perceptual hash of each new photo that it compared with the library. Once the
  last one is known, it puts them into groups with the same rules as the Library, and leaves out what the user kept
  together before. Nothing is decoded again
- It comes at the end, not step by step, because one more photo can change the groups while the user decides
- Photos that the library already has, as an identical file or as the same shot, are not part of it. They are a
  question about the library
- A RAW and JPEG file of the same shot that the user imports separately are no group of their own
- One photo of each group stays and the others are compared with it, like in the Library. The choices are "Skip" and
  "Keep both", because new photos have no edits that another file could use. Skipping deselects the photo in the grid
- Photos without a choice are imported, but not remembered as kept. Of identical files, the import only adds one unless
  the user keeps them, as before
- Skipped files stay at the source, even if the import deletes the files that it copied
- Photos that are hidden by a filter are not imported, so they are neither compared nor kept
- Photos kept together are one decision about their contents. The import stores it when it ends, because all of them must
  be in the library first. A stored import contains the groups, so an import that continues later stores the whole group

# Tasks: Similar Photos

## 1. Algorithm and evaluation

- [x] Compare aHash, dHash, pHash, and variants of them with public photos
- [x] Look at the most similar pairs, and count different photos of the same scene separately
- [x] The hash type with its version, format, comparison, and orientations
- [x] Tests with generated pictures: metadata, compression, size, crop, orientation, RAW and JPEG,
      bursts, different scenes, and photos without content
- [ ] Check the limits with photos of other cameras and people

## 2. Catalog and services

- [x] Store hashes in the catalog, and delete them with the last photo that has the content
- [x] Calculate missing hashes with several threads, with progress and cancelling
- [x] Find groups of similar photos without long chains
- [x] Try it with real photos: smaller and turned copies, bursts, and RAW and JPEG files

## 3. User workflows

- [x] Similar photos in the import view, with the existing choices
- [x] "Find similar photos…" in the Library, with progress and stopping
- [x] Decide about each photo side by side, and apply the decisions after a confirmation
- [x] Undo for replaced and removed photos
- [ ] Check it by hand on Windows and macOS

## 4. Remember decisions

- [x] Remember which similar photos the user keeps, with undo, and show them again on request
- [x] Tell undecided photos from kept ones, and keep a whole group at once
- [x] Store what new photos look like with the import

## 5. Compare new photos with each other

- [x] Groups of similar and identical new photos in the scan, without another decoding
- [x] Decide about each one side by side before the import
- [x] Remember photos that are kept together, also if the import continues later

## Archived

The open checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).

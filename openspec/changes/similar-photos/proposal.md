# Proposal: Similar Photos

## Summary

Find photos that look the same although their files are different, and let the user decide what
happens to them.

## Why

- The library spec requires finding visually similar photos. So far, only identical files, and files
  with the same name and capture time are recognized
- Smaller versions from messengers, exports, and JPEG files of RAW photos have other names and often
  no capture time, so they fill libraries without being noticed

## Parts

1. The hash, and an evaluation with public photos that justifies the algorithm and its limits
2. Hashes in the catalog, calculated in the background, and groups of similar photos
3. Similar photos in the import view, and "Find similar photos" in the Library
4. Remembering which similar photos the user keeps, and what new photos look like from the import view
5. Comparing new photos with each other in the import view

## Out of scope

- Any action without the user. Similar photos are only suggestions
- Finding strong crops, or the same subject from another position. This needs another method, for
  example a neural network
- Telling copies from other shots of a burst by their looks. The hash cannot do this

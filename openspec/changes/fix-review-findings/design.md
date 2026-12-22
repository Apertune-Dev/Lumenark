# Design: Fix Review Findings

## Export safety

- `encode_image` writes to a temporary file next to the destination and renames
  it when it is complete. The destination is either the old or the new file,
  never a part of one. It also means that a hard link to an original is
  replaced, not written through.
- The check for originals compares file identity (`same-file`), not paths, with
  every cataloged file. This reads the metadata of each of them, but only when
  the destination already exists.

## Orientation

The image is turned when decoding, so everything after that (masks, preview,
export, stored size) only knows the upright image.

## Releases

`dist plan` lists the build jobs, and the workflow takes them from there. Targets
are therefore only defined in `Cargo.toml`. The plan also lists every file of the
release. The last job compares that with the files it got. CI runs `dist plan`
for every pull request.

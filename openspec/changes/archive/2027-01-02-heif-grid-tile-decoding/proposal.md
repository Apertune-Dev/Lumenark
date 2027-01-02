# CPU Exhaustion via Repeated HEIF/AVIF Grid Tile Decoding

## Why
A crafted HEIF/AVIF file can force up to 65,536 full AV1 decoder runs by referencing the same
tile repeatedly via undeduplicated `dimg` references (CWE-400, issue #399). `decode_av1` in
`photo.rs` decodes every tile of a grid before the visible-area check, and neither
`references_from` nor the tile loop deduplicates or caps the references. A grid with
columns=rows=256 whose 65,536 references (~128 KB of `iref` data) all name one valid AV1 tile
makes the app run 65,535 full decode cycles while the file is being opened.

Files reach this path automatically through import, watched folders, and the hub shared-files
feature, which decodes files from other members for previews and thumbnails.

## What Changes
- Decode each unique tile of an AVIF grid only once, however many cells refer to it
- Refuse grids with more than 4096 tiles as damaged, before any tile is decoded
- Tests prove that repeated references decode once, and that too many tiles are refused before
  any decode

## Impact
- Specs: `image-import`
- Code: `lumenark-heif` (`photo.rs`)
- Dependencies: none

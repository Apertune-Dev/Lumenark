# Half-Copied Photos in Watched Folders

## Why
A watched folder imports a file once it did not change for two seconds. If copying it pauses for longer, for example on a
slow network, a photo without its end is imported. If photos are copied to another folder, the finished photo is added
once more later, next to the broken one.

## What Changes
- A file is imported only if the content that it says it has is there, no matter how long it did not change
- Files that stay incomplete are listed with those that were not imported
- Files that do not tell whether they are complete must stay the same for 30 seconds instead of two

## Impact
- Specs: `image-import`
- Code: `lumenark-image` (`completeness.rs`), `lumenark-services` (`import/watched_folder.rs`)
- Dependencies: none

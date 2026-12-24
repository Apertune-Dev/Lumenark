# Proposal: Find Missing Files

## Summary

Show which photos have no file any more, and connect them with their files again after folders were
moved or renamed outside of Lumenark.

## Why

So far, a missing photo was only visible in the grid once its thumbnail was loaded, and the only
way to find its file again was to import the new folder. The library spec requires that users can
choose the new location of a file or folder.

## Out of scope

- Files whose content changed. They could be other photos with the same name
- Noticing by itself where a folder was moved to
- Files with a new name when searching a folder. Users can choose such a file, or import the folder

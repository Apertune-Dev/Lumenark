# Drops on Wayland and on Folders

## Why
Files that are dragged from the file browser into the Library do nothing on Wayland, which GNOME and KDE
use: the window library does not report them there. Where it does, the files always go to the selected
folder, and not to the one under the pointer.

## What Changes
- Files are received on Wayland (ADR-067)
- Files dropped on a virtual folder or project in the sidebar suggest this one for the import, and "All
  photos" and "In no folder" suggest none
- The place that receives the files is highlighted while they are above the window

## Impact
- Specs: `image-import`
- Code: `vendor/smithay-clipboard`, `lumenark-app` (`import/file_drop.rs`, `library/sidebar.rs`)
- Dependencies: `smithay-clipboard` becomes a changed copy with the same version. `wayland-server` is used
  by one more test

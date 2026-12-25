# Design: Import Videos

See ADR-041 for the reasons.

## Finding videos

- `find_at_source` adds the videos in `PRIVATE` if the folder is the `DCIM` of a memory card. USB cameras
  are searched the same way
- Previews (`THMBNL`) and small versions (`M4ROOT/SUB`) are left out, also for photos
- Searching for missing files includes videos. A watched folder leaves them out, because a recording
  is written for minutes, and nobody knows when it is complete

## Time

- iPhones store the local time. Other files have a time that should be UTC, but many cameras store
  their own time there. The file was last changed at the end of the recording, which shows which one it
  is. If the times do not fit together, the time counts as UTC

## Large files

- Looking at a folder does not read whole videos to compare them with the library
- Calculating the hash of a file can be canceled

## In the app

- `LibraryView::photos` is what the grid shows, without videos. The filmstrip, the loupe, and comparing go
  through this list, so that an arrow key never starts a player
- Starting a player waits for three seconds at most. An error within this time is shown

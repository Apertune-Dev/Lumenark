# Design: Stacks of Similar Photos in the Import View

- The groups are those of the scan (ADR-046). It also returns the capture time, which it reads already, and which files are identical.
- **Burst:** each photo was taken at most two seconds after the one before. All must have a capture time. Photos with the same second are not called a burst, because an exported copy has the time of its original.
- **One open stack:** its photos are below its row, so that no other photo changes its column. The first photo on the screen stays in its place when stacks appear or close.
- **Nothing is decided by a stack:** its photos are imported unless the user decides otherwise. A click opens it, and only its check mark selects or deselects all of its photos.
- Ranges with the Shift key include the photos of closed stacks between both ends.

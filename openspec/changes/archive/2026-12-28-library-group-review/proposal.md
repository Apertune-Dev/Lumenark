# Proposal: Faster Review of Similar Photos in the Library

## Why

The import view goes through a group of similar photos quickly: one key for each decision, and the next photo follows.
**Find similar photos** in the Library still needed two steps for each photo, had other keys, and could not take a
decision back. Whoever learned one of them had to learn the other one again.

## What changes

1. Each decision goes on to the next photo without one, and then to the next group
2. The keys of the import view: X, P, B, A, Enter, the arrow keys, and undo. R uses the file of the right photo. The numbers
   work as before
3. **Better** replaces **Swap**. It keeps the earlier decisions of the group
4. **Remove the rest** and **Undo** are new
5. The next photos are read while the user looks at the current ones, and the zoom stays within a group

Nothing changes in the library before the user applies the choices and confirms them, as before.

## Out of scope

- Marking sharper photos in the Library

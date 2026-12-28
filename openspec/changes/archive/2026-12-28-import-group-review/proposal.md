# Proposal: Compare Groups Faster Before an Import

## Why
Comparing a burst took a decision and a separate step to the next photo for each one. Users could not finish a group at once without keeping everything, and could not take back a decision.

## What Changes
- Each decision goes on to the next photo without one, and then to the next group
- The best photo so far is on the left. **Better** puts the current photo there
- **Skip the rest** and **Keep the rest** finish a group. They do not change earlier decisions
- **Undo** takes back decisions, one after the other
- The next photos are read in advance, and the zoom stays while the group is the same

Not included: a hint about the sharpest photo, and the same comparison for photos of the Library.

# Design: Compare Groups Faster Before an Import

- **Better:** the previous best photo has no decision then. The comparison comes back to it at the end of the group, so that no photo is skipped without the user saying so.
- **Undo:** each decision remembers what its group was like before. This is only kept while the comparison is open.
- **Repeating a decision** does not take it back any more, because the next photo is already shown then. Undo does that.
- **Keys:** X, P, B, A, and Enter, next to the numbers 1, 3, and 4 of before. Enter goes back to all photos when no group has undecided photos.
- **Reading in advance** uses the cache and the setting of Develop. The size of the shown photo stands for that of the next ones, because groups mostly come from one camera.

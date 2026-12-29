# Design: Faster Review of Similar Photos in the Library

- **Shared texts, not a shared view.** Both comparisons use the same buttons, texts, and photo views, but the import decides
  which files to copy, and the Library which entries to remove or replace. One view for both would mostly be exceptions
- **Better keeps earlier decisions,** because "remove" and "keep" are about the photo itself. Only a file that was meant
  for the previous photo is forgotten
- **The same choice again takes it back** and stays at the photo, as before
- **Undo has a copy of the group** before each decision. It ends when the choices are applied. After that, the undo of
  the Library is there
- **Enter never removes anything by itself.** It only chooses. When nothing is left to decide, it opens the question, which
  has no key to accept it
- **Reading ahead stops while the question is open,** because files that are read cannot be moved to the trash

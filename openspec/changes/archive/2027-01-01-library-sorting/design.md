# Design: Sort the Library

- **One order for the whole Library**, not one for each folder. Folders of other applications remember theirs, but then the
  same menu shows something else after each click in the sidebar. It can be added later without changing what is saved now
- **Both directions are in the same menu, with words.** An arrow does not say whether "up" means the best or the worst photo
  first. Choosing another property starts with its usual direction: the latest, A, the highest, and red
- **The menu has a fixed width and is in the first row of the filter bar.** Beside the number of photos, it pushed the buttons
  for the views into a row of their own, and the grid moved with each other order
- **Equal photos have the latest first**, in both directions. Most photos have no rating, and would be in a random order
  otherwise. Photos taken in the same second stay in the order of their files, so that bursts are not reversed
- **Photos without a color label are always last**, because who sorts by labels looks for those with one
- **Names are compared without upper and lower case, and numbers by their value**, as in file browsers. Letters like "ä" are
  after "z": the order of a language needs a large library, and names from cameras do not have them
- **A changed rating or label does not move the photo** until the photos are sorted again. At first it moved at once, but then
  the next photo in the loupe was one that the user had already rated, and a photo rated in the grid disappeared from the
  screen. Choosing the same order again sorts them, which the menu says when the pointer is on it
- **The order is saved in the settings and not in the catalog**, like the other choices of the interface, but it is not a part
  of settings profiles. An order from a newer version is ignored without losing the other settings
- **Sorting happens in `lumenark-services`**, so that other frontends can offer it. `Library::photos` stays as it is for
  everything that does not show photos to the user

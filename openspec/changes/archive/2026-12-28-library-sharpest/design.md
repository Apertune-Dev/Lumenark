# Design: Mark Sharper Photos in the Library

- **During the review, not during the search.** Each photo must be decoded again, because thumbnails do not show blur. The
  search would take much longer, mostly for groups that nobody looks at. Two threads compare the shown group and the next
  three, one after the other
- **The first group is an exception.** The search compares it, so that the review does not start with a blurred photo.
  Groups with more than 24 photos wait for the review
- **The photo that stays never changes while its group is shown.** Otherwise, the user could press a key for a photo that was
  just replaced by another one. The marks appear, and B chooses a sharper one
- **Decisions of the user win.** A group with any decision keeps its photo
- **Nothing is stored.** The regions of a photo need about 2 KB, which is much for a large library, and only photos in groups
  need them
- **It stops while the question is open,** because files that are read cannot be moved to the trash
- Smaller copies are not compared, as in the import view: the one with the most pixels still stays

# Design: Second Window

- The window shows the edits of the photo that is open, with its own zoom and position.
- While the Library shows the grid, the selected photo is opened for the window, and the grid stays. This
  happens once for each selected photo, so one that cannot be read is not tried again and again. If the user
  opens a photo, the main window shows it as before.
- All shortcuts work in both windows. The one of the focus mode fills the screen in the second window, and
  Escape leaves that. Escape does nothing else there, because the main window would react to it unseen.
- Dialogs of the main window block the shortcuts of the second one as well.
- Both windows are drawn together, as part of the same frame. This keeps them in step, but costs one more
  preview for each change.
- The window has a zoom control and a button for full screen while the pointer is in it.

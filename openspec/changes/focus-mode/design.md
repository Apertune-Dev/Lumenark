# Design: Focus Mode

- The panels keep their sizes, because they are only not drawn. They slide out of the window.
- The title bar is removed with the function of the window system. Some of them ignore this.
- From the grid of the Library, the selected photo opens. Leaving returns to the grid, with the last photo
  selected.
- The photo fills the window without a margin. Only here and in the second window can it be moved by
  dragging. In Develop, dragging belongs to the tools, so the photo stays centered there.
- Tools and handles of masks are not shown, and shortcuts for layers do nothing, because the user could not
  see what they change. Undo works.
- The status bar is hidden, so errors appear next to the file name.
- The previous zoom and comparison return, unless another photo was opened.
- The mode ends by itself if there is no photo to show, for example after removing it.

# Design: Logos and Better Watermarks

- **The app keeps a copy of each logo** in the folder `logos` next to the catalog, and watermarks contain only its name,
  which is made from the content. Otherwise, a file that the user moved would be missing months later. The picture is not
  stored in the watermark itself, because a gallery stores the watermark for each of its photos.
- **Logos are never deleted,** because old presets, projects, and waiting galleries can still use them. They can
  have up to 20 MB, because each backup contains them.
- **No file without the watermark.** If the logo or the font is missing, the export of the photo fails and says why.
  Another font or no logo would be noticed only after the photos were given away. The same happens if a logo is wanted
  but not chosen yet.
- **Fonts of the system instead of more bundled ones.** This needs no new licenses, and covers scripts such as Chinese.
  The regular style of a family is used. The font of the app stays the standard, because it is the same everywhere.
- **The preview is rendered with the code of the export** on the thumbnail of the first photo, in the background, one
  at a time. Blending a transparent picture on the screen would show another opacity, because the export blends light.
  The thumbnail is enlarged for it, because text has a smallest size that would be too large in a small picture.
- **The offset is relative to the position in the grid,** in parts of the image width and height. So it reaches every
  place in any proportions, and a place such as the middle stays the same in all photos. Another position resets it.
- **Sizes are relative to the width,** also the size of a logo, as it was for texts.
- **Logos are resized with premultiplied colors,** so that the invisible color of transparent pixels does not show at the
  edges.

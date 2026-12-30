# Design: Shot Details in the Library

- **The exposure is read from the file, not stored.** The catalog has only the camera and the lens. Storing the rest would need
  a new column, and a way to fill it for photos that are in the library already. Reading the file works for all of them at once.
  The cost is that photos whose file is missing, or only on another computer, show the camera and the lens, but no exposure
- **Another thread reads it, once a photo stays selected for 150 ms, and only one file at a time.** RAW files are read as a
  whole, so moving through many photos with the arrow keys must not read all of them. Until the values are there, their rows
  show "…", so that the controls below do not move
- **The place is that of the catalog.** Users can change or remove the location of a photo in the Library, and the name has to
  fit to it. It is found on this computer, as in the Info tab. The coordinates are in the field below already
- **What stays only in the Info tab:** the map, the focus area and distance, the size after cropping, and the HDR highlights.
  They belong to the open photo, and the map asks a server for its tiles
- **Only for one photo.** Several photos rarely have the same exposure
- The rows of the exposure are the same code as in the Info tab, with the same translations

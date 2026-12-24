# Design: Focus Points

## Reading

EXIF has only one field for this, the area of the main subject, which phones use. Cameras store their
points in the notes of the manufacturer. These are not documented by the manufacturers. Their structure
is known from the documentation of ExifTool, but no code of it is used.

| Manufacturer | What is read |
|---|---|
| Canon | All points that were sharp, and which of them were selected. Focus area and distance |
| Nikon | Position of cameras with autofocus on the sensor. Focus area |
| Sony | Position, its size if it is known, and focus area |
| Fujifilm, Panasonic, Leica (made by Panasonic) | Position |
| Olympus, OM System | Areas, or the position |
| Others | The main subject and its distance from EXIF |

Positions are stored as fractions of the upright photo, like masks. They therefore follow the crop,
rotation, and perspective.

Everything unknown or damaged is ignored. Areas are also ignored if the shape of the photo differs from
the one that the camera stored, because another application cropped it.

## Catalog

Version 13 adds a column with JSON. It is empty until the file was read for it, and has no areas if the
camera stored nothing. Photos that were imported before get it when they are opened. The app shows what
it read from the open file, so it works without a catalog as well.

## Display

A photo starts without points. Switching them on counts for this photo until the app closes. Main areas
have thick lines. A cross is used if only the position is known. The points are never exported.

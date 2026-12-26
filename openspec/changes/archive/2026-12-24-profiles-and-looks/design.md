# Design: Camera Profiles and Looks

- Profiles come before, and looks after all edits (ADR-032). Both are new fields of the saved edits, not
  adjustments, so changing adjustments never changes them.
- Built-in profiles only change the curve of a RAW photo: less contrast, little contrast, or none. They keep the
  brightness of middle tones. Other photos have no profile.
- Built-in looks are adjustments with an opacity, so they need no new code for rendering. Photos keep the values,
  so that they look the same if a later version of the app changes a look.
- Two new operations exist on the graphics card and the processor: tables of colors, with tetrahedral
  interpolation, and tables of hues from camera profiles. Tests compare both renderers.
- Imported files belong to the whole process, like the effects of plugins. They are read when they are needed for
  the first time.
- Removing a file only hides it, because photos in the library may use it.
- A profile belongs to a camera. Its name is compared without the case, spaces, and words like "Corporation",
  since cameras write it in different ways.
- Importing the first profile for a camera makes it the default for its new photos. Photos in the library never
  change by themselves.
- Previews are rendered in the background, small, and with all other edits of the photo.
- Copying adjustments and presets contain the look. They leave out the profile, because it fits to one camera only.
- The view before editing keeps the profile, since it is not an edit of the photo but the way to read it.

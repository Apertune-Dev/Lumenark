# Design: Reset the Interface

- `Settings::reset_interface` replaces only the settings of the interface. Everything that changes photos, files, or how tools
  work stays, also the settings for pens and for the colors of screens
- `egui` remembers the sizes of panels, open sections, and the places of windows until the app closes. This is cleared
- Shortcuts stay, because they have their own button for that and take long to set up
- A question comes first instead of an undo, because the state of `egui` cannot be put back in a safe way

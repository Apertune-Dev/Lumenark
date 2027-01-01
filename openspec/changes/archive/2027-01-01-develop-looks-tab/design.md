# Design: Looks Tab and Photo Info in History

- **One tab for looks and presets.** Both change the whole photo with one click, and users try them one after the other. They do
  not belong to a layer, so the layer stack is not shown there. Capture One has its styles and presets in a tab as well, and
  Lightroom keeps them away from the sliders
- **The camera profile and the color chart move along.** They are in the same section as before. The Color tab would be another
  place, but it belongs to the selected layer, and the profile to the whole photo
- **The tab is the first, but Light stays the one that opens at first.** Profile, look, and preset are where many start, and the
  other tabs refine them
- **The number of tabs stays eight,** so names and icons have as much room as before. Names
  that are too long together, as in Italian and Russian, get smaller instead of overlapping
- **The mark of the tab shows a chosen look.** A preset leaves its marks in the tabs of its adjustments, and the camera profile is
  how the photo is understood, not an edit (`EditGraph::at_start`)
- **The photo info is the last section, as asked.** After many steps it is far down, so each section of the tab can be closed
- **The map waits until most of it is in sight.** Before, users saw it only after they opened the Info tab. Now they also open the
  tab to go back a step, and its edge alone must not ask OpenStreetMap for the area. In a tall window with a short history, all of it
  is in sight at once, and it asks. The setting that turns it off works as before. The wheel scrolls the tab, not the map, and the
  credit is in a corner of the visible part
- **Locked photos of shared projects:** the history cannot be used, as before, but the photo info can be read and scrolled
- **Stored settings:** the tab Info is read as History. Versions before this change open Light if Looks was the last tab

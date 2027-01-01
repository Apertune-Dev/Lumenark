# Design: History Says What Changed on a Layer

- **The same names as for the whole photo.** The color of a layer is "Color", and a single light slider has its own name. Opacity,
  blend mode, and mask are called like their controls
- **The layer comes first, without the word "Layer".** The panel is narrow, and "Add “Sky”" does not have that word either. So
  the new text has no words, and languages without a translation of it do not show English there
- **Comparing with the right earlier state.** The history does not save which state was edited, so the one is used from which the
  fewest actions of a user lead to the new one. Each changed setting of a layer is one action, and so are deleting layers, adding
  them, and moving them. A new layer has an ID of its own, so a layer that was in an earlier state was not added, but came back with
  undo. Saving the edited state in the catalog would be exact, but needs a new column and does not help existing photos
- **Several changed layers stay "Layers".** A list of them would not fit
- **A group counts besides the layers in it.** If a layer and its group changed, the step is called "Layers", instead of hiding what
  happened to the group
- **A step back to an earlier state keeps its name of before.** If that state differs by one thing from the previous one, the step
  is named after that thing, as for the whole photo. Nothing in the history says whether the user clicked it or changed it back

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
- **A step back can be named after one change.** If an earlier state is just one change away from the one that a user went back to,
  the step is named after that change, as for the whole photo. Nothing in the history says whether the user clicked the step or
  changed it back
- **Another state can be as close, or closer.** A step that sets two settings back at once is named after one of them if an earlier
  state differs only by that one. After going back to an older step, undoing that, and deleting a layer, the step can
  name the layer that is missing in the other state. Only saving the edited state would solve that, so it is a known gap

# Design: History Says What Changed on a Layer

- **The same names as for the whole photo.** The color of a layer is "Color", and a single light slider has its own name. Opacity,
  blend mode, and mask are called like their controls
- **The layer comes first, without the word "Layer".** The panel is narrow, and "Add “Sky”" does not have that word either. So
  the new text has no words, and languages without a translation of it do not show English there
- **Comparing with the right earlier state.** The history does not save which state was edited, so the most similar one is used.
  Several changes of one layer count as several now. States with other layers are only used if there is none with the same ones.
  Otherwise, two changes of a new layer would be called "Add “Sky”", because that is only one difference
- **Several changed layers stay "Layers".** A list of them would not fit

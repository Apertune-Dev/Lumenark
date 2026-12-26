# Design: Plugins

- A plugin is one WebAssembly file that also contains its description (ADR-031). The interface is in
  `docs/plugins.md`.
- `lumenark-plugin` reads and runs plugins. `lumenark-services` keeps them in the folder `plugins` next to the
  catalog. `lumenark-image` only knows a trait for effects.
- The available effects belong to the whole process, because photos are rendered in many places. If one of
  them did not know an effect, it would silently show or save something else.
- An effect is a layer, so opacity, blend mode, mask, order, templates, and undo work without extra code.
- Colors are linear light with the primaries of sRGB, as everywhere in the pipeline.
- The photo is divided into strips for all processor cores. A plugin says how far away pixels can be that it
  needs, and gets that many rows more.
- Plans with effects are rendered on the CPU. Copying the photo from the graphics card and back for every
  effect would not be faster in most cases, and needs much more code.
- All values are saved with the photo, and also the name of the effect, to be able to say what is missing.
- An effect that cannot be used is left out on the screen, with a warning. Exports fail instead, because nobody
  would notice it in a large export. Hiding the layer is the way to export without it.
- An effect that fails is not used again until the user asks for it. Otherwise every frame could take 10
  seconds.
- The key of stored thumbnails contains a hash of the plugins.

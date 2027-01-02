# Writing Plugins

A plugin adds an effect to Lumenark, which users add as a layer with **+ Layer > Effect**. It is a single
WebAssembly file, so it runs on every system that Lumenark supports. Users install it with
**☰ > Plugins… > Install…**.

A plugin only gets pixels and settings. It cannot use files, the network, or the clock (ADR-031).

## In Rust

[`plugins/`](../plugins/) contains a small kit (`sdk`) and two examples:

- `duotone` changes each pixel on its own, and has a list and a switch
- `glow` also needs the pixels around each one

To build them:

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cd plugins && cargo build --release --target wasm32-unknown-unknown
```

The files are then in `plugins/target/wasm32-unknown-unknown/release/`. For your own plugin, copy one of the
examples and change the manifest first, above all the `id`.

```rust
use lumenark_plugin_sdk::{Image, plugin};

plugin!("manifest.json", darken);

fn darken(image: &mut Image, values: &[f32]) {
    for pixel in image.pixels.iter_mut() {
        for light in &mut pixel[..3] {
            *light *= 1.0 - values[0] / 100.0;
        }
    }
}
```

## Rules for effects

- **Colors** are linear light with the primaries of sRGB, not the numbers of a JPEG file. White is 1. Values
  can be larger, and negative for colors outside of sRGB. Use `encode` and `decode` of the kit where equal
  steps must look equal.
- **Only a part** of the photo may be there. Lumenark divides photos to use all processor cores, and shows
  parts when zoomed in. `origin` and `photo` say where the part is.
- **Previews are smaller** than the photo. Multiply all distances and sizes by `scale`.
- **Pixels around** a pixel are only there up to the `reach` in the manifest. Results must not depend on
  others, or there will be visible lines.
- **The same input must give the same result.** Nothing is remembered between calls. Random patterns must
  depend on the position.
- **Limits:** 1 GB of memory and 10 seconds for each part. Lumenark waits at most 10 seconds for
  compiling the whole plugin, and its file may be at most 8 MiB. Previews are rendered while the
  user moves a slider, so an effect should need much less.

## Manifest

```json
{
  "api": 1,
  "id": "org.example.darken",
  "name": "Darken",
  "version": "1.0.0",
  "author": "Example",
  "description": "Makes the photo darker.",
  "license": "MIT",
  "kind": "effect",
  "reach": { "pixels": 0, "per_parameter": {} },
  "parameters": [
    { "id": "amount", "name": "Amount", "type": "number", "min": 0, "max": 100, "default": 50 }
  ]
}
```

| Field | Meaning |
|---|---|
| `api` | Version of this interface. Always 1 |
| `id` | Lowercase letters, digits, `-`, and at least one dot. Start with a domain or name that belongs to you. Saved in photos, so never change it |
| `name` | Shown in the menu and as the name of the layer |
| `version`, `author`, `description`, `license` | Optional texts for the user |
| `kind` | Always `effect` |
| `reach` | Optional. How far away pixels can be that change a result, in pixels of the photo: `pixels`, plus the value of each parameter in `per_parameter` multiplied by its number. At most 500 |
| `parameters` | Optional, up to 64 settings |

Each parameter has an `id`, which is saved in photos, a `name`, and optionally a `description`. The `type`
decides the control and the value that the effect gets:

| `type` | Other fields | Value |
|---|---|---|
| `number` | `min`, `max`, `default` | The number |
| `switch` | `default`: `true` or `false` | 1 or 0 |
| `choice` | `options`: a list of texts. `default`: the index of one | The index, starting at 0 |

In a new version, only add options at the end, and keep the meaning of parameters. A new default does not
change photos that already use the effect.

## In other languages

Any language works that can compile to WebAssembly without imports. The module needs:

- A custom section `lumenark-plugin` with the manifest as JSON
- The exported memory `memory`
- `lumenark_allocate(size: i32) -> i32`: returns the address of that many free bytes. Must be a multiple of
  16 if the language needs aligned memory. Lumenark never frees it, and starts the module again for each call
- `lumenark_run(pixels, width, height, place, values, count: i32) -> i32`: changes the pixels in place, and
  returns 0 if everything went well

All numbers in memory are 32-bit floats:

- `pixels`: red, green, blue, and opacity for each pixel, row by row. Changes of the opacity are ignored
- `place`: `scale`, left and top of `origin`, width and height of `photo`
- `values`: one for each of the `count` parameters, in the order of the manifest, always within its limits

Lumenark calls `lumenark_run` without pixels to check a plugin before installing it.

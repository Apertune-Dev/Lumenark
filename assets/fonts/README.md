# Fonts

Bundled fonts, embedded into the binary with `include_bytes!` so rendering is
identical on every platform and in CI.

| File | License | Used for |
|---|---|---|
| `Roboto-Regular.ttf` | Apache-2.0 (see `LICENSE-Roboto.txt`) | Text watermarks on export (`lumenark-image/src/watermark.rs`) |

Roboto is (c) Google Inc. Licensed under the Apache License, Version 2.0,
which matches the project license. Source: <https://github.com/googlefonts/roboto>

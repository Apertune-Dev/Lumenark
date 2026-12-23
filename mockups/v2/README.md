# UI designs, version 2

More detailed designs based on the original mock-ups in the parent folder.
Open `../index.html` in a browser, or any page here directly. No build step.

| Page | Shows |
|---|---|
| `develop.html` | Layer stack, base adjustments, histogram, before/after |
| `library.html` | Grid, filters, `rating:5` search, keywords, metadata |
| `layers.html` | Develop with a layer selected: combined masks, mask overlay, node graph |
| `export.html` | Formats, size estimate, watermark, queue |
| `focus.html` | Focus mode |
| `settings.html` | Theme customization with a live preview |

Add `?theme=` to any page: `dark` (default), `clean`, `nordic` or `studio`.
`develop.html` also takes `density=comfortable`.

These are visual references, not specifications. Edits are approximated with
CSS filters, keyboard shortcuts are only shown as hints, and some buttons do
nothing. Requirements live in `openspec/specs/`.

Each screen is a template and a small class in `screens/`; `runtime.js` renders
them. The pictures in `images/` are computer-generated landscapes made for this
project, not photographs. File names, places, camera data and ratings shown in
the screens are sample data.

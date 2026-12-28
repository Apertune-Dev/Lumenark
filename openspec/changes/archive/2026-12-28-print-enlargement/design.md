# Design

- **Size:** The layout gives the size on paper, and the resolution of the settings gives the pixels. A photo with one pixel less is not
  enlarged, because that is only rounding. Above four times the size, the usual interpolation does the rest
- **Repeated photos:** Each photo is finished once, for its largest place, and made smaller for the others. Only the photo that
  was placed last is kept, because no layout has others in between
- **Progress:** Counts photos, with the part that the networks did for the current one. A print that is stopped writes and sends nothing
- **Preview:** Uses its own function, which never runs a network
- **PDF:** The library `printpdf` makes pictures smaller than 2 MB if nothing else is chosen. Files and the jobs for CUPS now
  use the same code, which keeps all pixels and compresses once

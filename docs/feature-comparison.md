# Feature Comparison — Capture One, Lightroom Classic, darktable, RawTherapee

This document catalogs the features found in competing applications. It serves as
the input for Lumenark's specification. Features marked **[C1]** come from
Capture One, **[Lr]** from Lightroom Classic, **[dt]** from darktable, **[RT]**
from RawTherapee, and **[AP]** are proposed as Lumenark differentiators.

## 1. Import & Ingest

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| Import from disk (file/folder) | ✅ | ✅ | ✅ | ✅ | Table stakes |
| Import from camera (USB/PTP) | ✅ | ✅ | ✅ | ❌ | Via `mtp-rs` |
| Import from card reader | ✅ | ✅ | ✅ | ✅ | Appears as USB mass storage |
| Tethered capture (wired) | ✅ | ✅ | ❌ | ❌ | C1 is best-in-class |
| Tethered capture (wireless) | ✅ | ❌ | ❌ | ❌ | C1 2nd-gen wireless |
| Live View during tether | ✅ | ✅ | ❌ | ❌ | |
| Auto-import watch folder | ✅ | ✅ | ❌ | ❌ | |
| Import presets (metadata/templates) | ✅ | ✅ | ❌ | ❌ | Apply metadata on import |
| Duplicate detection on import | ❌ | ✅ | ✅ | ❌ | Hash-based |
| **Background import queue [AP]** | ❌ | ❌ | ❌ | ❌ | Non-blocking import with progress |

## 2. Library / Digital Asset Management

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| Catalog database | ✅ | ✅ | ✅ | ❌ | RT uses file browser only |
| Sessions (project-based) | ✅ | ❌ | ❌ | ❌ | C1-specific paradigm |
| Star ratings (1–5) | ✅ | ✅ | ✅ | ✅ | |
| Color labels | ✅ | ✅ | ✅ | ✅ | |
| Keywords / hierarchical tags | ✅ | ✅ | ✅ | ❌ | |
| Collections / smart collections | ✅ | ✅ | ✅ | ❌ | Saved searches |
| Flagging (pick/reject) | ✅ | ✅ | ❌ | ❌ | Culling workflow |
| Full-text search | ✅ | ✅ | ✅ | ❌ | |
| EXIF/IPTC/XMP metadata editing | ✅ | ✅ | ✅ | ✅ | |
| Metadata templates & presets | ✅ | ✅ | ❌ | ❌ | |
| Face detection & naming | ❌ | ✅ | ❌ | ❌ | Lr-specific |
| GPS/map module | ❌ | ✅ | ✅ | ❌ | |
| Duplicate photo detection | ❌ | ✅ | ✅ | ❌ | |
| Catalog backup/restore | ✅ | ✅ | ✅ | N/A | |
| XMP sidecar read/write | ✅ | ✅ | ✅ | ✅ (PP3) | Portability |
| Virtual copies / variants | ✅ | ✅ | ✅ (duplicate) | ❌ | Multiple edits of one image |
| **Version control for edits [AP]** | ❌ | ❌ | ❌ | ❌ | Git-like history branching |

**Sessions of Capture One and projects of Lumenark:** both can keep the photos and exports of a job in one folder on disk. A
session has a library file of its own in that folder, and sorts files into folders for selects and trash. A project
is a part of the one library, so search, keywords, and backups include all jobs. Its folder only decides where new files
go, picks and rejects are flags, and a copy of the folder does not contain the edits.

## 3. Develop / Editing (Global Adjustments)

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| Non-destructive editing | ✅ | ✅ | ✅ | ✅ | Table stakes |
| Exposure / contrast / highlights / shadows | ✅ | ✅ | ✅ | ✅ | |
| White balance (incl. custom Kelvin) | ✅ | ✅ | ✅ | ✅ | |
| Tone curve | ✅ | ✅ | ✅ | ✅ | |
| HSL / Color mixer | ✅ | ✅ | ✅ | ✅ | |
| Color grading (shadows/midtones/highlights) | ✅ | ✅ | ✅ | ✅ | |
| Detail: sharpening / noise reduction | ✅ | ✅ | ✅ | ✅ | |
| Lens corrections (distortion/CA/vignetting) | ✅ | ✅ | ✅ | ✅ | Lensfun database, and data stored in RAW photos |
| Perspective / upright / geometry | ✅ | ✅ | ✅ | ✅ | |
| Crop & straighten | ✅ | ✅ | ✅ | ✅ | |
| Vignetting | ✅ | ✅ | ✅ | ✅ | |
| Grain | ✅ | ✅ | ✅ | ✅ | |
| Film simulation / profiles | ✅ | ✅ | ✅ | ✅ | |
| Black & white conversion | ✅ | ✅ | ✅ | ✅ | |
| Split toning | ✅ | ✅ | ✅ | ✅ | |
| Soft proofing (ICC) | ✅ | ✅ | ✅ | ✅ | |
| Histogram (RGB + luminosity) | ✅ | ✅ | ✅ | ✅ | |
| Before/after comparison views | ✅ | ✅ | ✅ | ✅ | |
| History stack / snapshots | ✅ | ✅ | ✅ | ✅ | |
| HDR merge | ❌ | ✅ | ❌ | ✅ | |
| Panorama merge | ❌ | ✅ | ❌ | ❌ | |
| Focus stacking | ❌ | ❌ | ❌ | ✅ | RT-specific |
| **Node-based editing graph [AP]** | ❌ | ❌ | ❌ | ❌ | Visual node editor as alternative to layers |

## 4. Layers & Local Adjustments (Capture One paradigm)

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| Adjustment layers (stackable) | ✅ | ❌ | ❌ | ❌ | **C1 differentiator** |
| Layer masks (paint on/off) | ✅ | ✅ (as masks) | ✅ | ✅ | |
| Layer opacity / blend modes | ✅ | ❌ | ✅ | ✅ | |
| Layer groups / folders | ✅ | ❌ | ❌ | ❌ | |
| Fill layer (adjust entire image) | ✅ | ❌ | ❌ | ❌ | |
| Adjustment layer (specific tool) | ✅ | ❌ | ❌ | ❌ | |
| Clone/heal layer | ✅ | ❌ | ❌ | ❌ | |
| AI-assisted layer masking | ✅ | ✅ | ❌ | ❌ | Subject/sky detection |
| Brush mask | ✅ | ✅ | ✅ | ✅ | |
| Linear gradient mask | ✅ | ✅ | ✅ | ✅ | |
| Radial gradient mask | ✅ | ✅ | ✅ | ✅ | |
| Range mask (luminance/color) | ✅ | ✅ | ✅ | ✅ | |
| Mask feather / edge refinement | ✅ | ✅ | ✅ | ✅ | |
| Invert mask | ✅ | ✅ | ✅ | ✅ | |
| Mask overlay visualization | ✅ | ✅ | ✅ | ✅ | Red overlay |
| **Layer presets / reusable layer stacks [AP]** | ❌ | ❌ | ❌ | ❌ | Save & share layer combos |

## 5. Masking (Lightroom paradigm)

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| AI subject detection | ✅ | ✅ | ❌ | ❌ | People, objects |
| AI sky detection | ✅ | ✅ | ❌ | ❌ | |
| AI background detection | ❌ | ✅ | ❌ | ❌ | |
| AI landscape element detection | ❌ | ✅ | ❌ | ❌ | Mountains, water, architecture |
| Manual brush | ✅ | ✅ | ✅ | ✅ | |
| Linear / radial gradient | ✅ | ✅ | ✅ | ✅ | |
| Color range mask | ✅ | ✅ | ✅ | ✅ | |
| Luminance range mask | ✅ | ✅ | ✅ | ✅ | |
| Depth range mask | ❌ | ✅ | ❌ | ❌ | Requires depth map |
| Mask intersect / subtract / add | ✅ | ✅ | ✅ | ✅ | Boolean ops |
| Content-aware remove/heal | ✅ | ✅ | ❌ | ❌ | AI-powered |

## 6. AI-Powered Features

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| AI denoise | ✅ | ✅ | ❌ | ❌ | Usually cloud-based |
| AI super resolution / upscale | ❌ | ✅ | ❌ | ❌ | |
| AI sharpening | ❌ | ✅ | ❌ | ❌ | In Lumenark for the whole photo or a layer, on the own computer |
| AI auto-masking | ✅ | ✅ | ❌ | ❌ | |
| AI culling / assisted review | ✅ | ❌ | ❌ | ❌ | Closed eyes, blur detection |
| AI auto-tagging / keywording | ❌ | ✅ | ❌ | ❌ | |
| Generative remove (content-aware fill) | ❌ | ✅ | ❌ | ❌ | |
| **Local AI model support [AP]** | ❌ | ❌ | ❌ | ❌ | Run models on user hardware |
| **Hosted AI provider choice [AP]** | ❌ | ❌ | ❌ | ❌ | Mistral, Claude, OpenAI, etc. |
| **Per-feature AI provider routing [AP]** | ❌ | ❌ | ❌ | ❌ | Denoise→local, tagging→hosted |

## 7. Export & Output

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| Export JPEG / TIFF / PSD | ✅ | ✅ | ✅ | ✅ | |
| Export PNG / WebP / AVIF / DNG | Partial | Partial | ✅ | ✅ | |
| Export presets | ✅ | ✅ | ✅ | ✅ | |
| Resize / resample on export | ✅ | ✅ | ✅ | ✅ | |
| Output sharpening | ✅ | ✅ | ✅ | ✅ | |
| Watermarking (text/image) | ✅ | ✅ | ✅ | ✅ | |
| Metadata inclusion control | ✅ | ✅ | ✅ | ✅ | |
| Color space conversion (sRGB/AdobeRGB/ProPhoto) | ✅ | ✅ | ✅ | ✅ | |
| Batch export queue | ✅ | ✅ | ✅ | ✅ | |
| Export to folder / hard drive | ✅ | ✅ | ✅ | ✅ | |
| Direct publish (social/media) | ❌ | ✅ | ❌ | ❌ | |
| Print module | ❌ | ✅ | ❌ | ❌ | Lumenark: implemented (layout, captions, printer profiles, presets, PDF, IPP/GDI) |
| Slideshow module | ❌ | ✅ | ❌ | ❌ | |
| **Export via MCP tool call [AP]** | ❌ | ❌ | ❌ | ❌ | Trigger exports from AI agent |

## 8. Extensibility & Automation

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| Plugin SDK | ❌ | ✅ (SDK) | ❌ | ❌ | Effects only, see [`plugins.md`](plugins.md) |
| Scripting (Lua) | ❌ | ✅ | ✅ | ❌ | |
| CLI / headless mode | ❌ | ❌ | ✅ (`darktable-cli`) | ✅ | |
| **MCP server [AP]** | ❌ | ❌ | ❌ | ❌ | **Core differentiator** |
| **REST/WebSocket API [AP]** | ❌ | ❌ | ❌ | ❌ | Optional remote control |
| Hot folder / watch folder automation | ✅ | ✅ | ❌ | ❌ | |

## 9. Platform & Performance

| Feature | C1 | Lr | dt | RT | Notes |
|---|---|---|---|---|---|
| Windows | ✅ | ✅ | ✅ | ✅ | |
| macOS | ✅ | ✅ | ✅ | ✅ | |
| Linux | ❌ | ❌ | ✅ | ✅ | **Lumenark target** |
| GPU acceleration | ✅ | ✅ | ✅ | ❌ | |
| Apple Silicon native | ✅ | ✅ | ✅ | ✅ | |
| HiDPI / Retina support | ✅ | ✅ | ✅ | ✅ | |
| Customizable UI layout | ✅ | ✅ | ✅ | ✅ | Panel detatch, reorder |
| Dark / light theme | ✅ | ✅ | ✅ | ✅ | |
| Multi-monitor (second window) | ✅ | ✅ | ✅ | ❌ | Loupe on second display |

## Summary: Lumenark Differentiators [AP]

1. **Layer-based editing as the core paradigm** (not an afterthought) — Capture One style
2. **Local-first AI with per-feature provider routing** — user's hardware, user's choice
3. **MCP server** — expose the entire library and editing engine to AI agents
4. **Linux support at parity** with Windows and macOS
5. **Free and open source** — no subscription, no lock-in, community-driven
6. **Node-based editing graph** as an alternative to the layer stack (power user feature)
7. **Version-controlled edit history** — branch and merge edit states like Git

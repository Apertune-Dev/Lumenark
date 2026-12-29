# Status and Roadmap

**This is the only file that records project status.** Other documents link here
instead of repeating it. Update it when a milestone starts or finishes.

## Current status

Milestones 1 to 3 are done. Milestones 4 to 8 and the first known gaps after them are
implemented, but nobody has
checked them by hand with a graphics card, on Windows, or on macOS. A review found
that parts of milestones 4 to 6 did not work. Those are fixed in
[fix-review-findings](../openspec/changes/archive/2026-12-22-fix-review-findings/).

The desktop app can organize RAW, JPEG, and PNG photos, edit them, and export them as
JPEG, PNG, TIFF, WebP, or AVIF (8-bit, or 10-bit with HDR) with their metadata, with 16 bits per channel from start to end.
DNG export copies the original RAW file. Mass export from the Library supports presets
(Instagram, Web, Print, Email, DNG Archive) with resize and overwrite policies:

- **Import:** see the photos of a folder, memory card, or USB camera before importing them, select
  some, hide those that are in the library, and put them into a new folder. Or watch a folder,
  and see each new photo large as soon as it appears there
- **Library:** thumbnails, virtual
  folders, smart folders, keywords, ratings, color labels, flags, a filter, a loupe
  view (L key) for culling, and a compare view (C key) with synchronized zoom.
  Catalog-only removal stays undoable; a separate warning-confirmed action moves
  originals, XMP sidecars, and RAW+JPEG companions to the OS trash, protects shared
  files, and reports partial failures
- **Adjustments:** white balance, light, curves, color, color mixer, and color grading with
  wheels, for the whole photo or separately in every layer
- **Black and white:** brightness of each color, with presets like colored filters
- **Looks:** 29 styles like film, cinema, and black and white, with previews of the own photo and an amount.
  Color tables (`.cube`) can be imported
- **Camera profiles:** more or less contrast for RAW photos, and imported profiles (`.dcp`), also for all new
  photos of a camera. Makes profiles from a photo of a color chart, such as the Calibrite ColorChecker Passport Photo 2
- **Effects:** vignette that follows the crop, and film grain, for the whole photo or in layers
- **Crop:** aspect ratios, straighten, turn, and flip. Correct perspective by hand, by lines that
  are found, or by lines drawn on the photo
- **Detail:** sharpening and noise reduction, for the whole photo or in layers. New RAW photos start with
  values for their ISO value, and hot pixels are removed automatically
- **Portraits:** smooth skin that keeps its pores, brighten eyes, and whiten teeth with one click each, as layers
- **Repair:** remove dust, blemishes, and thin lines by healing or cloning. Find dust, blemishes of skin, and
  red eyes automatically, and copy repairs to other photos
- **Lens:** correct distortion, color fringes, and dark corners with a profile or by hand, and remove purple
  and green fringes at bright edges
- **Layers:** groups, opacity, blend modes, undo and redo, thumbnails. Layer templates can be imported and exported as versioned `.lumtemplate` files, with validation and automatic conflict renaming
- **Masks:** gradients, brush, brightness range, color range, color wheel, subject by color, people, and the sky, edited on the photo
- **Filmstrip:** go through the photos of the library while editing
- **Catalog:** edits are saved automatically, with virtual copies. Backups when closing, by hand, and before an update changes the catalog, with settings, presets, looks, camera and lens profiles, ICC files, and plugins, and restoring them
- **Metadata editing:** title, caption, creator, copyright, location, and capture time of one or many photos.
  Creator and copyright can be filled in when importing, and new photos can get a preset and keywords
- **Photo comments:** authored discussion threads of one variant in the Library, with add, edit, and
  confirmed delete, a local Collaboration name, catalog and versioned-XMP merging, fail-closed sidecar
  writes, and active-comment export choices. See the [comment guide](photo-comments.md)
- **XMP metadata:** read ratings, labels, keywords, titles, captions, creators, copyright, and
  locations of other applications from sidecars and photos, include them in exports by choice, and
  write them back for selected photos, or after every change if turned on in the settings
- **Export:** one export module for single photos and batches, with built-in and own presets, WebP, AVIF, and DNG formats, resize on export, output sharpening for screen and print, and project watermarks. Files go to one folder, to folders like in the Library, or next to the originals. Shows the progress of every photo, with cancel and retry
- **Presets:** save develop adjustments as named presets, apply with one click
- **Copy/paste:** Ctrl+C / Ctrl+V copies adjustments, the look, and the camera profile between photos
- **Compare:** before/after slider (Y key) with draggable divider on the canvas

Previews, exports, and a live histogram are rendered on the GPU, with the CPU as
fallback. The first version for testing is 1.0.0-alpha2.

## Milestones

| Milestone | Scope | Status |
|---|---|---|
| M1: Minimal Viable Pipeline | Open → edit → export, end to end | ✅ Done ([change](../openspec/changes/archive/2026-12-22-milestone-1-minimal-pipeline/)) |
| Foundation cleanup | Bug fixes, `lumenark-services`, enforced lints | ✅ Done ([change](../openspec/changes/archive/2026-12-22-stabilize-foundation/)) |
| Alignment with v2 designs | `wgpu` display, linear exposure, layer format, virtual copies in the catalog | ✅ Done ([change](../openspec/changes/archive/2026-12-22-align-with-v2-designs/)) |
| M2: GPU Compute Pipeline | Render layer by layer on the GPU, with masks, blend modes and a histogram | ✅ Done ([change](../openspec/changes/archive/2026-12-22-milestone-2-gpu-pipeline/)) |
| M3: Address Known Gaps | BLAKE3 hashing, export policies, hard link detection, GPU optimization, dockable panels, themes, TaskManager | ✅ Done ([change](../openspec/changes/archive/2026-12-23-milestone-3-address-gaps/)) |
| M4: Layer Stack UI | Layer list, groups, blend modes, opacity, masks, reordering | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-milestone-4-layer-stack-ui/)) |
| M5: Canvas Mask Editing | Gradient handles and brush on the photo, keyboard shortcuts | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-milestone-5-canvas-mask-editing/)) |
| M6: Polish & Mask Overlay | Mask overlay, drag and drop, selecting several layers, brightness picker | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-milestone-6-polish/)) |
| Fix review findings | Data safety, broken layer functions, reliability, releases | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-22-fix-review-findings/)) |
| Visible controls | Buttons for functions that needed a key or gesture | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-visible-controls/)) |
| M7: Adjustments | White balance, light, curves, color, several adjustments per layer | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-milestone-7-adjustments/)) |
| M8: Library | Import, photo grid, virtual folders, ratings, labels, flags, filter | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-milestone-8-library/)) |
| Known gaps | RAW files, USB cameras, keywords, smart folders, moving folders, removing photos | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-known-gaps/)) |
| OS trash deletion | Warning-confirmed filesystem deletion through the OS trash, with sidecars, pairs, shared-file protection, and partial-failure reports | 🔍 Implemented, needs hand testing on Linux, Windows, and macOS and backend review ([change](../openspec/changes/archive/2026-12-25-delete-photos-to-trash/)) |
| High bit depth | 16-bit floating point editing, highlight recovery for RAW files, 16-bit PNG | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-high-bit-depth/)) |
| Color management | Profiles for photos, exports, and screens, TIFF export, light above white in curves and blend modes | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-color-management/)) |
| Develop workspace | Layers in Develop, tool bar, crop and straighten, filmstrip, subject selection, all adjustments per layer | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-develop-workspace/)) |
| Develop tabs and lens correction | Tabs for Light, Color, Mask, Lens, Crop, and Info. Lens profiles from Lensfun | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-develop-tabs-lens/)) |
| Custom lens profiles | Validated Lensfun XML and XML.GZ imports, persistent selection and metadata matching, stable conflict names, and backup/restore | 🔍 Implemented, needs checking by hand with a lens absent from the bundled database ([change](../openspec/changes/archive/2026-12-25-custom-lens-profiles/)) |
| Sharpening and noise reduction | Detail tab with a 100% view. Both for the whole photo or in layers | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-detail-sharpening-noise/)) |
| Color mixer and color grading | 8 colors with hue, saturation, and luminance. Color wheels for shadows, midtones, and highlights | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-color-mixer-grading/)) |
| Spot removal | Heal and clone spots and painted lines, below all layers | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-spot-removal/)) |
| Perspective correction | Vertical and horizontal, automatic or by drawn lines, in the Crop tab | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-perspective/)) |
| Black and white, vignette, and grain | In the Color and Detail tabs, for the whole photo or in layers | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-black-white-effects/)) |
| Color range masks | Select colors with an eyedropper, and ignore noise in brightness and color ranges | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-color-range-mask/)) |
| Catalog backups | Backups when closing, by hand, and before a new version changes the format, restoring, and help if the catalog is damaged | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-23-catalog-backup/)) |
| XMP metadata | Sidecars and XMP inside of photos are read when importing. Sidecars are written after changes if turned on, and saved or re-imported for selected photos on request. Exports contain all, none, or chosen metadata | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-xmp-sidecars/)) |
| Photo comments and Collaboration | Variant-scoped discussion threads with stable IDs, revisions, tombstones, deterministic catalog/XMP merges, fail-closed sidecar writes, active-comment exports, and a local OS-default identity excluded from profiles | 🔍 Implemented and covered by automated tests on Linux. Needs interactive hand testing on Linux, Windows, and macOS ([change](../openspec/changes/archive/2026-12-28-photo-comments-collaboration/)) |
| Third-party develop import | Versioned Process-2012 global Lightroom/Camera Raw mappings with per-field reports, catalog-wins, confirmed re-import previews, and foreign-XMP preservation | 🔍 Implemented with synthetic fixtures; needs real-application and cross-platform hand testing ([change](../openspec/changes/archive/2026-12-28-third-party-develop-import/)) |
| Metadata editing | Titles, captions, creators, copyright, and locations of one or many photos, filled in when importing, and found by the search | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-metadata-editing/)) |
| Custom metadata | Pages for own fields and for templates that fill them in. Fields are edited next to the photos and found by the search, and templates also work at import. Catalog-scoped text definitions, variant-scoped values, stable-ID templates, validation, service APIs, cross-connection/undo delete protection, versioned XMP sidecars/exports, and MCP values | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-27-custom-metadata-fields/)) |
| Import view | Choose photos by thumbnail before importing them, with filters, copy or move, and a new virtual folder | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-import-view/)) |
| Resumable imports | Imports continue after the app was closed or crashed, or a drive or camera was gone, without adding photos twice. A history lists the last imports and tries failed files again. The MCP server shows their status | 🔍 Implemented and tried on Linux. Needs checking by hand on Windows and macOS, and with a real camera ([change](../openspec/changes/archive/2026-12-26-resumable-imports/)) |
| RAW and JPEG pairs | Both files of a shot are one photo, combined when importing or later in the library, and separated on request | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-raw-jpeg-pairs/)) |
| Finding missing files | Shows photos without a file, and connects them with moved files by choosing one of them or searching a folder | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-find-missing-files/)) |
| Undo in the Library | Takes back changes of ratings, labels, flags, texts, locations, keywords, and folder contents, and restores removed photos with their edits. Takes back imports after a question | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-library-undo/), [imports](../openspec/changes/archive/2026-12-29-undo-imports/)) |
| Undo for folders and keywords | Takes back creating, renaming, moving, merging, and deleting them, and changes of smart folders and project settings | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-undo-folders-keywords/)) |
| Keep the export queue | Photos that are not exported yet stay queued after closing the app, which asks whether to stop or finish a running export | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-keep-export-queue/)) |
| Edit capture times | Corrects a wrong clock or time zone by moving times, or by the exact time of one photo | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-edit-capture-times/)) |
| Capture-time and time-zone preservation | Preserves EXIF/XMP offsets, named zones, provenance, and original values. Edits numeric offsets and resets after restart, with virtual copies and undo/redo | 🔍 Implemented, needs checking by hand with real cameras and on Windows and macOS ([change](../openspec/changes/archive/2026-12-26-capture-time-timezone-preservation/)) |
| Watched folder | Imports photos as soon as they appear in a folder, for example from the software of a camera, and shows each one large | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-watched-folder/)) |
| Presets and keywords on import | New photos get a develop preset and keywords, also from a watched folder, where they can start with the edits of the previous photo. Choices can be saved as import presets | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-import-presets/)) |
| AI settings | Show only AI features that work. Address, model, and a connection check for Ollama, which suggests keywords. Photos are sent to other computers only if the user allows it | 🔍 Implemented, needs checking with a real model ([change](../openspec/changes/archive/2026-12-24-ai-settings/)) |
| Tethering | Controls USB cameras on Linux and macOS: taking photos, settings, live view, and sessions with a folder | 🔍 Implemented, needs checking with a real camera ([change](../openspec/changes/archive/2026-12-24-tethering/)) |
| Layer templates | Saves layers with their masks, and adds them to the open photo or to selected ones in the Library. Subjects are searched for again | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-layer-templates/)) |
| Layer template sharing | Imports and exports one or all templates as versioned `.lumtemplate` files, with eager validation, atomic exports, and automatic conflict renaming | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-layer-template-sharing/)) |
| Focus points | Shows where the camera focused, with a button or Ctrl+Alt+F, and its focus area and distance in the Info tab | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-focus-points/)) |
| Print module (Phases 1–4) | Composes photos from the Library selection or the open photo on a page (Single Image, Contact Sheet, Picture Package layouts), with page setup, print sharpening, print presets, preview guides, a filmstrip of photos to print, PDF output, and direct printer submission via IPP (Linux/macOS) and GDI (Windows). Captions are still missing | 🔍 Implemented, needs checking by hand on all platforms ([change](../openspec/changes/print-module/)) |
| Info panel location | Shows where a photo was taken: coordinates, offline place name, and a map with OpenStreetMap tiles cached on disk, which can be turned off | 🔍 Implemented, needs checking by hand with a real GPS photo ([change](../openspec/changes/info-panel-location/)) |
| Focus mode | Shows only the photo in the whole window, with F or a button, and the most important tools at the bottom | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-focus-mode/)) |
| Second window | Shows the open photo, or the selected one of the Library, in a window for another screen, with its own zoom | 🔍 Implemented, needs checking with a second screen ([change](../openspec/changes/archive/2026-12-24-second-window/)) |
| Tablet window | The second window has brush, eraser, and repair for a pen. The main window shows the strokes and where the pen is. Fingers move and zoom the photo. The window opens on a chosen screen | 🔍 Implemented, needs checking with a real tablet and touch ([change](../openspec/changes/drawing-tablets/)) |
| Settings profiles | Saves all settings under a name, switches between them, and exchanges them as files | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-settings-profiles/)) |
| Node view | Shows layers and masks as connected nodes, and moves masks between layers | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-node-view/)) |
| Plugins | Effects from other people as layers, in a sandbox, with a window to manage them and a kit for authors ([guide](plugins.md)) | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-plugins/)) |
| Camera profiles and looks | Built-in and imported camera profiles for RAW photos, and styles like film and black and white on top of all edits | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-24-profiles-and-looks/)) |
| UI consistency | One settings window with pages, shortcuts that can be searched and exchanged, copying, presets, and reset for selected photos, and named history steps | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-ui-consistency/)) |
| Quality of RAW photos | Sharpening and noise reduction by ISO value for new RAW photos, automatic removal of hot pixels, and sliders for purple and green fringes | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-raw-quality/)) |
| Smooth previews | Previews, layer thumbnails, and the histogram no longer block the window without a graphics card, and the histogram can show only the brightness | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-smooth-previews/)) |
| Themes | Accent color, spacing, the gray around the photo, and text size can be chosen, saved as themes, and exchanged as files | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-themes/)) |
| Camera profiles of many photos | Copied edits contain the camera profile, and the Library can change it for all selected photos that can use it | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-copy-camera-profile/)) |
| Looks and plugins in backups | Backups contain imported looks, camera profiles, and plugins. After restoring, a window lists what photos use but is missing | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-backup-looks-plugins/)) |
| Opening photos faster | The next and the previous photo are read in advance, other photos show their thumbnail until they are ready, and RAW files are decoded faster | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-faster-opening/)) |
| Choices for duplicates | The import view compares photos that the library may have, side by side. The user skips them, replaces the photo in the library, or keeps both | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-import-duplicates/)) |
| Similar photos | The Library finds photos that look similar, like smaller or turned copies and photos of a burst, and the import view can compare new photos with the library and with each other, shows similar ones as stacks, and marks the sharpest ones. The user decides about each one side by side, and photos to keep are not suggested again | 🔍 Implemented, needs checking by hand on Windows and macOS, and with photos of other cameras ([change](../openspec/changes/archive/2026-12-26-similar-photos/), [stacks](../openspec/changes/archive/2026-12-28-import-stacks/), [groups](../openspec/changes/archive/2026-12-28-import-group-review/), [sharpest](../openspec/changes/archive/2026-12-28-import-sharpest/)) |
| Color fixes | AVIF files contain their color profile. Soft proofs keep colors outside of sRGB. The app shows sRGB while macOS or Windows converts the colors for the screen | 🔍 Implemented, needs checking by hand on macOS and on Windows with HDR ([change](../openspec/changes/archive/2026-12-25-color-fixes/)) |
| Rec. 2020 and own export profiles | Exports in Rec. 2020 or in an ICC file of the user, for example of a print lab. Soft proofs convert colors in the same way | 🔍 Implemented, needs checking by hand with the profile of a real print lab ([change](../openspec/changes/archive/2026-12-25-export-profiles/)) |
| CMYK, black point, and ICC files in backups | Exports (JPEG and TIFF) and soft proofs with CMYK profiles, black point compensation, and backups with the ICC files that settings and presets use | 🔍 Implemented, needs checking by hand with the profile of a real print lab ([change](../openspec/changes/archive/2026-12-25-cmyk-black-point-backup/)) |
| Screen detection | Uses the profile that is set in the system for each screen, also in the second window. Photos have the colors of Display P3 on Macs | 🔍 Implemented, needs checking by hand on Windows and macOS with two screens ([change](../openspec/changes/archive/2026-12-25-screen-detection/)) |
| High dynamic range | Highlights brighter than white on HDR screens, and HDR exports as JPEG (Ultra HDR) and AVIF (HDR10) | 🔍 Implemented and tried in GNOME 50 without a real screen. Needs checking by hand on HDR screens with Fedora, Ubuntu, Windows, and macOS ([change](../openspec/changes/archive/2026-12-25-high-dynamic-range/)) |
| Masks follow the lens | Masks stay on the same part of the photo when the lens correction changes | 🔍 Implemented, needs checking by hand ([change](../openspec/changes/archive/2026-12-25-masks-follow-lens/)) |
| HDR photos | JPEG photos of phones keep their highlights brighter than white, on HDR screens and in HDR exports. The histogram continues above white | 🔍 Implemented, and compared with other software for two iPhone photos. Needs checking by hand on an HDR screen ([change](../openspec/changes/archive/2026-12-25-open-hdr-photos/)) |
| HEIC, AVIF, and ProRAW | Opens photos of iPhones and newer cameras in HEIC, AVIF photos, and Apple ProRAW with JPEG XL, with their metadata and HDR highlights. RAW photos that a phone has processed start without sharpening and noise reduction | 🔍 Implemented and tried on Linux with files of iPhones, Canon, Sony, and others. Needs checking by hand on macOS and Windows ([change](../openspec/changes/archive/2026-12-25-open-heic-avif-proraw/)) |
| WebP and JPEG XL with system codecs | Opens WebP and standalone JPEG XL photos through the libraries installed on the computer (libwebp, libjxl), exports WebP through libwebp and libwebpmux, and prefers the system AV1 encoder for AVIF with the bundled encoder as fallback. A Settings Codecs page lists every format and its provider, and a missing codec shows an icon with installation guidance | 🔍 Implemented and tried on Linux. Needs checking by hand on macOS and Windows ([change](../openspec/changes/archive/2026-12-28-system-codec-providers/)) |
| Videos | Videos of cameras, phones, memory cards, and folders are imported with photos, and can be sorted like them. Opening one starts the default player | 🔍 Implemented and tried on Linux. Needs checking by hand on macOS and Windows, and with a real camera ([change](../openspec/changes/archive/2026-12-25-import-videos/)) |
| Lens data in RAW photos | Lenses that are missing in the database are corrected with what the camera stored in the photo. A setting lets new RAW photos start with a corrected lens | 🔍 Implemented and checked with two photos of a Sony A7 V. Other cameras and photos with straight lines need checking by hand ([change](../openspec/changes/archive/2026-12-25-embedded-lens-correction/)) |
| Keys and dials of drawing tablets | Each key can have any action with a keyboard shortcut. Dials, rings, and strips change the brush, the zoom, or the photo, or undo and redo. Only on Wayland, if the desktop reports them. Shortcuts that a driver sends work everywhere | 🔍 Implemented and tried with a simulated tablet. Needs checking by hand with a real one ([change](../openspec/changes/drawing-tablets/)) |
| Pens of drawing tablets | Pressure changes the size or strength of the brush on Wayland and Windows, with settings and a field to try it. Pens work like a mouse on Wayland, with the eraser and both buttons. The lower button moves the photo, and so does the middle mouse button | 🔍 Implemented and tried on Linux with a simulated tablet. Needs checking by hand with a real one on GNOME, KDE, and Windows ([change](../openspec/changes/drawing-tablets/)) |
| People masks | Finds people on this computer, and selects their hair, head, face and body skin, clothes, eyes, irises, eyebrows, lips, or teeth, for everyone or for chosen people. Layer templates find them again in other photos | 🔍 Implemented and tried on Linux with ten photos. Needs checking by hand with own photos, and on Windows and macOS ([change](../openspec/changes/archive/2026-12-26-people-masks/)) |
| Sky masks | Selects the sky above the horizon with one click, without its reflections. Layer templates find it again in other photos | 🔍 Implemented and tried on Linux. Needs checking by hand with own photos, and on Windows and macOS ([change](../openspec/changes/archive/2026-12-26-sky-masks/)) |
| Color wheel masks | Selects a range of hues and saturation in a color wheel, by dragging or with a click on the photo | 🔍 Implemented and tried on Linux. Needs checking by hand with own photos, and on Windows and macOS ([change](../openspec/changes/archive/2026-12-26-color-wheel-masks/)) |
| AI noise removal | Removes the noise of a photo with a small network on this computer, with an amount, before all other edits. Exports use it too | 🔍 Implemented and tried on Linux with RAW photos of three cameras, without a graphics card. Needs checking by hand with own photos and a graphics card, also on Windows and macOS ([change](../openspec/changes/archive/2026-12-28-ai-noise-removal/)) |
| AI enlargement | Enlarges exported and printed photos up to four times with a small network on this computer, after all edits | 🔍 Implemented and tried on Linux without a graphics card. Needs checking by hand with own photos, prints, and a graphics card, also on Windows and macOS ([exports](../openspec/changes/archive/2026-12-28-ai-enlargement/), [prints](../openspec/changes/archive/2026-12-28-print-enlargement/)) |
| Dodge and burn | Makes parts of a photo lighter or darker with strokes that add up, for all tones or only shadows, midtones, or highlights | 🔍 Implemented and tried on Linux. Needs checking by hand with own photos and a pen, and on Windows and macOS ([change](../openspec/changes/archive/2026-12-28-dodge-and-burn/)) |
| Portrait retouching | Finds blemishes on faces and repairs them, makes skin more even and keeps its pores, brightens eyes, and whitens teeth | 🔍 Implemented and tried on Linux with freely licensed portraits. Needs checking by hand with own photos, and on Windows and macOS ([change](../openspec/changes/archive/2026-12-27-skin-retouching/)) |
| Red eyes | Makes pupils dark that are red from a flash, with a click or automatically for all faces | 🔍 Implemented and tried on Linux with freely licensed photos. Needs checking by hand with own photos, and on Windows and macOS ([change](../openspec/changes/archive/2026-12-27-red-eyes/)) |
| WebP quality and export destinations | WebP files with a quality or lossless. Exports go to one folder, to folders like in the Library, or next to the originals, where nothing is replaced | 🔍 Implemented and tried on Linux. Needs checking by hand on Windows and macOS ([change](../openspec/changes/archive/2026-12-27-export-gaps/)) |
| HDR merging | Makes one photo from two to nine RAW photos with different exposures. Photos taken by hand are aligned, and what moved appears once. The result is a DNG file that is edited like a RAW photo | 🔍 Implemented and tried on Linux with made series and with series of a phone. Needs checking by hand with own photos of a bracket ([change](../openspec/changes/archive/2026-12-28-merge-photos/)) |
| Panorama merging | Makes one wide photo from 2 to 40 overlapping RAW photos, in one row or several, up to a full circle. Brightness is balanced, and seams go around what moved. The result is a DNG file that is edited like a RAW photo | 🔍 Implemented and tried on Linux with made series and with real handheld photos that were made into RAW files. Needs checking by hand with own RAW photos ([change](../openspec/changes/archive/2026-12-28-merge-photos/)) |
| Camera profiles from a color chart | Finds the 24 patches of a chart, such as the Calibrite ColorChecker Passport Photo 2, in a RAW photo, makes a camera profile, and sets the white balance and exposure | 🔍 Implemented, tried with photos of one camera, needs checking by hand with a Passport Photo 2 ([change](../openspec/changes/archive/2026-12-27-color-chart/)) |
| Pick a neutral gray | A button and a shortcut to set the white balance with something gray in the photo. It shows the color at the pointer, considers the camera profile, and refuses burned out places | 🔍 Implemented and tried on Linux ([change](../openspec/changes/archive/2026-12-27-pick-neutral-gray/)) |
| Reset the interface | A button in the settings puts the theme, the text size, and the panels back to how they were at first | 🔍 Implemented and tried on Linux ([change](../openspec/changes/archive/2026-12-27-reset-interface/)) |
| Clearer controls | Larger switches at the end of the row, panels that collapse with a click on the title, sliders over the whole width, and a tool bar with groups | 🔍 Implemented and tried on Linux ([change](../openspec/changes/archive/2026-12-27-ui-polish/)) |
| Camera filter and export sizes | The Library can be filtered by camera and lens, also in smart folders. Exports can have any long edge, width, height, or percentage | 🔍 Implemented and tried on Linux ([change](../openspec/changes/archive/2026-12-27-camera-filter-and-export-sizes/)) |
| Assistants while the app is open | `lumenark mcp` is the MCP server and part of the app. Both use the library at the same time, show the changes of the other, and never replace unknown edits. A window lists what assistants changed ([change](../openspec/changes/archive/2026-12-27-assistant-log/)) | 🔍 Implemented and tried on Linux, needs checking on Windows and macOS ([change](../openspec/changes/archive/2026-12-27-mcp-with-app/)) |
| Hosted AI | Keywords from Mistral AI, Anthropic Claude, or a server with the interface of OpenAI, with progress and a way to stop. Keys are in the keychain, and each server needs permission | 🔍 Implemented and tried on Linux with a simulated server, needs checking with real accounts ([change](../openspec/changes/archive/2026-12-27-hosted-ai/)) |
| JPEG of RAW and JPEG pairs | The JPEG of the camera can be shown instead of the edited RAW photo, in the Library, in Develop, and in the focus mode, and exported without edits | 🔍 Implemented and tried on Linux. Needs checking by hand with photos of real cameras ([change](../openspec/changes/archive/2026-12-27-show-camera-jpeg/)) |
| Lumenark Hub | Publish photos to galleries with a link and get the feedback of visitors, and share projects with other computers and people through a server of the user ([guide](hub.md)) | 🔍 Implemented and tried on Linux with two copies of the app and Hub 0.1.1-alpha1. Needs checking by hand on Windows and macOS, and with a Hub on another computer with HTTPS ([change](../openspec/changes/archive/2026-12-27-lumenark-hub/)) |

Everything else in [`openspec/specs/`](../openspec/specs/) is required for v1.0
but not yet assigned to a milestone. See the v1.0 criteria in
[`vision.md`](vision.md).

The archived task list of M3 was never ticked off. The result is what this file says.

## Known gaps

Fixed gaps are removed from this list. The linked changes describe them.

| Gap | Resolve in |
|---|---|
| The GPU renderer, layers, masks, and window resizing have not been checked by hand on Windows, macOS, and common graphics cards | Before the first release (needs hardware) |
| The release workflow cross-builds the Apple Silicon package on an Intel runner and cannot start it there. The macOS workflow runs tests only on Intel; after merging it also builds and checks the Apple Silicon package there without starting it | Try it by hand before every release until the release workflow runs it natively |
| Windows downloads are not signed with a trusted developer identity; macOS downloads have an ad-hoc signature but no Developer ID signature or notarization, so both systems can warn before the first start | Before the first release |
| 10 layers at 3840×2560 took about 76 ms on an integrated GPU, above the 50 ms target. Since M3, plain exposure layers are combined into one step. Layers with a mask, a blend mode, or in groups are as slow as before | Unassigned |
| Without a graphics card, the photo is coarse while the user moves a slider, and gets sharp a moment later. A calculation that is running cannot be stopped, so a very slow one delays the next | Unassigned |
| A large RAW photo that was not read in advance takes up to a second to open, more on slow computers. Only the next and the previous photo are read in advance, which slows down editing for a moment without a graphics card | Unassigned |
| RAW files were tested with four photos from Canon and Nikon only. Other cameras, and phones, need checking with real files | Before the first release |
| Table-based profiles of screens are sampled as an approximation. On Wayland, the app assumes that the desktop converts colors from sRGB. After moving a window to another screen, its colors change once the pointer is over it. Thumbnails of the import view keep the colors of the earlier screen | Unassigned |
| CMYK photos are opened without their color profile, so their colors are not exact. Soft proofs do not simulate the color of the paper, are calculated on the CPU, and are missing in the Library. The absolute and saturation intents are missing | Unassigned |
| Color management has not been checked on a wide-gamut screen, on Windows, or on macOS | Before the first release (needs hardware) |
| Photos are limited to the colors of sRGB on Wayland, and on Windows with HDR or automatic color management, unless HDR is turned on in the app | Unassigned |
| HDR was never tried on a real HDR screen. GNOME does not tell the brightness of the screen, so the user has to choose it. On Linux it needs GNOME 48 or KDE Plasma 6.3, and Mesa 25.1, so it does not work on Ubuntu 24.04 | Before the first release (needs hardware) |
| **Highlights** at -100 brings back about one stop of light above white. Merged HDR photos can have four or more, which need a lower exposure or a mask as well | Unassigned |
| Only RAW photos can be merged. There is no preview, assistants cannot merge photos, and the lens correction that a camera stored in its photos is missing in merged HDR photos. Empty edges of a panorama can only be cropped, not filled, and the ends of a full circle can differ a little in brightness | Unassigned |
| There are no separate edits for HDR, and the strength of the brighter highlights cannot be changed. Soft proofs, thumbnails, and layer thumbnails have no highlights brighter than white | Unassigned |
| HEIC photos need a decoder of the system: on Linux libheif with HEVC, which Fedora only has in RPM Fusion, and on Windows two extensions from the Microsoft Store. The app says so, but cannot install them. Opening them on macOS and Windows was never tried | Trying it before the first release |
| HEIC files with several pictures, such as bursts, open only the main one, and pictures made of overlapping parts do not open | Unassigned |
| No real Apple ProRAW file was tested, only a made one with the same kind of data | Before the first release |
| Videos have no picture in the library, only a sign for playing. Their size and location are only known for MP4 and MOV files | Unassigned |
| Videos are not imported from watched folders and tethered sessions | Unassigned |
| The histogram and its clipping warnings show sRGB, even if exports use a larger color space | Unassigned |
| Masks of AI providers can be stored but not created or rendered. The subject tool goes by color, so it misses parts of subjects that look like their surroundings. Only people and the sky are found with trained models | Unassigned |
| Masks of people have a resolution of 1536 pixels at the longer side, so single hairs and very small faces are not exact. Animals and drawings can be taken for people. If people touch each other, clothes and hands of one can be counted to the other. Eyes and lips of faces from the side are found incompletely | Unassigned |
| Masks of the sky are not exact at fine branches and masts, and often miss black skies at night. Smooth walls, snow, fog, and empty pictures can be taken for sky ([measurements](../assets/sky/README.md#quality)) | Unassigned |
| AI noise removal is only for the whole photo, was not trained with noise of X-Trans sensors, and does not show in thumbnails. Its result is not saved, so it is calculated again when such a photo is opened, which takes long without a graphics card ([measurements](../assets/denoise/README.md#quality)) | Unassigned |
| AI enlargement is only in exports and prints, and takes minutes without a graphics card. It cannot add an enlarged photo to the library ([measurements](../assets/enlarge/README.md#quality)) | Unassigned |
| Keyword suggestions (Ollama and hosted providers), noise removal, enlargement, and masks of people and the sky are the only user-facing AI features. The ONNX foundation has linear tiles, executable health checks, bounded prepared-model caching, halo-aware scale-aware tiling, direct PixelShuffle, both DepthToSpace modes, and opset-11/13 Pad constant, reflection, and edge support. Sixteen generated fixtures pass on CPU and wgpu. An authorized ONNX Model Zoo ×3 graph also executed on CPU/wgpu with independent output checks, but its fixed 224×224 one-channel input needs YCbCr and fixed-tiling design, and its decomposed PixelShuffle leaves direct-export real-model validation open. A generic explicit model-download domain/service implementation has 39 focused offline Unix service tests and 9 domain tests for verified streaming, hashing, cancellation, identity-checked atomic no-overwrite storage, and executable health checks. It remains crate-private with no compiled registry, settings UI, public app boundary, or real catalog entry. Unix staging uses descriptor-relative creation and no-replace rename, identity-checked directory cleanup, verified mode 0700, and staging/final-validation panic cleanup; Windows fails closed before staging pending a native owner-only ACL and Windows validation. Residual pathname TOCTOU, platform atomicity validation, and forcible blocked-filesystem/native-call termination hardening remain before enablement. Performance work, app settings and buttons for own models, Develop-layer/export integration, and AI sharpening, object removal, culling, and text edits remain missing | Unassigned |
| Hosted AI providers only suggest keywords, and were not tried with real accounts. Without a keychain service on Linux, API keys must be entered after every start | Unassigned |
| Perspective is corrected as for a common wide-angle lens, not the one of the photo, so proportions can be off by about a percent, and more for strong corrections. Finding lines was tested with few photos | Unassigned |
| Older Nikon cameras store only the numbers of a lens. If several lenses have them, the user must choose. Other manufacturers are read only if they use the standard field | Unassigned |
| Dark corners are not corrected with the data in photos of Sony cameras, because its meaning is not confirmed. The data of Canon cameras is used only as far as `flashraw` knows it | Unassigned |
| The starting sharpness and noise reduction depend on the ISO value only, not on the camera. They were chosen with four photos | Unassigned |
| Hot pixels next to each other or in fine structures stay, and so do damaged rows and pixels that are too dark. Removal was never tried with a real photo from an X-Trans sensor | Unassigned |
| Purple or green things at strong edges lose color as well if fringes are removed. The correction cannot be limited to a part of the photo | Unassigned |
| Finding dust also repairs a few small dark details that are not dust, and misses very weak dust in noisy photos | Unassigned |
| Finding blemishes can take hairs of a beard and dark lines for spots, and misses faint or large ones. Small faces are not searched. Smooth skin also weakens wrinkles, freckles, and makeup, and the glow of glossy skin stays | Unassigned |
| Similar photos are not compared by their faces: photos with a blurred face or closed eyes have no hint | Only the requirements exist ([change](../openspec/changes/faces-and-eyes/)). It starts after the simple hint about sharpness was tried with real bursts |
| Finding red eyes misses weak ones and those in very small faces, which need a click. The shining eyes of animals are not corrected | Unassigned |
| Very large repairs take a moment to calculate, so moving them is not smooth | Unassigned |
| Without a graphics card, exports with sharpening and noise reduction take several seconds | Unassigned |
| Masks follow the lens correction with small differences: ellipses stay ellipses, and a brush stroke gets wider or narrower as a whole. Masks that shifted in an older version have to be corrected by hand. An assistant (MCP) cannot change the edits of a photo with an ellipse or brush larger than the photo | Unassigned |
| Exports into a watched folder are imported as new photos, for example if they go next to originals there | Unassigned |
| Assistants (MCP) cannot start imports or use AI features, although the [spec](../openspec/specs/mcp-server/spec.md) requires both | Unassigned |
| AVIF exports without HDR are 8-bit only | Accepted limitation of the system and bundled encoders; HDR exports are 10-bit |
| Painted masks and subjects must be checked after using a layer template, and the signs for that disappear when the app closes. A subject that is somewhere else than in the original photo is not found | Unassigned |
| The pressure of pens is not read on macOS and X11, and the second window has only brush, eraser, and repair. On GNOME, a pen cannot use the title bars of windows | Next steps of drawing tablets ([change](../openspec/changes/drawing-tablets/)). See [the tablet guide](tablets.md) for drivers and known problems |
| Focus points were tested with photos from Canon, Sony, Fujifilm, Olympus, Panasonic, Leica, and Apple, but not from Nikon. Nikon cameras with a mirror store only the number of a point, whose position is not known. Pentax and Ricoh are not supported, and points cannot be shown for photos that another application cropped or turned | Unassigned |
| A Lumenark Hub was only tried on the same computer, there also behind nginx with HTTPS and with a project of 403 photos, but not over the internet. The log of a project is never shortened, so joining an old one can take long | Before the first release |
| The Hub 0.1.1-alpha1 does not tell the other computers of the same person that a file is needed, so they ask every 10 seconds, and every second while files are sent. When it is stopped, it waits for connected apps. Both need changes there (H10 and H11 in the [design](../openspec/changes/archive/2026-12-27-lumenark-hub/design.md)) | Next version of the Hub |
| Pictures that were taken out of a gallery, or whose link has ended, stay on the disk of the Hub. Titles and other metadata of published photos cannot be changed, and videos cannot be published | Unassigned |
| Shared projects do not contain looks, camera profiles, and plugins, and files over 512 MB. Each version of a painted mask is sent completely, up to 32 MiB for the edits of a photo. While edits of many megabytes are stored, the window can stop for a moment | Unassigned |
| Layers nested in groups have no thumbnails (top-level layers and the background do) | Unassigned |
| While cropping, a vignette is shown for the whole photo and not for the new crop | Unassigned |
| The strength of the adjustment sliders has not been compared with real photos | Before the first release |
| Importing by USB was tested with a simulated camera only | Before the first release (needs hardware) |
| macOS claims USB cameras for itself, which can block the import. The memory card works | Unassigned |
| Photos on a USB camera are recognized by name, size, and time only. Those that are imported again are downloaded to find duplicates. Their previews can be sideways, and some cameras have none | Unassigned |
| Tethering is missing on Windows, because there is no official libgphoto2 for it (ADR-030). A watched folder works there, together with the software of the manufacturer | Needs somebody who builds libgphoto2 for Windows, and a solution for its USB driver |
| Tethering was tested with simulated cameras only. Live view, white balance, and the focus mode have never been used with a real camera | Before the first release (needs hardware) |
| macOS claims USB cameras for itself, which can block tethering as well | Unassigned |
| Tethering cannot move the focus, take videos, or use wireless cameras. A camera must be connected again by hand after it was unplugged | Unassigned |
| New photos in a watched folder take on the adjustments of the photo before them, but not its layers, repairs, crop, and lens corrections. If the user keeps editing an older photo, the changes do not reach the next one | Unassigned |
| One folder can be watched at a time, not during a tethered session, and only until the app closes. A transfer that pauses for more than two seconds can be imported incomplete. Copied photos are then added once more when they are complete | Unassigned |
| The mark for the sharpest new photos does not know the subject: a photo with a blurred face in front of a sharp background can have it. | Unassigned |
| Similar photos on a USB camera are not found before the import, because the previews of cameras are too small. Strong crops are not found at all. | Unassigned |
| A photo that was replaced by an import cannot be taken back with undo. Replacing one by a similar photo of the Library can | Unassigned |
| Missing files with a new name are found only one by one or by importing their folder, and those with changed content not at all | Unassigned |
| Undo in the Library ends when the app closes. It does not include photos from watched folders and tethering, or merged photos | Unassigned |
| The OS trash backend uses the unmaintained `trash` crate. It is isolated behind `TrashMover`, but needs hand testing on every desktop OS and a maintained replacement or sustained ownership | Before the first release |
| Rules of smart folders contain one place only (AND/OR of conditions is supported) | Unassigned |
| Custom metadata fields have no filters or smart folder rules for one field, and renaming or deleting a field or template cannot be undone | Unassigned |
| Third-party develop import currently maps only the documented Process-2012 global subset. Geometry, local masks, curves, additional color mappings, named WB presets, and darktable history are separate increments. Real Adobe fixtures and hand testing on Linux/Windows/macOS are still needed | Unassigned |
| Named capture-time zones are preserved but not used for automatic DST conversion. Estimated capture times and photos with no EXIF time or offset fields use XMP rather than EXIF for the changed value; missing EXIF fields are not added to protect manufacturer notes | Unassigned |
| Exports contain XMP and EXIF data, but not the older IPTC format (IIM) | Unassigned |
| Metadata of a JPEG export is limited to 64 KB, which edits with painted masks can exceed | Unassigned |
| Virtual copies have no sidecar | Unassigned |
| Watermarks are rendered on export (text only, bundled Roboto font, 9-grid position), both globally and per project (project overrides global). Image watermarks, custom offsets, several lines, font selection, and a canvas preview are missing. Project-scoped filter facets and project templates are missing | Unassigned |
| The headless `rmcp` stdio server now has library read/write tools, develop graph/preset/layer tools, schema/edit-graph/preset resources, prompts, persistent audit with commit/status recovery, canonical interprocess headless file locks, strict configuration, and session/operator-separated settings ([guide](mcp-server.md), [Phase 2](../openspec/changes/archive/2026-12-25-mcp-server-phase2/)). [Phase 3](../openspec/changes/archive/2026-12-25-mcp-server-phase3/) adds strict rendered previews and thumbnail resources with bounded native responses and side-effect-free reads. [Phase 4](../openspec/changes/archive/2026-12-25-mcp-server-phase4/) persists camera/lens metadata on import/matching-hash open/replacement and adds camera/lens filters plus bounded inline search thumbnails. The app and the server can use a catalog at the same time (ADR-055). Export/import/AI tools, more than one server for a catalog, HTTP auth/confirmation, and automatic legacy camera/lens backfill are missing | Phase 4 implemented; follow-ups unassigned |
| The design fonts are not bundled | Unassigned |
| On Linux, only the RPM package installs a menu entry | Unassigned |
| Camera profiles were tested with made-up files only. Lumenark comes with none for certain cameras, and profiles for three kinds of light use only the first two | Before the first release (needs photos and profiles of real cameras) |
| The white balance is corrected after the camera profile, so a profile helps little if the white balance of the camera was far from the light. Profiles from a color chart are for one kind of light, and need even light on the chart | Unassigned |
| Develop presets do not contain the camera profile | Unassigned |
| Only one look can be used at a time, and only for the whole photo. Imported color tables must have three dimensions (3D LUT) and be made for sRGB | Unassigned |
| The color mixer picker and masks for color ranges and the color wheel see the photo without its camera profile | Unassigned |
| Plugins only add effects. Export formats, AI providers, and tools on the photo are missing | Unassigned |
| Photos with effects of plugins are rendered on the CPU, so previews are slower | Unassigned |
| The example plugins are not a part of releases | Unassigned |
| Themes change colors and sizes, but not fonts. Text in graphs and on photos keeps its size when the spacing is compact | Unassigned |
| The next layer cannot be selected with the keyboard | Unassigned |
| On Linux, another program of the same user can cut the connection to screen readers until the app is started again (RUSTSEC-2026-0724 in `zbus`). The app itself keeps running. `accesskit_unix` and `atspi` do not allow the fixed `zbus` 6.9 yet, so `deny.toml` has an exception | When both allow `zbus` 6.9 |
| Six crates in the dependency tree are unmaintained with no safe upgrade: chrono (a direct dependency, to be replaced with jiff), paste, ttf-parser, zvariant, zbus_names, and zvariant_derive. `deny.toml` blocks new unmaintained advisories on direct dependencies | Unassigned |

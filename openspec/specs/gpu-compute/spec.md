# GPU Compute Spec

## Purpose

GPU-accelerated image processing pipeline. GPU compute SHALL be used as much
as possible for all image operations, with support for all generally available
GPU vendors (NVIDIA, AMD, Intel) across all target platforms.

## Requirements

### Requirement: GPU-First Processing Pipeline

All image processing operations SHALL be executed on the GPU via compute
shaders whenever a compatible GPU is available. The GPU pipeline SHALL handle:

- RAW demosaicing (Bayer, X-Trans, Foveon)
- Color space conversions (RGB ↔ LAB ↔ LCH ↔ XYZ)
- Tone mapping and curve adjustments
- Exposure, contrast, highlights, shadows adjustments
- White balance corrections
- HSL / color mixer operations
- Sharpening and noise reduction (convolution filters)
- Lens corrections (distortion, chromatic aberration, vignetting)
- Geometry transformations (crop, rotate, perspective)
- Blend modes and layer compositing
- Mask rendering and feathering
- Histogram computation
- Preview rendering at interactive resolutions
- Full-resolution export rendering

#### Scenario: GPU pipeline active
- **WHEN** a compatible GPU is detected at application startup
- **THEN** all supported image operations SHALL execute as GPU compute shaders
- **THEN** the CPU SHALL only handle orchestration, I/O, and non-parallelizable tasks

#### Scenario: Slider drag uses GPU
- **WHEN** a user drags an exposure slider
- **THEN** the adjustment SHALL be applied as a GPU compute shader pass
- **THEN** the preview SHALL update within 100 ms on mid-range hardware
- **THEN** no CPU-based image processing SHALL occur for the preview update

### Requirement: Cross-Vendor GPU Support

The GPU pipeline SHALL support all generally available GPU vendors:

- **NVIDIA** — via Vulkan, DirectX 12, and Metal (macOS eGPU)
- **AMD** — via Vulkan, DirectX 12, and Metal
- **Intel** — via Vulkan, DirectX 12, Metal (Apple Silicon), and OpenGL ES
- **Apple Silicon** — via Metal (M1, M2, M3, M4 and later)

The abstraction layer SHALL use `wgpu` which provides a unified API across
Vulkan, Metal, DirectX 12, and OpenGL ES backends.

#### Scenario: NVIDIA GPU on Windows
- **WHEN** the application runs on Windows with an NVIDIA GPU
- **THEN** the DirectX 12 or Vulkan backend SHALL be selected
- **THEN** all GPU compute operations SHALL execute on the NVIDIA GPU

#### Scenario: AMD GPU on Linux
- **WHEN** the application runs on Linux with an AMD GPU
- **THEN** the Vulkan backend SHALL be selected (via AMDVLK or RADV)
- **THEN** all GPU compute operations SHALL execute on the AMD GPU

#### Scenario: Intel integrated GPU
- **WHEN** the application runs on a system with only Intel integrated graphics
- **THEN** the appropriate backend (Vulkan, DirectX 12, or Metal) SHALL be selected
- **THEN** GPU compute SHALL function correctly, with automatic quality/performance
  scaling for the lower-power hardware

#### Scenario: Apple Silicon Mac
- **WHEN** the application runs on macOS with Apple Silicon
- **THEN** the Metal backend SHALL be selected
- **THEN** all GPU compute operations SHALL execute via Metal compute shaders
- **THEN** unified memory architecture SHALL be leveraged for zero-copy texture
  access when the image renderer shares the window's device

### Requirement: Automatic Backend Selection

The system SHALL automatically select the best available GPU backend at
startup, with manual override available in settings. **Automatic** SHALL be the
default, including for settings saved by older versions. The General page of
Settings SHALL offer **Automatic** and the hardware graphics adapters reported
by `wgpu`, with their names, backends, and available device information so
that similar names can be distinguished. Software CPU adapters SHALL NOT be
explicit choices.

A manual choice SHALL identify a card/backend pair and SHALL be saved on this
computer for the next start. The choice SHALL govern only the device that
performs image processing (previews, histograms, thumbnails, and exports); the
window SHALL keep its automatically selected adapter. Settings profiles and
`.lumprofile` files SHALL NOT contain, import, or apply the choice. A new
choice SHALL NOT replace the device of the running session, and Settings SHALL
say that a restart is required and SHALL show which adapter computes now.

When the chosen card is the same physical adapter as the window's, the image
renderer SHALL share the window's device and SHALL display previews without
copies. When the chosen card is a different adapter, image processing SHALL
run on a second, independent device, and displayed results SHALL cross to the
window device through a CPU readback, because `wgpu` cannot copy textures
between devices. Interactive previews on a different-card choice MAY update
more slowly than the performance targets.

When multiple GPU backends are available, automatic selection SHALL prefer
backends in this order:
1. Metal (macOS/iOS)
2. Vulkan (Linux, Windows, macOS via MoltenVK)
3. DirectX 12 (Windows)
4. OpenGL ES (fallback)

Automatic selection SHALL prefer discrete GPUs over integrated GPUs. If a
saved card is unavailable, matches more than one adapter because no unique
stable identity is exposed, or its device cannot be created, the system SHALL
use automatic selection instead of failing startup or guessing. It SHALL inform
the user and SHALL keep the saved choice so that a later restart can use the
card when it becomes available and identifiable.

#### Scenario: Backend priority
- **WHEN** multiple GPU backends are available and **Automatic** is selected
- **THEN** the system SHALL prefer backends in the order listed above
- **THEN** the system SHALL prefer discrete GPUs over integrated GPUs

#### Scenario: GPU selection in multi-GPU systems
- **WHEN** a system has both integrated and discrete GPUs
- **THEN** the discrete GPU SHALL be preferred for compute workloads in
  **Automatic** mode
- **THEN** the user SHALL be able to select a specific card/backend entry in
  settings for image processing
- **WHEN** the user restarts after selecting that entry
- **THEN** the selected adapter SHALL perform the image rendering, and the
  window SHALL keep its automatically selected adapter

#### Scenario: Same card exposed through different backends
- **WHEN** one physical card is reported through more than one backend
- **THEN** Settings SHALL distinguish the entries by backend
- **THEN** choosing an entry SHALL select both that card and that backend for
  image processing

#### Scenario: Similar card names
- **WHEN** adapters have the same or similar names, including on the same
  backend
- **THEN** Settings SHALL use available backend, device type, and PCI bus ID
  information to distinguish them
- **THEN** if no unique stable identity exists, the identical-adapter fallback
  scenario applies

#### Scenario: Choice governs compute only
- **WHEN** a user selects a card/backend entry in Settings
- **THEN** image processing SHALL use that card after the next restart
- **THEN** the window SHALL keep its automatically selected adapter, before
  and after the restart

#### Scenario: Same card shares the window device
- **WHEN** the chosen card is the same physical adapter as the window's
- **THEN** the image renderer SHALL share the window's device
- **THEN** previews SHALL be displayed without copies

#### Scenario: Different card uses a CPU readback
- **WHEN** the chosen card is a different adapter than the window's
- **THEN** image processing SHALL run on a second, independent device
- **THEN** displayed results SHALL cross to the window device through a CPU
  readback
- **THEN** exports, histograms, and thumbnails SHALL be unaffected apart from
  which GPU does the work

#### Scenario: Choice waits for restart
- **WHEN** a user changes the graphics-card choice while the app is running
- **THEN** the new choice SHALL be saved
- **THEN** the current window and image renderer SHALL keep their current
  adapters
- **THEN** Settings SHALL say that the change applies after a restart and
  SHALL continue to show the active compute adapter

#### Scenario: Older settings
- **WHEN** settings from an older version contain no graphics-card choice
- **THEN** **Automatic** SHALL be used

#### Scenario: Damaged graphics-card settings
- **WHEN** settings contain a damaged graphics-card section
- **THEN** **Automatic** SHALL be used
- **THEN** unrelated settings SHALL be preserved

#### Scenario: Selected card is unavailable
- **WHEN** the saved card is not present at startup
- **THEN** the system SHALL start with automatic selection
- **THEN** the user SHALL be informed of the fallback
- **THEN** the saved choice SHALL be retained
- **WHEN** the card is connected again and the app restarts
- **THEN** the saved card SHALL be selected if it is uniquely identifiable

#### Scenario: Selected card's device cannot be created
- **WHEN** the saved card is present but a device cannot be created on it
- **THEN** the system SHALL start with automatic selection and inform the user
- **THEN** the saved choice SHALL be retained

#### Scenario: Identical adapters cannot be distinguished
- **WHEN** the saved identity matches more than one usable adapter
- **THEN** the system SHALL NOT guess which physical card was chosen
- **THEN** the system SHALL use automatic selection and inform the user

#### Scenario: Software adapter
- **WHEN** `wgpu` reports only a software CPU adapter, or reports one beside
  hardware adapters
- **THEN** the software adapter SHALL NOT be offered as an explicit
  graphics-card choice
- **THEN** automatic selection and the existing CPU fallback SHALL remain
  unchanged

#### Scenario: Settings profiles
- **WHEN** a user saves, switches, imports, or undoes a settings profile,
  including a legacy or hand-edited profile that contains a graphics-card value
- **THEN** the computer's saved graphics-card choice SHALL NOT change
- **THEN** the running adapters SHALL NOT change

### Requirement: CPU Fallback

When no compatible GPU is available or a GPU operation fails, the system SHALL
fall back to CPU-based processing on multiple threads.

#### Scenario: No GPU available
- **WHEN** no compatible GPU is detected, or only a software adapter
- **THEN** the system SHALL use CPU-based processing
- **THEN** a notification SHALL inform the user that GPU acceleration is unavailable
- **THEN** all features SHALL remain functional (at reduced performance)

#### Scenario: GPU failure during operation
- **WHEN** a GPU compute shader or memory allocation fails
- **THEN** the current operation SHALL complete on the CPU without data loss
- **THEN** the user SHALL be notified of the fallback

#### Scenario: GPU device lost
- **WHEN** the GPU device is lost while the application is running
- **THEN** all edits SHALL be saved to the catalog
- **THEN** the user SHALL be asked to restart, if the system can still show a dialog

### Requirement: Compute Shader Architecture

Image operations SHALL be implemented as modular compute shaders that can be
chained into a processing pipeline. Each operation SHALL be a self-contained
shader pass with defined inputs and outputs.

#### Scenario: Chained operations
- **WHEN** an edit graph contains Exposure → Color Grade → Sharpen layers
- **THEN** each layer SHALL execute as a separate GPU compute pass
- **THEN** intermediate results SHALL remain in GPU memory (no CPU round-trips)
- **THEN** the final result SHALL be presented as a texture

#### Scenario: Tile-based processing for large images
- **WHEN** processing an image larger than GPU memory can handle at once
- **THEN** the image SHALL be processed in tiles
- **THEN** tile boundaries SHALL be handled with appropriate overlap for
  filter operations (blur, sharpen)
- **THEN** the final result SHALL be seamless across tile boundaries

### Requirement: GPU Memory Management

The system SHALL efficiently manage GPU memory for image textures, intermediate
buffers, and compute resources.

#### Scenario: Memory pressure handling
- **WHEN** GPU memory is insufficient for the requested operation
- **THEN** the system SHALL automatically reduce preview resolution
- **THEN** or process in smaller tiles
- **THEN** the user SHALL be informed if quality is reduced

#### Scenario: Memory usage reporting
- **WHEN** the user views system status
- **THEN** current GPU memory usage SHALL be displayed
- **THEN** the display SHALL show allocated vs available memory

### Requirement: Performance Targets

The GPU pipeline SHALL meet the following performance targets on mid-range
hardware (e.g. NVIDIA GTX 1660 / AMD RX 6600 / Intel Arc A380 / Apple M1) when
the image renderer shares the window's device (**Automatic** or a same-card
manual choice):

| Operation | Target |
|---|---|
| Preview render (25 MP, full edit stack) | < 100 ms |
| Slider drag update (preview resolution) | < 50 ms |
| Histogram computation | < 10 ms |
| Export render (50 MP, full edit stack) | < 5 seconds |
| RAW demosaic + base development | < 500 ms |
| Layer composite (10 layers with masks) | < 200 ms |

#### Scenario: Interactive editing performance
- **WHEN** a user drags any adjustment slider and the image renderer shares
  the window's device
- **THEN** the preview SHALL update at minimum 20 FPS
- **THEN** on high-end hardware, the preview SHALL update at 60 FPS

### Requirement: GPU Compute for AI Inference

AI inference operations (denoise, sharpen, super-resolution, masking) SHALL
leverage GPU compute when available, using the same cross-vendor abstraction.

#### Scenario: AI denoise on GPU
- **WHEN** a user applies AI denoise with a local provider
- **THEN** the inference SHALL execute on the GPU via the appropriate backend
  (CUDA via candle/ort for NVIDIA, DirectML for Windows, Metal for macOS,
  Vulkan compute for cross-vendor)
- **THEN** the result SHALL be returned as a GPU texture for immediate display

### Requirement: Shader Hot-Reload (Development)

During development, compute shaders SHALL support hot-reloading without
restarting the application, enabling rapid iteration on image processing
algorithms.

#### Scenario: Shader development workflow
- **WHEN** a developer modifies a compute shader file
- **THEN** the shader SHALL be recompiled and reloaded automatically
- **THEN** the preview SHALL update to reflect the changed shader

### Requirement: Matching Renderers

The GPU and CPU renderers SHALL produce the same image from the same edit graph,
within 1/255 per channel in 8-bit sRGB output, or 3/255 in channels that are nearly black
while another one is bright.

#### Scenario: Export without a GPU
- **WHEN** the same edit is exported once on the GPU and once on the CPU
- **THEN** no visible difference SHALL exist between them

### Requirement: Screen-Resolution Preview

Previews SHALL be rendered only for the visible part of the image, at the
resolution at which it is displayed.

#### Scenario: Zoom to 100%
- **WHEN** a user zooms a 50 MP image to 100%
- **THEN** the visible part SHALL be rendered from full-resolution pixels
- **THEN** parts outside the view SHALL NOT be rendered

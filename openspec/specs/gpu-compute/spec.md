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
- **THEN** unified memory architecture SHALL be leveraged for zero-copy texture access

### Requirement: Automatic Backend Selection

The system SHALL automatically select the best available GPU backend at
startup, with manual override available in settings.

#### Scenario: Backend priority
- **WHEN** multiple GPU backends are available
- **THEN** the system SHALL prefer backends in this order:
  1. Metal (macOS/iOS)
  2. Vulkan (Linux, Windows, macOS via MoltenVK)
  3. DirectX 12 (Windows)
  4. OpenGL ES (fallback)
- **THEN** the system SHALL prefer discrete GPUs over integrated GPUs
- **THEN** the user SHALL be able to override the selection in settings

#### Scenario: GPU selection in multi-GPU systems
- **WHEN** a system has both integrated and discrete GPUs
- **THEN** the discrete GPU SHALL be preferred for compute workloads
- **THEN** the user SHALL be able to select a specific GPU in settings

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
hardware (e.g. NVIDIA GTX 1660 / AMD RX 6600 / Intel Arc A380 / Apple M1):

| Operation | Target |
|---|---|
| Preview render (25 MP, full edit stack) | < 100 ms |
| Slider drag update (preview resolution) | < 50 ms |
| Histogram computation | < 10 ms |
| Export render (50 MP, full edit stack) | < 5 seconds |
| RAW demosaic + base development | < 500 ms |
| Layer composite (10 layers with masks) | < 200 ms |

#### Scenario: Interactive editing performance
- **WHEN** a user drags any adjustment slider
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

# Dependencies — Open Source Libraries

All dependencies must be open-source and license-compatible with the project's
license (**Apache-2.0**). Their licenses must also allow photographs and other
works created, edited, or exported with Lumenark to be used and sold
**commercially**. This output-use requirement is separate from the rights to
sell or redistribute the software itself. C/C++ libraries are acceptable behind
safe Rust wrappers but are flagged below.

> **Note:** The "License" column shows each crate's own license, not the
> project license. All listed crates are compatible with Apache-2.0 distribution.

## UI & Windowing

| Need | Crate | License | Notes |
|---|---|---|---|
| UI framework | `egui` / `eframe` | MIT OR Apache-2.0 | **CONFIRMED** — see `ui-framework-decision.md` |
| Dockable panels | `egui_dock` (`serde`) | MIT | Panel layout system. The feature stores the layout |
| Extra widgets | `egui_extras` | MIT OR Apache-2.0 | Tables, spinners, date picker |
| Windows with a high dynamic range | `egui-wgpu` with changes, in `vendor/egui-wgpu/` | MIT OR Apache-2.0 | A copy, because `egui` only has windows with 8 bits (ADR-037). Update it together with `egui` |
| Dynamic range of screens on Wayland | `wayland-client`, `wayland-protocols` | MIT | Already used by `winit`. Pure Rust |
| Native file dialogs | `rfd` | MIT | Async, cross-platform |
| Global hotkeys | `global-hotkey` | Apache-2.0 | System-wide shortcuts (optional) |

## Image Processing & Rendering

| Need | Crate | License | Notes |
|---|---|---|---|
| GPU compute / rendering | `wgpu` | MIT OR Apache-2.0 | Core of the image pipeline. Backends: Vulkan (NVIDIA/AMD/Intel/Linux), Metal (Apple Silicon/macOS), DirectX 12 (Windows), OpenGL ES (fallback). See `openspec/specs/gpu-compute/spec.md` |
| Shader parameters | `bytemuck` | Zlib OR Apache-2.0 OR MIT | Typed data to GPU buffers |
| Waiting for GPU setup | `pollster` | Apache-2.0 OR MIT | Runs `wgpu` async calls without a runtime |
| Image types & basic ops | `image` | MIT OR Apache-2.0 | Decode/encode JPEG, PNG, WebP, TIFF, AVIF, etc. |
| AVIF encoding (via `image`) | `ravif` + `rav1e` | BSD-3-Clause / BSD-2-Clause | Pure-Rust AVIF encoder. Pulled in by the `avif` feature of `image`. 8-bit encode only. Lumenark adds the ICC profile, and uses `rav1e` with `avif-serialize` (BSD-3-Clause) directly for 10 bits and HDR (ADR-037) |
| 16-bit floating point | `half` | MIT OR Apache-2.0 | Pixels of photos (ADR-018). Also used by `wgpu` |
| RAW decoding | `flashraw` (`jpegxl`, `rayon`, `simd`) | MIT OR Apache-2.0 | Decodes and develops RAW files. Pure Rust (ADR-016). `jpegxl` adds `jxl-oxide` (MIT OR Apache-2.0) for newer Apple ProRAW files |
| AVIF decoding | `rav1d` (no assembler code) | BSD-2-Clause | Port of `dav1d` to Rust (ADR-040). The assembler code is twice as fast, but every computer that builds the app would need `nasm` |
| HEIC decoding on Linux | libheif 1.13 or newer, loaded with `libloading` | LGPLv3 (libheif) ⚠️, ISC (`libloading`) | Not linked and not shipped. Users install it, with a decoder for HEVC (ADR-040) |
| HEIC decoding on macOS and Windows | `objc2-image-io`, `objc2-core-foundation`; `windows` | Zlib OR Apache-2.0 OR MIT; MIT OR Apache-2.0 | Decoders of the system: ImageIO, and the Windows Imaging Component. Same versions as in `wgpu` |
| Color science | `palette` | MIT OR Apache-2.0 | Color spaces, conversions, LAB/LCH |
| ICC profiles | `moxcms` | BSD-3-Clause OR Apache-2.0 | Color management in pure Rust (ADR-019). Also used by `image` |
| TIFF export | `tiff` (no features) | MIT | `image` cannot write EXIF data to TIFF files |
| CMYK JPEG export | `jpeg-encoder` | (MIT OR Apache-2.0) AND IJG | `image` cannot write CMYK. Pure Rust. This software is based in part on the work of the Independent JPEG Group, see `NOTICE` |
| WebP export | `image-webp` | MIT OR Apache-2.0 | `image` cannot write XMP to WebP files. Already used by `image` |
| Lens database | Data of Lensfun in `assets/lensfun/` | CC BY-SA 3.0 | Distortion, color fringes, vignetting. The library (LGPL) is not used (ADR-021) |
| Reading the lens database, and compressing files in backups (`flate2`) | `roxmltree`, `flate2` | MIT OR Apache-2.0 | XML and gzip, pure Rust. Already used by other dependencies |
| Fast resize | `fast_image_resize` | MIT OR Apache-2.0 | SIMD-optimized resizing |
| Blur / convolution | `imgproc` / custom wgpu | MIT OR Apache-2.0 | GPU-accelerated preferred |
| Font rasterization (watermarks) | `ab_glyph` | Apache-2.0 | Pure-Rust glyph rasterization for text watermarks on export |
| Watermark font | Roboto Regular in `assets/fonts/` | Apache-2.0 | Bundled via `include_bytes!` so rendering is identical on every platform. (c) Google; see `assets/fonts/LICENSE-Roboto.txt` |

## Data & Storage

| Need | Crate | License | Notes |
|---|---|---|---|
| Catalog database | `rusqlite` (bundled) | MIT | SQLite — self-contained catalog file |
| Async DB alternative | `sqlx` | MIT OR Apache-2.0 | If async DB access is preferred |
| DB migrations | `refinery` or `sqlx migrate` | MIT OR Apache-2.0 | Schema versioning |
| Serialization | `serde` + `serde_json` | MIT OR Apache-2.0 | Edit graphs, settings, presets |
| XMP sidecars | `roxmltree` + custom | MIT OR Apache-2.0 | Finds properties. Only their text is replaced, so content of other applications stays |
| EXIF | `kamadak-exif` | BSD-2-Clause | Reads the capture time. Pure Rust |
| Content hashing | `blake3` | MIT OR Apache-2.0 | Fast file fingerprinting for duplicate detection and exact model-download verification |
| Temporary model path types | `tempfile` | MIT OR Apache-2.0 | Cleanup-disabled `NamedTempFile`/`TempPath` for health-check paths and diagnostics; staging chmod, creation, and persistence use descriptor-relative operations |
| Descriptor-relative staging (Unix) | `rustix` 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Safe `openat`/`fchmod`/`fstat`/`statat`, `renameat_with(NOREPLACE)`, and `unlinkat` wrappers for staging creation, persistence, temporary removal, and identity-checked directory cleanup; remaining pathname races are documented in the active change; no new unsafe code |
| OS trash/recycle bin | `trash` 5.4.2 | MIT | Moves files to the Linux/macOS/Windows trash behind the replaceable service `TrashMover` trait; never a permanent-delete fallback. Source: https://github.com/Byron/trash-rs and https://crates.io/crates/trash/5.4.2. Upstream is marked **unmaintained**; isolate and review/replace before release. MIT permits commercial use of user works and software redistribution, with no copyleft or output restriction |

## Plugins

| Need | Crate | License | Notes |
|---|---|---|---|
| Running plugins | `wasmtime` 51 | Apache-2.0 WITH LLVM-exception | Sandbox for WebAssembly (ADR-031). Only the features for compiling and running, without WASI. Version 52 needs Rust 1.98 |
| WebAssembly as text (tests only) | `wat` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Dev-dependency |

## Camera & Import

| Need | Crate | License | Notes |
|---|---|---|---|
| Import from USB cameras and phones | `mtp-rs` | MIT OR Apache-2.0 | MTP and PTP in pure Rust (ADR-017). The feature `virtual-device` simulates a camera in tests |
| Waiting for camera requests | `pollster` | Apache-2.0 OR MIT | See above. Imports run on a thread of their own |
| Playing videos | `open` | MIT | Starts the default program of the system for a video (ADR-041) |
| Tethered capture | libgphoto2 2.5, loaded with `libloading` | LGPLv2.1 (libgphoto2) ⚠️, ISC (`libloading`) | Not linked and not shipped. Users install it. Not on Windows (ADR-030) |
| Freeing memory of libgphoto2 | `libc` | MIT OR Apache-2.0 | Not on Windows. Already used by other dependencies |
| Colors of screens on Windows | `windows-sys` | MIT OR Apache-2.0 | ADR-034, ADR-035. Already used by other dependencies |
| Colors of screens on X11 | `x11rb` | MIT OR Apache-2.0 | ADR-035. Already used by `winit` |
| Pens of drawing tablets on Wayland | `wayland-client`, `wayland-protocols`, `smithay-client-toolkit`, `raw-window-handle`, `rustix` | MIT, Apache-2.0, Zlib | ADR-043. All already used by `winit`. `wayland-server` (MIT) is used in tests only |
| Display P3 on macOS | `objc2`, `objc2-app-kit`, `objc2-core-graphics`, `objc2-foundation`, `objc2-quartz-core` | MIT, or Zlib OR Apache-2.0 OR MIT | ADR-035. Already used by `wgpu` and others |
| Async runtime | `tokio` | MIT | All async I/O |

## AI Integration

| Need | Crate | License | Notes |
|---|---|---|---|
| Local inference (pure Rust) | `candle` | MIT OR Apache-2.0 | Hugging Face's Rust ML framework — local models |
| Local ONNX inference | `tract-onnx` 0.23.12 | MIT OR Apache-2.0 | Pure-Rust ONNX runtime. Source: https://github.com/sonos/tract. License does not restrict commercial use of user output |
| GPU backend for tract | `tract-wgpu` 0.23.12 | MIT OR Apache-2.0 | Alpha wgpu 31 backend for Vulkan/Metal/DX12, independent of the app's wgpu 30 renderer. Source: https://github.com/sonos/tract. License does not restrict commercial use of user output |
| ONNX Runtime | `ort` | MIT (bindings) | Broader model zoo, C++ runtime ⚠️ |
| Models that find people | MediaPipe BlazeFace (Full Range), Face Mesh V2, and Multiclass Segmentation in `assets/people/` | Apache-2.0 | 11.7 MB, built into the app (ADR-045). By Google, converted to ONNX. Sources, model cards, and hashes: `assets/people/README.md`. The license does not restrict commercial use of user output |
| ONNX test fixtures (dev only) | `prost` 0.14 | Apache-2.0 | Generates tiny identity and ×2 ONNX models in tests; no model weights. Source: https://github.com/tokio-rs/prost. License does not restrict commercial use of user output |
| LLM client (Ollama) | `ollama-rs` | MIT | Local LLM server client |
| HTTP client (hosted APIs and explicit model downloads) | `reqwest` | MIT OR Apache-2.0 | Mistral, Anthropic, OpenAI-compatible, Ollama (localhost), and curated user-initiated model downloads. rustls-tls, no OpenSSL; chunked `Response::chunk` without the optional `stream` feature |
| Base64 encoding | `base64` | MIT OR Apache-2.0 | Image encoding for vision model requests; MCP image/resource usage is listed below |
| Async trait macros | `async-trait` | MIT OR Apache-2.0 | Provider trait objects |
| Tokenizers | `tokenizers` | Apache-2.0 | For local LLM providers |
| OS keychain | `keyring` | MIT OR Apache-2.0 | Secure API key storage |
| Cancellation tokens | `tokio-util` | MIT | CancellationToken for AI operation cancellation |

## MCP Server

| Need | Crate | License | Notes |
|---|---|---|---|
| MCP SDK | `rmcp` | MIT OR Apache-2.0 | Official Rust MCP SDK (modelcontextprotocol/rust-sdk) |
| Transport | built into `rmcp` | — | SDK supports stdio + Streamable HTTP; Phases 2–3 use stdio only, with Lumenark input normalization and exact render-response frame budgets |
| Exact render-number input | `tokio-util` `codec`/`io` + project-owned JSON span lexer | MIT (tokio-util); Apache-2.0 (lexer) | Preserves original numeric lexemes with nested metadata support; neither `raw_value` nor `arbitrary_precision` is enabled |
| Schema generation | `schemars` | MIT | JSON Schema for tool definitions |
| Native image and blob resources | `base64` | MIT OR Apache-2.0 | Standard base64 for rendered MCP image blocks and thumbnail blobs; encoded length is checked before allocation |
| Interprocess writer ownership | `fs2` | MIT OR Apache-2.0 | Cross-platform advisory identity/path locks held for the headless server lifetime; coordinates catalog, settings, and preset files between MCP processes |
| Atomic settings replacement | `tempfile` | MIT OR Apache-2.0 | Temporary sibling, file sync, and atomic persistence of headless settings |

## Release Tooling

| Need | Tool | License | Notes |
|---|---|---|---|
| Third-party license inventory | `cargo-about` 0.9.3 | MIT OR Apache-2.0 | Pinned build/CI tool; not bundled in the application. Install with `cargo install cargo-about --version 0.9.3 --locked --features cli` |
| NOTICE generation and package checks | Python 3.11+ | PSF-2.0 | Build/release tooling only; uses the standard library, including `tomllib` |

## Logging, Errors & Utilities

| Need | Crate | License | Notes |
|---|---|---|---|
| Logging | `tracing` + `tracing-subscriber` | MIT | Structured, async-aware logging |
| Error handling (lib) | `thiserror` | MIT OR Apache-2.0 | Typed errors in libraries |
| Error handling (app) | `anyhow` | MIT OR Apache-2.0 | Application-level error propagation |
| CLI parsing | `clap` | MIT OR Apache-2.0 | CLI frontend + developer tools |
| Config | `config` or `figment` | MIT OR Apache-2.0 | Layered configuration (file + env + defaults) |
| Directories | `directories` | MIT OR Apache-2.0 | Platform-correct config/cache paths |
| UUID | `uuid` | MIT OR Apache-2.0 | Image IDs, job IDs |
| Date/time | `chrono` | MIT OR Apache-2.0 | EXIF dates, catalog timestamps |
| Same file under another path | `same-file` | Unlicense OR MIT | Export protection, model-download identity checks, and MCP lock identities: detects links, hard-link aliases, and replacements on all platforms without unsafe code |
| Windows executable icon (build only) | `winresource` | MIT | Build dependency. Embeds `assets/icons/windows/lumenark.ico`; does nothing on other targets |
| Cancellation | `tokio-util` | MIT | CancellationToken for async ops |

## Distribution Notices

The root `NOTICE` is generated; do not edit it manually. It contains complete license
and attribution texts for normal runtime dependencies across all six release targets,
bundled assets listed in `packaging/notices.toml`, and standard license, copying,
NOTICE, patent, and copyright files found in runtime crate packages, plus every
validated `cargo-about` source path (including nonstandard filenames such as
`fonts/OFL.txt` and `fonts/UFL.txt`). Additional files and legacy encodings can be
declared with reviewed `[[crate_files]]` entries. Workspace crates are covered by
the root `LICENSE`. Build-only and dev-only dependency branches are excluded, but
any build script that embeds third-party source or data requires a separate review.

The collector rejects symlinks, external or ambiguous source ownership, and paths
outside crate package roots. Every harvested source must match its crate-relative
file bytes and decoded text. A canonical SPDX fallback is fatal unless
`packaging/notices.toml` pins its exact text hash, a review reason, and the reviewed
crate set: the complete set for sourceless variants or the exact unsourced subset
for mixed variants. This prevents a new crate from silently inheriting another
crate's source or an unreviewed fallback. External fetched-source paths are
rejected pending explicit reviewed provenance; no such exception is currently
configured.

After changing relevant inputs, regenerate and review it:

```bash
cargo install cargo-about --version 0.9.3 --locked --features cli
python3 packaging/generate_notices.py
python3 packaging/generate_notices.py --check
python3 -m unittest discover -s packaging/tests -p 'test_*.py' -v
# After dist build --artifacts=global:
python3 packaging/customize_installers.py
python3 packaging/customize_installers.py --check
```

Generation can use the network to retrieve license files omitted from published
crates, but the renderer accepts only validated package-contained source paths;
external fetched paths fail for explicit review rather than being trusted. The
committed `NOTICE` is packaged offline. `about.toml` records accepted license
expressions and release targets; unknown expressions and unreadable or missing
texts fail generation and need a reviewed clarification.

Acceptance in `about.toml` does not remove license obligations. In particular:

- **MPL-2.0** (`option-ext`) requires its license and source-availability obligations
  to be reviewed for each distribution model. The generated notice includes its text
  and upstream repository link.
- **CDLA-Permissive-2.0** (`webpki-roots`) and **Unicode-3.0** data terms remain
  applicable to their respective data.
- **OFL-1.1** and **Ubuntu-font-1.0** font terms included through
  `epaint_default_fonts` remain applicable. The same crate also bundles Hack,
  DejaVu/Bitstream Vera, emoji-icon, and egui-icons notices; these files and the
  harvested `OFL.txt`/`UFL.txt` sources are preserved with crate-relative paths and
  source hashes in `NOTICE`, including the Bitstream Vera reserved-name terms.
- **AOM Patent License 1.0** in `rav1e`’s `PATENTS` file requires reproduction in
  documentation or legal notices for binary and other non-source distributions.
  Its upstream file is CP1252; the generator records the source-byte hash and
  transcodes the text to UTF-8 without newline conversion.
- **CC BY-SA 3.0** Lensfun data requires attribution and share-alike compliance;
  its license, changes, and source are included in `NOTICE`.
- Native libraries and build-time code embedding need human review even when their
  license expression is accepted.

Every release package and enabled installer must include or install the root
`LICENSE` and `NOTICE`:

- cargo-dist Unix archives contain them at the archive’s top-level directory;
  cargo-dist Windows zip archives contain them at the zip root.
- Source and npm archives contain them at their single package root (`package/` for
  npm). The published SRPM's embedded source tarball is checked the same way.
  Checksum sidecars are integrity metadata for those archives, not standalone
  software packages.
- macOS application resources contain them under `Contents/Resources` before signing.
- RPM installs them under `/usr/share/licenses/lumenark/`; the SRPM staging tree
  also has a root pair, and the Fedora release job extracts the source package and
  verifies its embedded tarball with `--single-root`.
- Homebrew installs `NOTICE` explicitly in pkgshare and retains the existing license
  handling. Shell and PowerShell installers copy both files from the downloaded
  archive into `share/doc/lumenark` under the installation prefix.

`dist plan` checks archive inclusion. `packaging/customize_installers.py` applies
exact, pinned cargo-dist 0.34.0 template edits and verifies every global archive;
`--check` performs the verification without writing and rejects incomplete, mixed,
or duplicate customized blocks. After extracting or installing a package, run the
checker against the exact directory, or against an archive with its exact member
prefix:

```bash
python3 packaging/check_package_notices.py /path/to/package-or-prefix
python3 packaging/check_package_notices.py /path/to/archive.tar.xz --prefix package-root
python3 packaging/check_package_notices.py /path/to/windows.zip
python3 packaging/check_package_notices.py /path/to/source.tar.gz --single-root
```

The checker compares packaged files byte-for-byte with the reviewed repository
copies. It rejects non-canonical or aliased member paths, duplicate members, and
non-regular required files. It does not recursively accept a nested pair as a
substitute for the required location, and each application archive is checked
independently.

## Licensing Notes

Items marked **⚠️** require license review before inclusion:

- **RAW decoders:** LibRaw, `rawloader`, `rawler`, and `quickraw` are under the LGPL.
  An earlier version of this file listed `rawloader` as MIT/Apache-2.0, which was wrong.
  They are not used (ADR-016).
- **libgphoto2**: LGPLv2.1. Loaded while the app runs if the user has installed it, and
  not part of any download (ADR-030). Used only for tethered capture. Importing uses
  `mtp-rs`.
- **libheif**: LGPLv3. Loaded while the app runs if the user has installed it, and not part of
  any download (ADR-040). Used only for HEIC photos on Linux.
- **HEVC**: The format inside HEIC files is covered by patents, whatever the license of a decoder.
  The app contains no decoder for it, and none may be added (ADR-040).
- **lcms2**: MIT licensed — fully compatible with Apache-2.0.
- **lensfun**: The library is under the LGPLv3 and not used. The database is under
  CC BY-SA 3.0. It is a separate work in `assets/lensfun/` with its license and a notice,
  so the license does not extend to the code (ADR-021). User-imported XML profiles are
  separate user data, not bundled or automatically downloaded components; their terms
  remain with their providers, and users must ensure that their intended use is allowed.
- **Slint**: GPLv3/commercial dual license — **incompatible** with Apache-2.0.
  Was evaluated and rejected during UI framework selection.

## Dependency Policy

1. Every third-party library and other component bundled or automatically
   downloaded by Lumenark (including AI model weights, fonts, and data assets)
   MUST allow works created, edited, or exported with it to be used and sold
   commercially. Licenses that prohibit or restrict commercial use of the
   resulting works are prohibited. This requirement concerns user output, not
   commercial redistribution of the software or component itself.
2. Prefer pure-Rust crates with Apache-2.0-compatible licenses
   (MIT, Apache-2.0, BSD-*, CC0, Zlib).
3. C/C++ dependencies must be behind a safe wrapper crate, dynamically linked,
   and documented here.
4. All direct dependencies and bundled components must be listed in this file with
   their license. The generated root `NOTICE` is the complete locked runtime
   inventory. License reviews for new components must also record the authoritative
   source, commercial-output permission, software distribution terms, and other
   distribution obligations.
5. New dependencies require a PR that updates this file and regenerates `NOTICE`.
6. Copyleft licenses (GPL, AGPL) are not accepted. LGPL is accepted only for
   dynamically-linked C libraries with no pure-Rust alternative. Other source or
   share-alike obligations, including MPL-2.0, require explicit review rather than
   being treated as permissive-only terms.

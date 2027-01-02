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
| Fonts of the system | `egui_system_font_provider` | MIT OR Apache-2.0 | Finds fonts for scripts such as Chinese in the language that the user chose. `eframe` uses it too, but only with the language of the system. Update it together with `egui` |
| Font for a chosen language | `fontique` | Apache-2.0 OR MIT | Finds the font of the system for Chinese, Japanese, or Korean if the user chose one of them, because the general fonts of Linux can have the shapes of another language. `egui_system_font_provider` uses it too, so use the same version |
| Dockable panels | `egui_dock` (`serde`) | MIT | Panel layout system. The feature stores the layout |
| Windows with a high dynamic range | `egui-wgpu` with changes, in `vendor/egui-wgpu/` | MIT OR Apache-2.0 | A copy, because `egui` only has windows with 8 bits (ADR-037). Update it together with `egui` |
| Files dropped from other programs on Wayland | `smithay-clipboard` with changes, in `vendor/smithay-clipboard/`; `wayland-client`, `wayland-server` (tests only) | MIT | A copy, because the original ignores files (ADR-067). Already used by `egui`, update it together |
| Dynamic range of screens on Wayland | `wayland-client`, `wayland-protocols` | MIT | Already used by `winit`. Pure Rust |
| Native file dialogs | `rfd` | MIT | Async, cross-platform |
| Map widget | `walkers` 0.68 | MIT | Slippy map for the photo info, with OpenStreetMap tiles. Brings its own `reqwest` 0.13 and HTTP cache (`http-cache-reqwest`). Tile cache on disk; attribution on the map |

## Image Processing & Rendering

| Need | Crate | License | Notes |
|---|---|---|---|
| GPU compute / rendering | `wgpu` | MIT OR Apache-2.0 | Core of the image pipeline. Backends: Vulkan (NVIDIA/AMD/Intel/Linux), Metal (Apple Silicon/macOS), DirectX 12 (Windows), OpenGL ES (fallback). See `openspec/specs/gpu-compute/spec.md` |
| Shader parameters | `bytemuck` | Zlib OR Apache-2.0 OR MIT | Typed data to GPU buffers |
| Waiting for GPU setup | `pollster` | Apache-2.0 OR MIT | Runs `wgpu` async calls without a runtime |
| Image types & basic ops | `image` | MIT OR Apache-2.0 | Decode/encode JPEG, PNG, TIFF, AVIF, etc. WebP is not included; it uses the system libraries below (ADR-048) |
| AVIF encoding (via `image`) | `ravif` + `rav1e` + `avif-serialize` | BSD-3-Clause / BSD-2-Clause / BSD-3-Clause | Pure-Rust AVIF encoder. Pulled in by the `avif` feature of `image`. 8-bit encode only. Lumenark adds the ICC profile, and uses `rav1e` with `avif-serialize` (BSD-3-Clause) directly for 10 bits and HDR (ADR-037) |
| 16-bit floating point | `half` | MIT OR Apache-2.0 | Pixels of photos (ADR-018). Also used by `wgpu` |
| RAW decoding | `flashraw` (`jpegxl`, `rayon`, `simd`) | MIT OR Apache-2.0 | Decodes and develops RAW files. Pure Rust (ADR-016). `jpegxl` adds `jxl-oxide` (MIT OR Apache-2.0) for newer Apple ProRAW files |
| AVIF decoding | libheif, loaded with `libloading` | LGPLv3 (libheif) ⚠️, ISC (`libloading`) | Not linked and not shipped. Users install it, with an AV1 decoder (ADR-048). Replaces the previous bundled `rav1d` decoder |
| HEIC decoding on Linux | libheif 1.13 or newer, loaded with `libloading` | LGPLv3 (libheif) ⚠️, ISC (`libloading`) | Not linked and not shipped. Users install it, with a decoder for HEVC (ADR-048) |
| HEIC decoding on macOS and Windows | `objc2-image-io`, `objc2-core-foundation`; `windows` | Zlib OR Apache-2.0 OR MIT; MIT OR Apache-2.0 | Decoders of the system: ImageIO, and the Windows Imaging Component. Same versions as in `wgpu` |
| ICC profiles | `moxcms` | BSD-3-Clause OR Apache-2.0 | Color management in pure Rust (ADR-019). Also used by `image` |
| TIFF export | `tiff` (no features) | MIT | `image` cannot write EXIF data to TIFF files |
| CMYK JPEG export | `jpeg-encoder` | (MIT OR Apache-2.0) AND IJG | `image` cannot write CMYK. Pure Rust. This software is based in part on the work of the Independent JPEG Group, see `NOTICE` |
| WebP opening and export | libwebp + libwebpmux, loaded with `libloading` | BSD-3-Clause, ISC (`libloading`) | Not linked and not shipped. Users install them (ADR-048). Export is lossy or lossless, with ICC, EXIF, and XMP metadata |
| JPEG XL opening | libjxl, loaded with `libloading`; headers and metadata with `jxl-oxide` | BSD-3-Clause (libjxl), MIT OR Apache-2.0 (`jxl-oxide`), ISC (`libloading`) | Not linked and not shipped. Users install libjxl (ADR-048). `jxl-oxide` reads headers and metadata only, never pixels. Apple ProRAW keeps its own JPEG XL path inside `flashraw` |
| Lens database | Data of Lensfun in `assets/lensfun/` | CC BY-SA 3.0 | Distortion, color fringes, vignetting. The library (LGPL) is not used (ADR-021) |
| Reading the lens database, and compressing files in backups and large masks in edits (`flate2`) | `roxmltree`, `flate2` | MIT OR Apache-2.0 | XML and gzip, pure Rust. Already used by other dependencies |
| Font rasterization (watermarks) | `ab_glyph` | Apache-2.0 | Pure-Rust glyph rasterization for text watermarks on export |
| Watermark font | Roboto Regular in `assets/fonts/` | Apache-2.0 | Bundled via `include_bytes!` so rendering is identical on every platform. (c) Google; see `assets/fonts/LICENSE-Roboto.txt` |

## Data & Storage

| Need | Crate | License | Notes |
|---|---|---|---|
| Catalog database | `rusqlite` (bundled) | MIT | SQLite — self-contained catalog file |
| Serialization | `serde` + `serde_json` | MIT OR Apache-2.0 | Edit graphs, settings, presets |
| XMP sidecars | `roxmltree` + custom | MIT OR Apache-2.0 | Finds properties. Only their text is replaced, so content of other applications stays |
| EXIF | `kamadak-exif` | BSD-2-Clause | Reads the capture time. Pure Rust |
| Content hashing | `blake3` | MIT OR Apache-2.0 | Fast file fingerprinting for duplicate detection and exact model-download verification |
| Temporary model path types | `tempfile` | MIT OR Apache-2.0 | Cleanup-disabled `NamedTempFile`/`TempPath` for health-check paths and diagnostics; staging chmod, creation, and persistence use descriptor-relative operations |
| Descriptor-relative staging (Unix) | `rustix` 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Safe `openat`/`fchmod`/`fstat`/`statat`, `renameat_with(NOREPLACE)`, and `unlinkat` wrappers for staging creation, persistence, temporary removal, and identity-checked directory cleanup; remaining pathname races are documented in the active change; no new unsafe code |
| OS trash/recycle bin | `trash` 5.4.2 | MIT | Moves files to the Linux/macOS/Windows trash behind the replaceable service `TrashMover` trait; never a permanent-delete fallback. Source: https://github.com/Byron/trash-rs and https://crates.io/crates/trash/5.4.2. Upstream is marked **unmaintained**; isolate and review/replace before release. MIT permits commercial use of user works and software redistribution, with no copyleft or output restriction |
| Content Credentials (C2PA) | `c2pa` 0.92.10 (`rust_native_crypto`, no default features) | MIT OR Apache-2.0 | Reads and checks the Content Credentials of a photo offline (ADR-065). No OpenSSL and no HTTP code, so a photo cannot make the app connect anywhere. Brings about 130 crates; `rsa` 0.9 inside it has a reviewed exception in `deny.toml` (RUSTSEC-2023-0071, checking only, never signing with RSA; ends when `c2pa` allows `rsa` 0.10). Only `lumenark-services/src/credentials.rs` uses it. The bundled trust lists in `assets/c2pa/` are CC BY 4.0 by the C2PA |
| Certificates for tests | `rcgen` 0.14 | MIT OR Apache-2.0 | Dev-dependency only: makes the test certificates that sign photos in the tests of Content Credentials |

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
| Printing on Windows (Print module) | `windows-sys` (`Win32_Graphics_Printing`, `Win32_Storage_Xps`) | MIT OR Apache-2.0 | GDI print API: `EnumPrintersW` for discovery, `CreateDCW`/`StartDocW`/`StretchDIBits` for submission. Same crate as above; features added for the Print module |
| Ejecting memory cards on Windows | `windows-sys` (`Win32_Storage_FileSystem`, `Win32_System_IO`, `Win32_System_Ioctl`) | MIT OR Apache-2.0 | Locks, dismounts, and ejects the volume of a card after an import. Same crate as above |
| AI model download staging on Windows | `windows-sys` (`Win32_Security`, `Win32_Security_Authorization`) | MIT OR Apache-2.0 | Creates the staging directory and the temporary file with an access list for the current user only, reads it back, and moves the finished file without replacing another one. Same crate as above; features added for AI model downloads |
| Ejecting memory cards on Linux | `zbus` 6.12; its features `p2p` and `service` in tests only | MIT | Asks UDisks by D-Bus to eject a card after an import. Already used by `zbus-secret-service-keyring-store`. Source: https://github.com/z-galaxy/zbus |
| Colors of screens on X11 | `x11rb` | MIT OR Apache-2.0 | ADR-035. Already used by `winit` |
| Pens of drawing tablets on Wayland | `wayland-client`, `wayland-protocols`, `smithay-client-toolkit`, `raw-window-handle`, `rustix`; `wayland-server` (tests only) | MIT, Apache-2.0, Zlib | ADR-043. All already used by `winit`. `wayland-server` (MIT) is used in tests only |
| Display P3 on macOS | `objc2`, `objc2-app-kit`, `objc2-core-graphics`, `objc2-foundation`, `objc2-quartz-core` | MIT, or Zlib OR Apache-2.0 OR MIT | ADR-035. Already used by `wgpu` and others |
| Async runtime | `tokio` | MIT | All async I/O |

## AI Integration

| Need | Crate | License | Notes |
|---|---|---|---|
| Local ONNX inference | `tract-onnx` 0.23.12 | MIT OR Apache-2.0 | Pure-Rust ONNX runtime. Source: https://github.com/sonos/tract. License does not restrict commercial use of user output |
| GPU backend for tract | `tract-wgpu` 0.23.12 | MIT OR Apache-2.0 | Alpha wgpu 31 backend for Vulkan/Metal/DX12, independent of the app's wgpu 30 renderer. Source: https://github.com/sonos/tract. License does not restrict commercial use of user output |
| Models that find people | MediaPipe BlazeFace (Full Range), Face Mesh V2, and Multiclass Segmentation in `assets/people/` | Apache-2.0 | 11.7 MB, built into the app (ADR-045). By Google, converted to ONNX. Sources, model cards, and hashes: `assets/people/README.md`. The license does not restrict commercial use of user output |
| Model that finds the sky | Own network in `assets/sky/` | Apache-2.0 | 1.6 MB, built into the app (ADR-050). Trained with photos of COCO 2017 that allow commercial use and changes, and its annotations (CC BY 4.0). Scripts and the selection of photos: `assets/sky/README.md`. Does not restrict commercial use of user output |
| Network that removes noise | Own network in `assets/denoise/` | Apache-2.0 | 2.2 MB, built into the app (ADR-057). Trained with photos of Open Images that are listed as CC BY 2.0. Scripts and the selection of photos: `assets/denoise/README.md`. Does not restrict commercial use of user output |
| Network that enlarges photos | Own network in `assets/enlarge/` | Apache-2.0 | 0.8 MB, built into the app (ADR-060). Trained with the same photos of Open Images as the network that removes noise, listed as CC BY 2.0. Script: `assets/enlarge/README.md`. Does not restrict commercial use of user output |
| Network that sharpens | Own network in `assets/sharpen/` | Apache-2.0 | 2.0 MB, built into the app (ADR-073). Trained with the same photos of Open Images as the network that removes noise, listed as CC BY 2.0. Script: `assets/sharpen/README.md`. Does not restrict commercial use of user output |
| ONNX test fixtures (dev only) | `prost` 0.14 | Apache-2.0 | Generates tiny identity and ×2 ONNX models in tests; no model weights. Source: https://github.com/tokio-rs/prost. License does not restrict commercial use of user output |
| HTTP client (hosted APIs and explicit model downloads) | `reqwest` | MIT OR Apache-2.0 | Mistral, Anthropic, OpenAI-compatible, Ollama (localhost), and curated user-initiated model downloads. Also for a Lumenark Hub, where it trusts the certificates of the system through `rustls-native-certs` 0.8 (Apache-2.0 OR ISC OR MIT, ADR-056). rustls-tls, no OpenSSL; chunked `Response::chunk` without the optional `stream` feature |
| TLS for a Lumenark Hub | `rustls` 0.23 (ring provider, like reqwest uses) and `rustls-native-certs` 0.8 | Apache-2.0 OR ISC OR MIT | The client of a Hub is built with a configuration of its own (ADR-070): it trusts the certificates of the system and the fingerprints that the user saved, and keeps the offered certificate for the dialog of the user. `rustls-native-certs` was already used transitively through reqwest |
| Offered certificate of a Hub | `x509-parser` 0.17 and `sha2` 0.10 | MIT OR Apache-2.0 | Subject, issuer, and validity of the certificate that a Hub offered, and its SHA-256 fingerprint, for the dialog in which the user trusts or declines it (ADR-070). Source: https://github.com/rfjakob/x509-parser (x509-parser), https://github.com/RustCrypto/hashes (sha2) |
| Certificates for tests (dev only) | `rcgen` 0.13 | MIT OR Apache-2.0 | Self-signed certificates and a test CA in the tests of the Hub client (ADR-070). Source: https://github.com/rustls/rcgen |
| Base64 encoding | `base64` | MIT OR Apache-2.0 | Image encoding for vision model requests; large masks in edits; MCP image/resource usage is listed below |
| Keychain of the system | `keyring-core` 1.1, with `apple-native-keyring-store` 1.0 (macOS), `windows-native-keyring-store` 1.1 (Windows), and `zbus-secret-service-keyring-store` 2.0 (Linux) | MIT OR Apache-2.0 | API keys of hosted AI providers (ADR-054), and the key for a Lumenark Hub (ADR-056). The parts of `keyring`, used directly to get `zbus` 6 instead of 5 on Linux. Source: https://github.com/open-source-cooperative/keyring-rs |
| Random keys | `getrandom` 0.4 | MIT OR Apache-2.0 | The key for a Lumenark Hub, from the generator of the operating system (ADR-056). Was already used by other crates |
| Async trait macros | `async-trait` | MIT OR Apache-2.0 | Provider trait objects |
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

## Localization

App-owned UI text uses Fluent catalogs, which are files except for English (ADR-066). All crates are pure Rust, and their licenses permit commercial use of works made with them. All seven packages newly added to `Cargo.lock` and all direct localization dependencies are recorded below, together with preexisting localization-related crates whose edges or licensing needed review. Preexisting shared infrastructure reached through the activated graph is not represented as newly reviewed here; the complete locked runtime inventory, notices, and attributions are in `NOTICE`.

| Need | Crate | License | Authoritative source and notes |
|---|---|---|---|
| Message formatting with the plural rules of the supplying catalog | `fluent-bundle` 0.16.0 | Apache-2.0 OR MIT | https://github.com/projectfluent/fluent-rs, actively maintained (commits through 2026). Each catalog is formatted with its own locale, so an English fallback message uses English plural rules. Packaged Apache-2.0 and MIT texts are in `NOTICE` |
| Catalog parsing and AST for validation | `fluent-syntax` 0.12.0 | Apache-2.0 OR MIT | https://github.com/projectfluent/fluent-rs. The kernel walks the AST to reject malformed syntax, duplicate or unknown message IDs, unsafe numeric literals, and named-argument mismatches. Packaged license texts are in `NOTICE` |
| Unicode BCP 47 language identifiers of catalogs and preferences | `unic-langid` 0.9.6 | MIT OR Apache-2.0 | https://github.com/zbraniecki/unic-locale. Small, stable API; upstream moves slowly (last release 2025-05). Packaged license texts are in `NOTICE` |
| Unicode 16.0.0 general-category data for untrusted catalog validation | `unicode-general-category` 1.1.0 | Apache-2.0 | https://github.com/yeslogic/unicode-general-category. `no_std`, with `UNICODE_VERSION = (16, 0, 0)`; already locked transitively through the UI text stack, now also a direct app dependency. Its packaged Apache-2.0 text is in `NOTICE` |

| Transitive or preexisting runtime crate | Authoritative source | License | Distribution review |
|---|---|---|---|
| `fluent-langneg` 0.13.1 | https://github.com/projectfluent/fluent-langneg-rs | Apache-2.0 OR MIT | Locale negotiation for `fluent-bundle`. Its published package omits license files; the exact canonical Apache-2.0 fallback is pinned in `packaging/notices.toml`. **Human review approved the exact pinned fallback on 2026-12-28** |
| `intl-memoizer` 0.5.3 | https://github.com/projectfluent/fluent-rs | Apache-2.0 OR MIT | Formatting memoization. Packaged Apache-2.0 and MIT texts are in `NOTICE` |
| `intl_pluralrules` 7.0.2 | https://github.com/zbraniecki/pluralrules | Apache-2.0 OR MIT | CLDR plural operands and rules. Its published package omits license files; the exact canonical Apache-2.0 fallback is pinned in `packaging/notices.toml`. **Human review approved the exact pinned fallback on 2026-12-28** |
| `memchr` 2.8.4 | https://github.com/BurntSushi/memchr | Unlicense OR MIT | Preexisting package reached by `fluent-syntax` for byte scanning. Its packaged `COPYING` and `LICENSE-MIT` texts are in `NOTICE` |
| `self_cell` 1.3.0 | https://github.com/Voultapher/self_cell | Apache-2.0 OR GPL-2.0-only | Already locked on `main` through `epaint` 0.38.1; `fluent-bundle` adds another user, not a new package or license text. **Human review approved the Apache-2.0 election on 2026-12-28**; GPL-2.0-only is not elected. `about.toml` records the Apache-2.0 priority, both upstream texts remain in `NOTICE`, and `deny.toml` contains no GPL exception |
| `rustc-hash` 2.1.5 | https://github.com/rust-lang/rustc-hash | Apache-2.0 OR MIT | Hashing used by Fluent. Packaged license texts are in `NOTICE` |
| `smallvec` 1.16.7 | https://github.com/smallvec/smallvec | MIT OR Apache-2.0 | Small-vector storage used by Fluent. Packaged license texts are in `NOTICE` |
| `type-map` 0.5.1 | https://github.com/kardeiz/type-map | MIT OR Apache-2.0 | Preexisting package reached by `intl-memoizer` for typed memoization storage. Packaged license texts are in `NOTICE` |
| `unic-langid-impl` 0.9.6 | https://github.com/zbraniecki/unic-locale | MIT OR Apache-2.0 | Implementation of the direct `unic-langid` dependency. Packaged license texts are in `NOTICE` |
| `tinystr` 0.8.5 | https://github.com/unicode-org/icu4x | Unicode-3.0 | Fixed-size ASCII subtags used by `unic-langid`; the Unicode data terms and packaged license are preserved as described in `licensing.md` and `NOTICE` |

OS language detection adds no packages. Linux reads the process locale directly. Windows uses the existing `windows-sys` dependency with `Win32_Globalization` for ordered UI languages and locale-name conversion. macOS uses the existing `objc2-foundation` dependency with `NSLocale` and `NSString` for `NSLocale.preferredLanguages`; their licenses and notices are recorded in the platform tables above and in `NOTICE`.

## Release Tooling

| Need | Tool | License | Notes |
|---|---|---|---|
| Third-party license inventory | `cargo-about` 0.9.3 | MIT OR Apache-2.0 | Pinned build/CI tool; not bundled in the application. Install with `cargo install cargo-about --version 0.9.3 --locked --features cli` |
| Dependency policy in CI (advisories, licenses, bans) | `cargo-deny` 0.22.3 | MIT OR Apache-2.0 | Pinned CI tool; not bundled in the application. Policy config: `deny.toml`; version pinned as `cargo-deny-version` in `Cargo.toml` |
| NOTICE generation and package checks | Python 3.11+ | PSF-2.0 | Build/release tooling only; uses the standard library, including `tomllib` |

## Logging, Errors & Utilities

| Need | Crate | License | Notes |
|---|---|---|---|
| Logging | `tracing` + `tracing-subscriber` | MIT | Structured, async-aware logging |
| Error handling (lib) | `thiserror` 1.0.69 and 2.0.21, with matching `thiserror-impl` versions | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror. Typed errors in libraries, and version 2.0.21 as a direct app dependency and through `fluent-syntax`; packaged license texts are in `NOTICE` |
| Directories | `directories` | MIT OR Apache-2.0 | Platform-correct config/cache paths |
| OS account display name | `whoami` 2.1.3 | Apache-2.0 OR BSL-1.0 OR MIT | std-only default for the local Collaboration name, trying username then real name. Also the name of the system in problem reports. Source: https://github.com/ardaku/whoami. Permissive software redistribution terms; no restriction on commercial use of user output |
| Offline place names | `reverse_geocoder` 4 | MIT OR Apache-2.0 | City-level reverse geocoding for the photo info, resolved locally; coordinates never leave the machine. Bundled dataset from GeoNames (CC-BY-4.0), credited in the About dialog. Source: https://github.com/gx0r/rrgeo |
| UUID | `uuid` | MIT OR Apache-2.0 | Image IDs, job IDs |
| Date/time | `chrono` | MIT OR Apache-2.0 | EXIF dates, catalog timestamps |
| Same file under another path | `same-file` | Unlicense OR MIT | Export protection, model-download identity checks, and MCP lock identities: detects links, hard-link aliases, and replacements on all platforms without unsafe code |
| Windows executable icon (build only) | `winresource` | MIT | Build dependency. Embeds `assets/icons/windows/lumenark.ico`; does nothing on other targets |
| Cancellation | `tokio-util` | MIT | CancellationToken for async ops |
| PDF writing (Print module) | `printpdf` 0.14 (`jpeg` feature only) | MIT AND BSD-3-Clause | Pure-Rust PDF writer. Page rasters are embedded as JPEG at their physical size. Default features disabled (avoids the html layout engine) |
| ICC profiles in PDF files | `lopdf` 0.48 | MIT | Pure Rust, and already a part of `printpdf`, which cannot store profiles of pictures. Update both together |
| IPP printing (Print module, Linux/macOS) | `ipp` 8 (`client` feature only) | MIT/Apache-2.0 | Pure-Rust IPP protocol client. Talks to the local CUPS server for printer discovery and job submission. No libcups linked. Blocking client uses `ureq` 3 (MIT OR Apache-2.0); default features disabled (avoids the async client and its reqwest 0.13) |

## Reviewed for planned features

The code does not use these. Their licenses fit, so a change that needs one can choose it. Move its row to a table above
when it is added.

| Need | Crate | License | Notes |
|---|---|---|---|
| Extra widgets | `egui_extras` | MIT OR Apache-2.0 | Tables, spinners, date picker |
| Local inference (pure Rust) | `candle` | MIT OR Apache-2.0 | Hugging Face's Rust ML framework. `tract` runs local models today |
| ONNX Runtime | `ort` | MIT (bindings) | Broader model zoo, C++ runtime ⚠️. `tract` runs local models today |
| CLI parsing | `clap` | MIT OR Apache-2.0 | For `lumenark-cli` |

## Licensing Notes

How licenses and attributions get into every download is described in [`licensing.md`](licensing.md).

Items marked **⚠️** require license review before inclusion:

- **RAW decoders:** LibRaw, `rawloader`, `rawler`, and `quickraw` are under the LGPL.
  An earlier version of this file listed `rawloader` as MIT/Apache-2.0, which was wrong.
  They are not used (ADR-016).
- **libgphoto2**: LGPLv2.1. Loaded while the app runs if the user has installed it, and
  not part of any download (ADR-030). Used only for tethered capture. Importing uses
  `mtp-rs`.
- **libheif**: LGPLv3. Loaded while the app runs if the user has installed it, and not part of
  any download (ADR-048). Used for HEIC photos on Linux and for AVIF photos.
- **libwebp / libwebpmux / libjxl**: BSD-3-Clause. Loaded while the app runs if the user has
  installed them, and not part of any download (ADR-048). Used for WebP and standalone JPEG XL
  photos. If they are missing, the app shows installation guidance instead of the photo.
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
- **option-ext**: MPL-2.0, coming in through `directories` → `dirs-sys`. Used unmodified;
  the copyleft is file-level and does not affect works made with it. Reviewed 2026-12;
  the reviewed exception is recorded in `deny.toml`.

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

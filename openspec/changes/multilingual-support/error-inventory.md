# Displayed-Error Inventory and Origin Classification

**Date:** 2026-12-29
**Branch:** `feat/multilingual-image-errors` (stacked on `feat/multilingual-service-errors-rest`, PR #314; originally created on `feat/multilingual-error-inventory`, PR #308)
**Base commit:** `3e1ae4964f72ac0617591ee898bd97f78420811fb82dbe9c42ea6e4e82405e28` (PR #314 tip; inventory originally based on `8298729c51a01d77128518828bb777be5eb5154b511a2c9b6afba788d3c2d84f`)
**Status:** Inventory complete; 63 ServiceError/CatalogError variants mapped through `service_error_message` (7 in PR #308 + 20 in the first 2026-12-29 service-error increment + 36 in the second 2026-12-29 increment under the UI-only filter, revised after two independent re-reviews); 7 ImageError variants mapped through the new `image_error_message` mapper and `ServiceError::Image` delegation in the 2026-12-29 image-error increment under the UI-only filter (Raw mapped in the mapper for the follow-up Merge PR but kept on raw fallback through ServiceError::Image); 11 MergeError variants mapped through the new `merge_error_message` mapper and `ServiceError::Merge` delegation in the 2026-12-29 merge-error increment under the UI-only filter; 12 CatalogError variants mapped through the new `catalog_error_message` mapper and `ServiceError::Catalog` delegation plus 4 CoreError variants through `CatalogError::Edits` and 2 CoreError variants through `ServiceError::Template` in the 2026-12-29 catalog-error increment under the UI-only filter (section 1.6.1); 1 PeopleError variant mapped through the new `people_error_message` mapper and `ServiceError::People` delegation in the 2026-12-29 people-error increment under the UI-only filter (section 1.9.1), which also independently re-verified the remaining wrapper exclusions `ServiceError::{Io, Xmp, Print, Chart}` with exact file:line evidence (section 1.7.2); catalog-recovery window `TaskError` routing through the `BackupErrorInfo` kind table (new `BackupOperation::Recovery` → `MessageId::RecoveryReason` kind select, `finish_repair` panic-only Err arm verified and left raw) in the 2026-12-29 recovery-error increment under the UI-only filter (section 3.4); full mapping row (tasks.md section 5) remains open for parent splitting.

## Purpose

This document inventories every displayed error across the workspace, classifies each by origin, and records which mappings are implemented in this increment versus deferred. It supports the OpenSpec row:

> *Inventory displayed errors; map structured errors to stable app messages and use localized generic wrappers with identified technical details for unstructured diagnostics* (tasks.md section 5)

## Origin classification scheme

Every displayed error is classified into exactly one of three origins:

| Origin | Code | Treatment |
|---|---|---|
| **Stable app/domain structure** | `S` | Map to an app-owned `MessageId` at the app boundary via stable Rust variant identity or a domain `key()` method. Never match English strings. |
| **Third-party/OS/plugin/user diagnostic** | `R` | Pass raw as a named `technical-details` argument to a localized generic wrapper. The wrapper is translated; the raw diagnostic is identified as technical details and never represented as translated. |
| **Persisted/contract data** | `P` | Must not be rewritten. Existing stored formats remain readable. If neutral descriptors are required, use an append-only migration/version with an upgrade path. |

A fourth code `M` marks a **mixed** origin: a structured outer variant carrying a raw `String` payload. The outer variant maps structurally; the payload stays raw technical details.

A fifth code `T` marks a **transparent wrapper**: the variant delegates its `Display` entirely to a wrapped error type owned by another crate, adding no app-owned prefix or context of its own. This requires `#[error(transparent)]` — variants using `#[error("{0}")]` or any format string with additional text are classified `M` (mixed), not `T`.

## 1. Error type definitions by crate

### 1.1 `lumenark-core`

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `CoreError::Serialization` | `error.rs:8` | M | Wraps `serde_json::Error` with app-owned "Serialization error: " prefix |
| `CoreError::UnsupportedEditVersion { found, supported }` | `error.rs:11` | S | Structured numeric fields |
| `CoreError::UnsupportedCaptureTimeVersion { found, supported }` | `error.rs:14` | S | Structured numeric fields |
| `CoreError::InvalidCaptureTimeDetails` | `error.rs:17` | M | Raw `String` payload |
| `CoreError::InvalidCustomMetadata` | `error.rs:20` | M | Raw `String` payload |
| `CoreError::InvalidComment` | `error.rs:23` | M | Raw `String` payload |
| `MissingCodec` | `codec.rs:297` | M | Structured `format`/`operation`/`kind` + raw `provider`/`hint` strings; has `MissingCodecKind::key()` |
| `MissingCodecKind` | `codec.rs:79` | S | All unit variants with stable `key()` |
| `CommentAuthorProblem` | `comment.rs:113` | S | Unit variants `Empty`/`TooLong`/`ControlCharacter`; no `key()` yet |
| `CodecDetail` | `codec.rs:114` | S/M | Descriptor enum with `key()`; `Missing{kind,hint}` and `Custom(String)` carry raw payloads |
| `MaskImage` `TryFrom` error | `mask_image.rs:67` | R | `&'static str` raw text channel |

### 1.2 `lumenark-image`

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `ImageError::Decode { path, source }` | `error.rs:9` | M | Wraps `image::ImageError` with app-owned path + "Failed to decode image at ..." prefix |
| `ImageError::Raw { path, message }` | `error.rs:16` | M | Structured path + raw message |
| `ImageError::Heif { path, source }` | `error.rs:19` | M | Wraps `lumenark_heif::HeifError` with app-owned path prefix |
| `ImageError::MissingCodec { path, source }` | `error.rs:26` | S | Structured; exposes `missing_codec()` |
| `ImageError::Codec { path, format, operation, message }` | `error.rs:33` | M | Structured fields + raw message |
| `ImageError::Encode { path, source }` | `error.rs:41` | M | Wraps `image::ImageError` with app-owned path prefix |
| `ImageError::EncodeMemory { source }` | `error.rs:48` | M | Wraps `image::ImageError` with app-owned prefix |
| `ImageError::Video(PathBuf)` | `error.rs:54` | S | Typed path payload |
| `ImageError::UnsupportedFormat` | `error.rs:57` | M | Raw `String` payload |
| `ImageError::CmykFormat(ImageFormat)` | `error.rs:60` | S | Typed enum payload |
| `ImageError::HdrFormat` | `error.rs:63` | S | Unit variant |
| `ImageError::UnsupportedEdit` | `error.rs:66` | M | Raw `String` payload |
| `ImageError::Profile { path, message }` | `error.rs:69` | M | Structured path + raw message |
| `ImageError::LensDatabase` | `error.rs:72` | M | Raw `String` payload |
| `ImageError::LensCorrection` | `error.rs:75` | S | Unit variant |
| `ImageError::Watermark` | `error.rs:78` | M | Raw `String` payload |
| `ImageError::Effect { name, message }` | `error.rs:81` | M | Raw name + raw message |
| `ImageError::LookFile { name, message }` | `error.rs:84` | M | Raw name + raw message |
| `ImageError::UnrenderableRepair { index }` | `error.rs:87` | S | Structured numeric field |
| `ImageError::Gpu` | `error.rs:90` | M | Raw `String` payload |
| `ImageError::Io` | `error.rs:93` | M | Wraps `std::io::Error` (OS) with app-owned prefix |
| `ImageError::InvalidDimensions { width, height }` | `error.rs:96` | S | Structured numeric fields |
| `MergeError` (all variants) | `merge.rs:37` | S/M | Typed payloads (PathBuf, usize, nested errors); `Write(TiffError)` adds app-owned prefix (M); no raw String variants |
| `ChartProblem` | `color_chart.rs:257` | S | Unit variants `NotFound`/`TooBright`/`TooDark`/`Unusable`; mapped in app via `chart_problem_key` |
| `FfiError` (jxl/webp) | `jxl/ffi.rs:61`, `webp/ffi.rs:55` | R | Private; `Missing(&'static str)` and `Failure(String)` |
| `GreyProblem` | `grey.rs:16` | S | Unit variants `TooDark`/`TooBright`; Result-type, not Error |

### 1.2.1 ImageError mapping status (2026-12-29 image-error increment, UI-only filter)

Seven ImageError variants are mapped live through the new `image_error_message` mapper (app.rs) and the `ServiceError::Image` delegation arm in `mixed_service_error_message`. An eighth variant (`Raw`) has its mapper arm implemented now for the follow-up Merge PR but is guarded to the raw fallback through `ServiceError::Image` today. Every live-mapped variant has a verified mapper-routed UI display path recorded below. Mixed variants keep raw payloads as identified `technical-details`. The mapper uses stable Rust variant identity; English strings are never matched.

**Included variants (7 live-mapped through ServiceError::Image + 1 mapper-ready for the Merge PR):**

| Variant | Origin | App UI display path (file:line) | Notes |
|---|---|---|---|
| `Decode { path, source }` | M | `develop/camera_jpeg.rs:142-147` via `task_error_message` | Mixed: structured `path` + raw `source` as `technical-details` |
| `Heif { path, source }` | M | `develop/camera_jpeg.rs:142-147` via `task_error_message` | Mixed: structured `path` + raw `source` as `technical-details` |
| `Codec { path, format, operation, message }` | M | `develop/camera_jpeg.rs:142-147` via `task_error_message` | Mixed: structured `path`/`format`/`operation` + raw `message` as `technical-details` |
| `UnsupportedFormat(String)` | M | `develop/camera_jpeg.rs:142-147` via `task_error_message`; `library/pairs.rs:154` via `show_service_error` | Raw extension value as named `format` argument |
| `LensCorrection` (unit) | S | `app/opening.rs:239,297` via `show_service_error`; multiple Develop mapper-routed sites | Unit variant; the special fixed-ID `thumbnail_textures.rs:200` path is untouched |
| `Io(io::Error)` | M | `develop/camera_jpeg.rs:142-147` via `task_error_message`; verified Merge first-phase path | Raw OS diagnostic as `technical-details` |
| `InvalidDimensions { width, height }` | S | `develop/editor.rs:195,365,368`; `develop/loupe.rs:113`; `develop/camera_jpeg.rs:174` | Numeric args pre-formatted in Rust as `width`/`height` |
| `Raw { path, message }` | M | Verified only through `MergeError::Image` first-phase at `library/merge_window.rs:213` (services `develop/photo_merge.rs` first phase; `image/raw.rs:412-416`) | Mapper arm implemented now for the follow-up Merge PR; `ServiceError::Image` does NOT display Raw directly today — the delegation guards Raw to the raw fallback until the Merge delegation arrives |

**Excluded variants (keep raw fallback, byte-identical Display/log):**

| Variant | Origin | Reason excluded |
|---|---|---|
| `MissingCodec { path, source }` | S | Dedicated codec guidance already exists in `localization/codec.rs` (`missing_codec_hint`); do not duplicate |
| `Encode { path, source }` | M | No mapper-routed UI display path (fixed-ID/legacy/raw) |
| `EncodeMemory { source }` | M | No mapper-routed UI display path (fixed-ID/legacy/raw) |
| `Video(PathBuf)` | S | Fixed-ID wrapper path (`ErrorVideoPlay`); not mapper-routed |
| `CmykFormat(ImageFormat)` | S | No mapper-routed UI display path |
| `HdrFormat` | S | No mapper-routed UI display path |
| `UnsupportedEdit(String)` | M | No mapper-routed UI display path |
| `Profile { path, message }` | M | No mapper-routed UI display path |
| `LensDatabase(String)` | M | No mapper-routed UI display path |
| `Watermark(String)` | M | No mapper-routed UI display path |
| `Effect { name, message }` | M | No mapper-routed UI display path |
| `LookFile { name, message }` (ImageError version) | M | No mapper-routed UI display path (distinct from `ServiceError::LookFile` which is mapped) |
| `UnrenderableRepair { index }` | S | No mapper-routed UI display path |
| `Gpu(String)` | M | Log-only diagnostic; no mapper-routed UI display path |

Tests in `app.rs` (`image_errors_map_to_stable_messages_through_service_image`, `image_raw_keeps_raw_fallback_through_service_image`, `excluded_image_errors_keep_raw_fallback`, `image_errors_keep_owned_args_for_rerender`) prove exact previous English, raw args, operation/log identity, raw fallback, MissingCodec deduplication, and the Raw/Merge documentation limitation.

### 1.2.2 MergeError mapping status (2026-12-29 merge-error increment, UI-only filter)

Twelve MergeError variants are included through the new `merge_error_message` mapper (app.rs) and the `ServiceError::Merge` delegation arm in `mixed_service_error_message`: eleven map to new MergeError messages and `Image(ImageError)` delegates to `image_error_message` (section 1.2.1), so `Raw` and `Io` render localized through the verified Merge first-phase path with byte-identical Display. Every MergeError variant except `Cancelled` is mapper-routed at `library/merge_window.rs:213` via `show_task_error(MessageId::ErrorMerge, …)` → `task_error_message` → `service_error_message`. File-name payloads pass the file name only, with the same `file_name` fallback as the previous Display (`merge.rs:101-103`), so the output stays byte-identical. Mixed variants keep raw payloads as identified `technical-details`. The mapper uses stable Rust variant identity; English strings are never matched.

**Included variants (11 mapped to new messages + 1 delegating to image_error_message):**

| Variant | Origin | App UI display path (file:line) | Notes |
|---|---|---|---|
| `Count(usize)` | S | `library/merge_window.rs:213` via `show_task_error` | Numeric arg pre-formatted in Rust as `count` |
| `NotRaw(PathBuf)` | S | `library/merge_window.rs:213` via `show_task_error` | File name only (`merge.rs:101-103`) as named `name` argument |
| `OtherCamera(PathBuf)` | S | `library/merge_window.rs:213` via `show_task_error` | File name only as `name` |
| `OtherSize(PathBuf)` | S | `library/merge_window.rs:213` via `show_task_error` | File name only as `name` |
| `UnknownExposure(PathBuf)` | S | `library/merge_window.rs:213` via `show_task_error` | File name only as `name` |
| `OtherScene(PathBuf)` | S | `library/merge_window.rs:213` via `show_task_error` | File name only as `name` |
| `SameExposure` (unit) | S | `library/merge_window.rs:213` via `show_task_error` | Unit variant |
| `OtherFocalLength(PathBuf)` | S | `library/merge_window.rs:213` via `show_task_error` | File name only as `name` |
| `NoOverlap(PathBuf)` | S | `library/merge_window.rs:213` via `show_task_error` | File name only as `name` |
| `Moved` (unit) | S | `library/merge_window.rs:213` via `show_task_error` | Unit variant |
| `Write(TiffError)` | M | `library/merge_window.rs:213` via `show_task_error` | Raw TiffError diagnostic as `technical-details` |
| `Image(ImageError)` | T | `library/merge_window.rs:213` via `show_task_error` | Delegates to `image_error_message`; `Raw{path,message}` and `Io(io::Error)` arrive unflattened in the first merge phase (services `develop/photo_merge.rs` first phase; `image/raw.rs:412-416`) and render localized with byte-identical Display; second-phase decode errors are flattened into `MergedNotAdded` (mapped in PR #314) |

**Excluded variants (keep raw fallback, byte-identical Display/log):**

| Variant | Origin | Reason excluded |
|---|---|---|
| `Cancelled` | S | The app guard at `library/merge_window.rs:210-212` discards the error when the same progress object is cancelled (`progress.is_cancelled()`) and shows `StatusMergingStopped` instead, so the mapper-routed display at `:213` never receives it |

Tests in `app.rs` (`merge_errors_map_to_stable_messages_through_service_merge`, `excluded_merge_errors_keep_raw_fallback`, `merge_errors_keep_owned_args_for_rerender`) prove exact previous English, file-name/raw args, operation/log identity, the Cancelled raw fallback, and the Raw/Io Merge-delegation display. The deferred test `deferred_service_error_wrappers_keep_raw_fallback` intentionally dropped its `Merge(SameExposure)` case, which is now covered by the exact-English merge test.

### 1.3 `lumenark-ai`

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `AiError::NotConfigured` | `lib.rs:566` | M | Raw `String` payload |
| `AiError::Configuration` | `lib.rs:569` | M | Wraps `AiConfigError` via `#[error("{0}")]` (not transparent) |
| `AiError::Keychain` | `lib.rs:572` | M | Wraps `AiKeychainError` via `#[error("{0}")]` (not transparent) |
| `AiError::Operation` | `lib.rs:575` | M | Wraps `AiOperationError` via `#[error("{0}")]` (not transparent); inner has `key()` |
| `AiError::UnsupportedCapability` | `lib.rs:577` | M | Raw provider `String` + typed `AiCapability` |
| `AiError::Provider` | `lib.rs:580` | M | Raw `String` payload |
| `AiError::NoKeywords` | `lib.rs:584` | S | Unit variant |
| `AiError::NoPhoto` | `lib.rs:587` | S | Unit variant |
| `AiError::Unusable` | `lib.rs:590` | M | Raw `String` payload |
| `AiError::Cancelled` | `lib.rs:592` | S | Unit variant |
| `AiError::HealthCheck` | `lib.rs:594` | M | Raw `String` payload |
| `AiError::NoProvider` | `lib.rs:596` | S | Typed `AiCapability` payload |
| `AiConfigError` (9 unit + 2 raw) | `lib.rs:305` | S/M | Unit variants are stable identities; `InvalidEndpoint(String)` and `ProviderNotSetUp(String)` are raw |
| `AiKeychainError` | `lib.rs:331` | S/M | `Missing`/`LockedOrUnavailable`/`NotWorking` unit; `Other(String)` raw |
| `AiOperationError` | `lib.rs:345` | S/M | Has `key()`; all variants have stable keys; fields are raw Strings |
| `ProviderHealthDisplay` | `lib.rs:206` | S/M | Descriptor with `key()`; `Raw(String)` variant is raw |
| `ModelDownloadError` | `model_download.rs:210` | S/M | Mixed: structured numeric/path variants, raw String variants, contextual Io/CleanupFailed wrappers (M, not T) |

### 1.4 `lumenark-hub`

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `HubError::Address(AddressProblem)` | `error.rs:156` | S | Nested descriptor with `key()` |
| `HubError::Connection { problem, may_have_arrived }` | `error.rs:159` | S | Nested `ConnectionProblem` with `key()` |
| `HubError::NotAHub` | `error.rs:166` | M | Raw `String` (server address) |
| `HubError::HubIsNewer` | `error.rs:168` | M | Raw `String` (version) |
| `HubError::HubIsOlder` | `error.rs:170` | M | Raw `String` (version) |
| `HubError::KeyRefused` | `error.rs:173` | S | Unit variant |
| `HubError::AlreadySetUp` | `error.rs:175` | S | Unit variant |
| `HubError::InvalidCode` | `error.rs:177` | S | Unit variant |
| `HubError::NotAllowed` | `error.rs:180` | S | Unit variant |
| `HubError::NeedsHttps` | `error.rs:182` | S | Unit variant |
| `HubError::Busy(Duration)` | `error.rs:184` | S | Typed `Duration` payload |
| `HubError::NotFound` | `error.rs:187` | S | Unit variant |
| `HubError::AccessEnded` | `error.rs:190` | S | Unit variant |
| `HubError::NotReady` | `error.rs:193` | S | Unit variant |
| `HubError::TooLarge` | `error.rs:195` | S | Unit variant |
| `HubError::Refused` | `error.rs:198` | M | Raw `String` diagnostic from Hub with app-owned "The Hub could not do this: " prefix |
| `HubError::Hub` | `error.rs:201` | M | Raw `String` diagnostic from Hub with app-owned "The Hub has a problem: " prefix |
| `HubError::Local` | `error.rs:204` | R | Raw `String` local diagnostic; Display is the raw string only (no app-owned prefix) |
| `AddressProblem` | `error.rs:10` | S/M | Has `key()`; `Invalid(String)` and `HasExtra(String)` carry raw payloads |
| `ConnectionProblem` | `error.rs:83` | S/M | Has `key()`; all variants carry raw `server` Strings; `Raw(String)` is raw |

**All `HubError` variants are already mapped** in `settings/hub_settings.rs:190` via `hub_error_message()`.

### 1.5 `lumenark-plugin`

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `PluginError::NotAPlugin` | `error.rs:42` | S | Unit variant |
| `PluginError::Manifest` | `error.rs:45` | M | Raw `String` payload |
| `PluginError::TooNew` | `error.rs:48` | S | Unit variant |
| `PluginError::Access` | `error.rs:51` | M | Raw `String` payload |
| `PluginError::Incomplete` | `error.rs:54` | M | Raw `String` payload |
| `PluginError::Damaged` | `error.rs:57` | M | Raw `String` payload |
| `PluginError::TooSlow` | `error.rs:60` | S | Unit variant |
| `PluginError::Stopped` | `error.rs:63` | M | Raw `String` payload |
| `PluginErrorKind` | `error.rs:12` | S | All unit variants with stable `key()`; `PluginError::kind()` maps to it |

**All `PluginError` variants are already mapped** in `plugin_window.rs` via `plugin_error_message()`.

### 1.6 `lumenark-catalog`

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `CatalogError::Database` | `error.rs:8` | M | Wraps `rusqlite::Error` with app-owned prefix |
| `CatalogError::NotFound` | `error.rs:14` | M | Raw `String` (path) |
| `CatalogError::ImageNotFound` | `error.rs:17` | M | Raw `String` (image ID) |
| `CatalogError::AlreadyExists` | `error.rs:20` | M | Raw `String` |
| `CatalogError::UnsupportedVersion { found, supported }` | `error.rs:23` | S | Structured numeric fields |
| `CatalogError::NameExists` | `error.rs:26` | M | Raw `String` (name) |
| `CatalogError::EntryNotFound` | `error.rs:29` | S | Unit variant |
| `CatalogError::InsideItself` | `error.rs:32` | S | Unit variant |
| `CatalogError::SmartFolder` | `error.rs:35` | S | Unit variant |
| `CatalogError::ProjectNesting` | `error.rs:38` | S | Unit variant |
| `CatalogError::Rule` | `error.rs:41` | M | Wraps `serde_json::Error` with app-owned prefix |
| `CatalogError::InvalidKeyword` | `error.rs:44` | S | Unit variant |
| `CatalogError::Damaged` | `error.rs:47` | M | Raw `String` payload |
| `CatalogError::EditedElsewhere` | `error.rs:50` | S | Unit variant; already mapped |
| `CatalogError::NoOriginal` | `error.rs:53` | S | Unit variant; already mapped |
| `CatalogError::NotAllowed` | `error.rs:56` | S | Unit variant; already mapped |
| `CatalogError::InUse` | `error.rs:59` | S | Unit variant |
| `CatalogError::Io` | `error.rs:62` | M | Wraps `std::io::Error` (OS) with app-owned prefix |
| `CatalogError::Audit` | `error.rs:65` | M | Raw `String` payload |
| `CatalogError::CustomFieldNotFound` | `error.rs:68` | M | Raw `String` (field ID); already mapped |
| `CatalogError::CustomFieldInUse` | `error.rs:71` | M | Raw `String` (field ID); already mapped |
| `CatalogError::CustomTemplateNotFound` | `error.rs:74` | M | Raw `String` (template ID); already mapped |
| `CatalogError::CustomMetadataNameExists` | `error.rs:77` | M | Raw `String` (name); already mapped |
| `CatalogError::InvalidCustomMetadata` | `error.rs:80` | M | Raw `String` payload; already mapped |
| `CatalogError::InvalidComment` | `error.rs:83` | M | Raw `String` payload |
| `CatalogError::Edits` | `error.rs:11` | M | Wraps `CoreError` with app-owned prefix |

### 1.6.1 CatalogError/CoreError mapping status (2026-12-29 catalog-error increment, UI-only filter)

Twelve CatalogError variants are mapped live through the new `catalog_error_message` mapper (app.rs) and the `ServiceError::Catalog` delegation arm in `mixed_service_error_message`, plus four CoreError variants through `CatalogError::Edits(CoreError)` (via `core_error_edits_message`) and two CoreError variants through `ServiceError::Template(CoreError)` (via `core_error_template_message`). Every live-mapped variant has a verified mapper-routed UI display path recorded below. The four already-mapped arms (`EditedElsewhere`, `NoOriginal`, `NotAllowed`, `ImageNotFound`) stay untouched before the new delegation arm in `service_error_message`. The five custom-metadata variants stay owned by `custom_metadata_error_message` and are not rewired. Mixed variants keep raw payloads as identified `technical-details`. The CoreError wrapper messages bake in the wrapper prefix ("Cannot read or write edits: " for `CatalogError::Edits`, "The template cannot be used: " for `ServiceError::Template`), mirroring the PR #305 plugin pattern, so the output stays byte-identical to the previous Display. The mapper uses stable Rust variant identity; English strings are never matched.

**Included CatalogError variants (12 mapped through ServiceError::Catalog delegation):**

| Variant | Origin | App UI display path (file:line) | Notes |
|---|---|---|---|
| `Database(rusqlite::Error)` | M | `library/view.rs:446,547`; `app/opening.rs:239,297`; `import.rs:225-227`; `library/sidecar_writer.rs:244,267,279,419,450`; `library/merge_window.rs:213`; `library/shared_projects/window.rs:380,403,844`; `export/publishing.rs:260` (mapper-routed sites that can receive any CatalogError variant) | Raw rusqlite diagnostic as `technical-details`; cannot be constructed in app tests (rusqlite is not an app dependency and no new dependencies are allowed), so the message composition is verified directly — the same established pattern as the `ServiceError::Camera(mtp_rs::Error)` arm |
| `NotFound(String)` | M | `import.rs:225-227`; `import/history.rs:317-323`; `library/description_editor.rs:539`; `library/missing_files.rs:163,223`; `library/sidecar_writer.rs:244,267,279,419,450,508`; `library/similar_photos.rs:108`; `library/merge_window.rs:213`; `library/shared_projects/window.rs:380,403,844`; `export/publishing.rs:260`; `export/run.rs:545` | Raw path value as named `path` argument |
| `UnsupportedVersion { found, supported }` | S | Catalog-open routes: `import.rs:225-227`; `import/history.rs:317-323`; `library/description_editor.rs:539`; `library/missing_files.rs:163,223`; `library/merge_window.rs:213`; `library/shared_projects/window.rs:380,403,844`; `export/publishing.rs:260`; `export/run.rs:545` | Numeric args pre-formatted in Rust as `found`/`supported` |
| `NameExists(String)` | M | `library/view.rs:547` | Raw name value as named `name` argument |
| `EntryNotFound` (unit) | S | `library/view.rs:446,547`; `library/merge_window.rs:213` | Unit variant |
| `InsideItself` (unit) | S | `library/view.rs:446,547` | Unit variant |
| `SmartFolder` (unit) | S | `library/view.rs:446,547`; `library/merge_window.rs:213` | Unit variant |
| `ProjectNesting` (unit) | S | `library/view.rs:446,547` | Unit variant |
| `Rule(serde_json::Error)` | M | `library/view.rs:446,547`; `app/opening.rs:239,297`; `library/shared_projects/window.rs:403`; `export/publishing.rs:260` | Raw serde_json diagnostic as `technical-details` |
| `InvalidKeyword` (unit) | S | `library/view.rs:446,547` | Unit variant |
| `Damaged(String)` | M | `library/shared_projects/window.rs:403`; `export/publishing.rs:260` | Raw string payload as `technical-details` |
| `InvalidComment(String)` | M | `app/opening.rs:239,297`; `library/pairs.rs:104,154`; `library/sidecar_writer.rs:450` | Raw string payload as `technical-details` |

**Included CoreError variants through `CatalogError::Edits(CoreError)` (4, wrapper prefix "Cannot read or write edits: " baked in):**

| Variant | Origin | App UI display path (file:line) | Notes |
|---|---|---|---|
| `Serialization(serde_json::Error)` | M | Catalog read/write paths: `app/opening.rs:239,297`; `develop/editor.rs:153-156,185`; `assistants.rs:154,159`; `develop/edit_presets.rs:159,222`; `develop/repair_search.rs:360`; `library/pairs.rs:58,104,154`; `library/sidecar_writer.rs:267,279,419,450`; `library/view.rs:446,547`; `library/missing_files.rs:163,223`; `library/shared_projects.rs:348`; `library/conflicts.rs:302`; `library/shared_projects/window.rs:380,403,844`; `library/removing.rs:58,100`; `library/similar_review.rs:785`; `library/merge_window.rs:213` | Raw serde_json diagnostic as `technical-details`; message: "Cannot read or write edits: Serialization error: { $technical-details }" |
| `UnsupportedEditVersion { found, supported }` | S | Same `CatalogError::Edits` mapper-routed app display paths as `Serialization` above (the variant arrives through the same wrapper at the same display sites; producers are catalog read sites `store.rs:246`, `history.rs:243`, `hub_values.rs:53` in lumenark-catalog) | Numeric args pre-formatted in Rust; message: "Cannot read or write edits: Edits use format version { $found }, but this app supports up to { $supported }" |
| `UnsupportedCaptureTimeVersion { found, supported }` | S | Same `CatalogError::Edits` mapper-routed app display paths as `Serialization` above (producers are capture-time write sites `store.rs:214-215,351-352`; `descriptions.rs:78-80,200-202`; `sidecars.rs:199-201`; `undo.rs:349-355` in lumenark-catalog) | Numeric args pre-formatted in Rust; message: "Cannot read or write edits: Capture-time details use version { $found }, but this app supports { $supported }" |
| `InvalidCaptureTimeDetails(String)` | M | Same `CatalogError::Edits` mapper-routed app display paths as `Serialization` above (same capture-time write producers as `UnsupportedCaptureTimeVersion`) | Raw string payload as `technical-details`; message: "Cannot read or write edits: Invalid capture-time details: { $technical-details }" |

**Included CoreError variants through `ServiceError::Template(CoreError)` (2, wrapper prefix "The template cannot be used: " baked in):**

| Variant | Origin | App UI display path (file:line) | Notes |
|---|---|---|---|
| `Serialization(serde_json::Error)` | M | `develop/layer_templates.rs:339` (DevelopErrorTemplateSave), `:429` and `:492` (DevelopErrorAddLayers) | Raw serde_json diagnostic as `technical-details`; message: "The template cannot be used: Serialization error: { $technical-details }" |
| `UnsupportedEditVersion { found, supported }` | S | Same `layer_templates.rs` sites (`:429`, `:492`) | Numeric args pre-formatted in Rust; message: "The template cannot be used: Edits use format version { $found }, but this app supports up to { $supported }" |

**Excluded CatalogError variants (keep raw fallback, byte-identical Display/log):**

| Variant | Origin | Reason excluded |
|---|---|---|
| `AlreadyExists(String)` | M | Fixed-ID `backup_window` bare open path only; no mapper-routed UI display path |
| `InUse` | S | Fixed-ID backup restore path only (`backup_window.rs:819-820`→`667-669`); no mapper-routed UI display path |
| `Io(io::Error)` | M | Fixed-ID/log-only paths; no mapper-routed UI display path |
| `Audit(String)` | M | MCP-only producers (`mcp/server.rs`); no desktop UI display path |
| `CustomFieldNotFound`, `CustomFieldInUse`, `CustomTemplateNotFound`, `CustomMetadataNameExists`, `InvalidCustomMetadata` | M | Stay owned by `custom_metadata_error_message` (app.rs); not rewired through the catalog delegation |
| `EditedElsewhere`, `NoOriginal`, `NotAllowed`, `ImageNotFound` | S | Already mapped before the delegation arm in `service_error_message`; untouched |

**Excluded CoreError values (keep raw fallback, byte-identical Display/log):**

| Variant | Origin | Reason excluded |
|---|---|---|
| `InvalidCustomMetadata(String)` as CoreError | M | Flattened into `CatalogError::InvalidCustomMetadata`/`ServiceError`/`XmpError` strings before display; never arrives as a CoreError value through a mapper-routed UI path |
| `InvalidComment(String)` as CoreError | M | Flattened into `CatalogError::InvalidComment`/`ServiceError`/`XmpError` strings before display; never arrives as a CoreError value through a mapper-routed UI path |
| `UnsupportedCaptureTimeVersion`, `InvalidCaptureTimeDetails` through `ServiceError::Template` | S/M | No mapper-routed UI display path through the Template wrapper (producers use `CatalogError::Edits` for capture-time) |

Tests in `app.rs` (`catalog_errors_map_to_stable_messages_through_service_catalog`, `catalog_edits_core_errors_map_with_wrapper_prefix`, `template_core_errors_map_with_wrapper_prefix`, `excluded_catalog_errors_keep_raw_fallback`, `excluded_core_errors_keep_raw_fallback`, `catalog_and_core_errors_keep_owned_args_for_rerender`) prove exact previous English, raw args, operation/log identity, raw fallback for exclusions, wrapper-prefix byte-identity, and owned-args re-rendering. Seventeen of the eighteen included variants have full mapper + exact-English + Display-equality test coverage; `CatalogError::Database(rusqlite::Error)` cannot be constructed in the app crate (rusqlite is not an app dependency and no new dependencies are allowed), so its message composition is verified directly — the same established pattern as the `ServiceError::Camera(mtp_rs::Error)` arm, which is also composition-only in app tests.

### 1.7 `lumenark-services` — `ServiceError` (82 variants)

Full enumeration in `crates/lumenark-services/src/error.rs:13-268`. Summary by origin:

| Origin | Count | Examples |
|---|---:|---|
| `S` (structured) | ~53 | `StillShared`, `PhotoMissing`, `FileMissing(PathBuf)`, `FileChanged(PathBuf)`, `BackupMissing(PathBuf)`, `RestoreFromItself`, `NoCameraJpeg`, `WouldOverwriteOriginal(PathBuf)`, `DestinationExists(PathBuf)`, `DestinationRequired`, `DestinationOnCamera`, `FolderMissing(PathBuf)`, `CameraNotWatchable`, `RelativeDestination`, `DamagedCopy`, `CameraLocked`, `CameraInUse`, `CameraNotAllowed`, `CameraDisconnected`, `NestedRule`, `FileOfOtherPhoto(PathBuf)`, `DifferentFile(PathBuf)`, `NothingToReplace(PathBuf)`, `DifferentKind(PathBuf)`, `NoRepairSource`, `RepairNotFound`, `SourceMissing(PathBuf)`, `DestinationMissing(PathBuf)`, `CopyChanged(PathBuf)`, `CameraNotRecorded`, `PhotoNotOnCamera`, `JobMissing`, `JobRunning`, `JobNotStartable`, `JobVersion(u32)`, `TooLargeToEnlarge{width,height}`, `UnknownDenoiseNetwork`, `Cancelled`, `LayerNotFound(LayerId)`, `NotAGroup(LayerId)`, `NoSubject`, `NoPeople`, `NoFaces`, `NoSky`, `LensProfileLibraryFull`, `NoLines`, `NothingToGroup`, `NotABrush(usize)`, `MaskIndexOutOfBounds(usize)`, `CannotExportDngFromNonRaw(PathBuf)`, `PreviewTooLarge{actual,limit}` |
| `M` (mixed: app-owned wrapper + raw/wrapped payload) | ~18 | `MergedNotAdded{path,reason}`, `PresetMissing(String)`, `PrintPdf(String)`, `Camera(mtp_rs::Error)`, `CameraMissing(String)`, `CameraAmbiguous(String)`, `CameraPhotosMissing(String)`, `JobDamaged(String)`, `JobStore(io::Error)`, `Network(String)`, `Template(CoreError)`, `TemplateFile(String)`, `Profile(String)`, `Theme(String)`, `Plugin(PluginError)`, `LookFile{name,problem}`, `LensProfileFile{name,problem}`, `InvalidParameter(String)`, `CommentNotFound(String)`, `CommentConflict(String)` |
| `T` (transparent wrapper, `#[error(transparent)]`) | ~8 | `Image(ImageError)`, `Merge(Box<MergeError>)`, `Catalog(CatalogError)`, `Io(io::Error)`, `Xmp(XmpError)`, `Print(PrintError)`, `Chart(ChartProblem)`, `People(PeopleError)` |

**Currently mapped in `service_error_message` (app.rs:578, with category sub-mappers `remaining_service_error_message` and `mixed_service_error_message` split out only for the workspace function-line lint):** `CatalogError::{EditedElsewhere, NoOriginal, NotAllowed, ImageNotFound}` and `ServiceError::{FileMissing, PhotoMissing, FileChanged}` (7 variants, previous increment), plus 20 structured variants added in the first 2026-12-29 service-error increment: `ServiceError::{BackupMissing(PathBuf), RestoreFromItself, DamagedCopy, WouldOverwriteOriginal(PathBuf), DestinationExists(PathBuf), DestinationRequired, FolderMissing(PathBuf), SourceMissing(PathBuf), DestinationMissing(PathBuf), CopyChanged(PathBuf), CameraLocked, CameraInUse, CameraNotAllowed, CameraDisconnected, CameraMissing(String), PhotoNotOnCamera, JobMissing, JobRunning, JobNotStartable, JobVersion(u32)}`, plus 36 variants added in the second 2026-12-29 service-error increment **under the UI-only filter** (each has a verified mapper-routed UI display path, recorded with exact app file:line in section 1.7.1; the set was revised from an initial 43 after two independent re-reviews found seven variants without a mapper-routed UI display path): unit variants `ServiceError::{StillShared, NoCameraJpeg, DestinationOnCamera, CameraNotWatchable, RelativeDestination, NestedRule, NoRepairSource, RepairNotFound, UnknownDenoiseNetwork, Cancelled, NoSubject, NoPeople, NoFaces, NoSky, LensProfileLibraryFull, NoLines, NothingToGroup}`, typed path variants `ServiceError::{ReimportChanged, FileOfOtherPhoto, DifferentFile, DifferentKind}(PathBuf)`, named value variants `ServiceError::{PresetMissing(String) → preset, CameraAmbiguous(String) → camera}`, typed numeric/layer-ID variants `ServiceError::{NotABrush(usize), MaskIndexOutOfBounds(usize), LayerNotFound(LayerId), NotAGroup(LayerId)}` (numbers pre-formatted in Rust; `LayerId` passed as its derived-`Debug` text, matching the previous `{0:?}` Display), and mixed variants whose app-owned outer structure maps while raw payloads stay identified technical details: `ServiceError::{MergedNotAdded{path,reason}, Camera(mtp_rs::Error), JobStore(io::Error), JobDamaged(String), Network(String), TemplateFile(String), LookFile{name,problem}, LensProfileFile{name,problem}, InvalidParameter(String)}`. All other variants fall through to raw `error.to_string()` as `TECHNICAL_DETAILS`.

**Deferred (explicit, not claimed as mapped):** the transparent wrappers `ServiceError::{Io(io::Error), Xmp(XmpError), Print(PrintError), Chart(ChartProblem)}` delegate their entire `Display` to wrapped error types that keep the raw fallback — re-verified with exact file:line evidence in section 1.7.2 (2026-12-29 people-error increment): `Io` because the raw OS diagnostic with the localized operation wrapper is already the correct origin-R treatment; `Xmp` because every `XmpError` variant is flattened into strings or log-only before display; `Print` because all display paths are legacy raw/fixed-ID; `Chart` because the separate contextual `chart_problem_key`/`chart_error_kind`/`profile_error_message` mappers in develop/color_chart.rs already handle it and wiring it into `service_error_message` would duplicate them and change operation/log behavior at call sites. `ServiceError::Image(ImageError)` is partially mapped — 7 UI-displayed variants delegate through `image_error_message` (see section 1.2.1), while excluded variants and Raw keep the raw fallback; `ServiceError::Merge(Box<MergeError>)` is partially mapped — 11 UI-displayed variants delegate through `merge_error_message` and `MergeError::Image` delegates to `image_error_message` (see section 1.2.2), while `Cancelled` keeps the raw fallback; `ServiceError::Catalog(CatalogError)` delegates 12 UI-displayed variants through `catalog_error_message` plus 4 CoreError variants through `CatalogError::Edits` (see section 1.6.1), while excluded variants keep the raw fallback; `ServiceError::Template(CoreError)` delegates 2 CoreError variants through `core_error_template_message` (see section 1.6.1), while other inner variants keep the raw fallback; `ServiceError::People(PeopleError)` delegates its single variant through `people_error_message` (see section 1.9.1). The `XmpError` payload type is not re-exported to the app crate, so `Xmp` values cannot be constructed in app tests; `PeopleError` is re-exported by `lumenark-services` (one-line `pub use`, PR #305 `PluginErrorKind` precedent) and is constructed in app tests.

**Excluded under the UI-only filter (2026-12-29 scope change, revised after two independent re-reviews; raw Display and log output preserved byte-identical):** fourteen variants are not mapped because re-audit found no mapper-routed UI display path — their actual display sites use fixed-ID `show_message_error` wrappers, legacy raw `StatusMessage::legacy`/`to_string()` rendering, report-string flattening before any mapper-routed display, log-only paths, or the plugin window's own separate mapper:

| Variant | Actual display path (not mapper-routed) | Producer |
|---|---|---|
| `NoPlayer(PathBuf)` | `app.rs:1365-1366` `show_message_error(ErrorVideoPlay, e)` fixed-ID raw wrapper for `TaskResult::VideoOpened(Err)`; app task `library/view.rs:569` `play_video` | `video_player.rs:21/33` |
| `Profile(String)` | `settings/profiles.rs:359/397/417/434/445` `show_message_error` fixed-ID wrappers; `:133` `warn!` log-only | `settings_profile.rs:163/167/204/210` |
| `Theme(String)` | `settings/theme_settings.rs:376/401/416` `show_message_error` fixed-ID wrappers | `theme.rs:416/420/447` |
| `PrintPdf(String)` | `print.rs:1319-1324` fixed raw `ErrorPrint` details (`e.to_string()`) plus `error!` log | `print/render.rs:103` |
| `CommentNotFound(String)` | `library/comments.rs:160` raw `error.to_string()` stored, rendered `:320-323` as colored label; `:355-358` `is_stale` variant match | `library/comments.rs:120` (services) |
| `CommentConflict(String)` | same `library/comments.rs` raw path | `library/comments.rs:131` (services) |
| `Plugin(PluginError)` | displayed via the plugin window's own separate mapper `plugin_service_error_message` (`plugin_window.rs:80-84` → `plugin_error_message`), which already maps all 8 `PluginError` kinds; no other app display path routes `ServiceError::Plugin` through `service_error_message` | `add_ons/plugins.rs:319` (`read_plugin:317`) via `check_file:150` |
| `CameraNotRecorded` | produced only in `ImportJob::run` (`import/photo_import.rs:183`) for camera sources without a job store; the app always runs recorded jobs (`ImportJobRun::run` → `import_recorded`, `recorded.rs:56`), `WatchedFolder` rejects camera sources (`watched_folder.rs:235-237`), and photo merge hard-codes `ImportSource::Folder` (`photo_merge.rs:150-168`) — no app-reachable display path | `import/photo_import.rs:183` |
| `CameraPhotosMissing(String)` | produced in `open_camera` (`import/photo_import/camera.rs:69`), called only from `recorded.rs:111` during `import_recorded`; `ImportJobRun::run` flattens it into the stored job problem string (`recorded.rs:72` explicit match → `Some(e.to_string())`), displayed via fixed-ID `ImportJobProblem` raw details (`import.rs:213-220`) | `import/photo_import/camera.rs:69` |
| `NothingToReplace(PathBuf)` | produced in `replace_photo` (`import/photo_import.rs:619`), called per file during import (`:486`); per-file errors are stringified into `ImportFileState::Failed` reasons (`recorded.rs:169`) and displayed as raw `FailedFile.reason` technical details | `import/photo_import.rs:619` |
| `UnreadSidecar(PathBuf)` | produced in `write_photo` (`metadata/sidecar.rs:463/471`); both public drivers catch it into `report.unread` (`write_sidecars` `:375-378`, `save_sidecars` `:414`), rendered via `StatusSidecarsUnread` raw report handling (`library/sidecar_writer.rs:42/86-87`), so the `show_task_error` Err arms at `:244`/`:279` never receive it | `metadata/sidecar.rs:463/471` |
| `TooLargeToEnlarge{width,height}` | produced in `export/enlarge.rs:70/82` inside `ExportBatch::run`, which flattens per-photo errors into `report.failed` strings (`export/batch.rs:213-218`); the app wraps the report in `Ok(...)` (`export/run.rs:530-534`), so `finish_export`'s `show_task_error:545` cannot receive it; the print path uses fixed raw `ErrorPrint` details (`print.rs:1319-1324`) | `export/enlarge.rs:70/82` |
| `CannotExportDngFromNonRaw(PathBuf)` | produced in `copy_as_dng` (`export.rs:369-373`), called from `ExportBatch::run` (`:273`) for DNG-format destinations, flattened into `report.failed` strings (`export/batch.rs:213-218`) as above; no mapper-routed app display path | `export.rs:371` |
| `PreviewTooLarge{actual,limit}` | constructed only in the MCP frontend's encoded `PreviewJob::run` (`preview.rs:209-213`); `PreviewJob` is constructed only in services tests and `lumenark-mcp` (`render.rs:168-177`), which maps errors through its own `render_service_error`; the desktop app's preview path uses `RenderJob`/`renderer.preview_on`, a different type — no mapper-routed app UI display path | `preview.rs:210` |

Tests in `app.rs` (`deferred_service_error_wrappers_keep_raw_fallback`) prove all fourteen constructible excluded variants plus the deferred wrappers fall through to the operation wrapper with byte-identical raw Display.

### 1.7.1 Verified UI display paths for the 36 variants mapped in the second increment (UI-only filter)

Every variant below was re-audited against actual app UI display call sites that dispatch through `service_error_message`/`task_error_message` (via `show_service_error`, `show_task_error`, `import_service_error`/`import_task_error`, or the color-chart `profile_error_message`), including tracing whether services flatten the error into report strings before display. The app file:line is the display call; the services producer is where the variant is constructed. Variants whose only display sites bypass the mapper or flatten the error first are excluded — see the table above. Citations were corrected after independent re-reviews.

| Variant | App UI display path (file:line) | Services producer |
|---|---|---|
| `StillShared` | `library/shared_projects/window.rs:403` `show_task_error(ErrorDeleteReceivedFiles)` (task work `:390`) | `hub/received_files.rs:85` (`delete_received_photos:72`) |
| `NoCameraJpeg` | `develop/camera_jpeg.rs:142` `task_error_message(DevelopErrorCameraJpegCannotShow)` in the opened-Err branch (background work `:130` `open_camera_jpeg`) | `library/camera_jpeg.rs:15` |
| `DestinationOnCamera` | `import/view.rs:1440` `import_service_error` (`ImportJobStore::create` Err; `create` runs `check_options` at `import/jobs/store.rs:130`); also `import.rs:225` via `store.start` → `ImportJob::new` | `import/photo_import.rs:157` (`check_options`) |
| `CameraNotWatchable` | `import/watch.rs:358` `import_service_error` (`start_watching` Err; app `import_new_photos` `:385` `WatchedFolder::start`) | `import/watched_folder.rs:237` (`WatchedFolder::new`) |
| `RelativeDestination` | `import/view.rs:1440` and `import.rs:225` (same `check_options` chains as `DestinationOnCamera`) | `import/photo_import.rs:154` (also `tethering.rs:104`) |
| `NestedRule` | `library/view.rs:547` `show_service_error(ErrorLibraryChange)` via `change_library:537`; caller `library/filter.rs:229` `create_smart_folder` | `library/folders.rs:178` (`check_rule`) |
| `NoRepairSource` | `develop/repair_tool.rs:240` `edit_localized(DevelopErrorNothingRepaired, add_repair)` → `layers_panel.rs:249` `show_service_error` | `develop/repairs.rs:86/103/125` |
| `RepairNotFound` | `develop/repair_tool.rs:224/229/264/307` `edit_localized(DevelopErrorRepairMove/RepairSourceMove/RepairDelete/RepairChange)` → `layers_panel.rs:249` | `develop/repairs.rs:209` (`find`) |
| `UnknownDenoiseNetwork` | `develop/denoise_tool.rs:147` `show_task_error(DevelopErrorDenoise)` in `finish_denoise` (task work `:130` `job.run`; only `Cancelled` is suppressed at `:143`) | `develop/ai_denoise.rs:188` (propagates via `run_while` `?` at `:163`) |
| `Cancelled` | `import/watch.rs:358` `import_service_error` (`start_watching` Err; producer is the app-side `import_new_photos` `watch.rs:379`) | `import/watch.rs:379` (app); services producers `develop/ai_denoise.rs:171` (suppressed at `denoise_tool.rs:143`), `export/batch.rs:209/266` (handled internally), `develop/network.rs:30` — those paths are unchanged by the mapping |
| `NoSubject` | `develop/area_tools.rs:381` `show_task_error(DevelopErrorNothingSelected)` in `finish_subject` | `develop/session.rs:87` (`SubjectSearch::run`) |
| `NoPeople` | `develop/people_tool.rs:261` `show_task_error`; also `:309/:322` `show_service_error` | `develop/people.rs:135/143/148` |
| `NoFaces` | `develop/repair_search.rs:332` `show_task_error(DevelopErrorRepairsFind)` | `develop/repair_search.rs:164` |
| `NoSky` | `develop/area_tools.rs:428` `show_task_error` in `finish_sky` | `develop/sky.rs:35` |
| `LensProfileLibraryFull` | `develop/lens_panel.rs:499` `library.add(*checked)` Err arm → `:512` `show_service_error(DevelopErrorLensProfilesImport)` | `add_ons/lens_profiles.rs:182-209` (`LensProfileLibrary::add`) |
| `NoLines` | `develop/crop_tool.rs:694` `show_task_error(DevelopErrorNothingChanged)` | `develop/upright.rs:23` |
| `NothingToGroup` | `develop/layers_panel.rs:249` `edit_localized` helper `show_service_error` (group action `:338`) | `develop/layers.rs:200` |
| `ReimportChanged` | `library/sidecar_writer.rs:450` `show_service_error(ErrorReimport)` in `finish_reimport` (caller `:437` `reimport_sidecars_confirmed`, result passed through unflattened) | `metadata/sidecar/reimport.rs:155` (`reimport_sidecars_confirmed:134`) |
| `FileOfOtherPhoto` | `library/missing_files.rs:223` `show_task_error(ErrorNoFileFound)` in `finish_finding_files:212` (app `choose_file :181`; `relocate_photo` error propagates via `find_missing_files:98` `?`) | `library/missing_files.rs:185` (`relocate_photo:181`) |
| `DifferentFile` | `library/missing_files.rs:223` (same chain); also `develop/editor.rs:365` via preview update | `library/missing_files.rs:188`; also `preview.rs:159/167` |
| `DifferentKind` | `library/similar_review.rs:797` `change_library(resolve_similar)` → `library/view.rs:547` `show_service_error(ErrorLibraryChange)` (the import `replace_photo` path flattens per-file, but this path is mapper-routed) | `library.rs:215` (`resolve_similar`); also `import/photo_import.rs:623` (flattened path) |
| `PresetMissing` | `import/watch.rs:319` `import_service_error` (`start_watching` adjustments Err, displayed immediately) | `import/preset.rs:32` (`StartingEdits::adjustments:24`) via app `import/presets.rs:33` |
| `CameraAmbiguous` | `import.rs:225` `task_error_message(ErrorImportNotFinished)` in `finish_import_job` — `store.start` (`recorded.rs:44`) → `activate` (`import/jobs/store.rs:189,200` `source.find()?`) → `StoredImportSource::find` (`import/jobs.rs:197` `UsbCamera::find`) → `recognize`; the `store.start(...)?` in the app task work (`import.rs:163`) propagates the error unflattened | `import/usb_camera.rs:99` (`recognize:85` via `UsbCamera::find:39`) |
| `NotABrush` | `develop/editor.rs:440` `show_service_error(DevelopErrorMaskEdit)` (app `mask_tools.rs:305/481`) | `develop/layers.rs:495` |
| `MaskIndexOutOfBounds` | `develop/layers_panel.rs:249` (mask component ops `:1019/:1028`) | `develop/layers.rs:271/273/315/330` |
| `LayerNotFound` | `develop/layers_panel.rs:249` (layer edit ops) | `develop/layers.rs:166/179/466`; also `develop/commands.rs:139` (MCP boundary, separate contract) |
| `NotAGroup` | `develop/layers_panel.rs:249` (ungroup `:365`) | `develop/layers.rs:223` |
| `MergedNotAdded` | `library/merge_window.rs:213` `show_task_error(ErrorMerge)` in `finish_merging` (merge task result passed through unflattened) | `develop/photo_merge.rs:170` |
| `Camera(mtp_rs::Error)` | `import/view.rs:456` `import_service_error` (`ScanUpdate::Failed`; `scan.rs:258/263` sends `scan_camera` errors unflattened, `:612` `CameraConnection::open`) | `From<mtp_rs::Error>` fallback arm in `error.rs`; `mtp_rs` is not an app dependency, so the arm's message composition is tested directly (same shape as the tested `JobStore` arm) |
| `JobStore` | `import/history.rs:167` `task_error_message(ErrorImportHistoryRead)` in `show_import_jobs:164` (`store.load()` returns the error unflattened); also re-thrown from `ImportJobRun::run` (`recorded.rs:83-85`) → `import.rs:225` | `import/jobs/store.rs:78/81/132/158` |
| `JobDamaged` | `import.rs:225` `task_error_message(ErrorImportNotFinished)` in `finish_import_job`; unflattened chain: app task work `import.rs:165` `store.start` → `recorded.rs:43` `activate` → `store.rs:198` `read_locked` → `:227` `read` → `:342` `parse` (the history-load path at `import/history.rs:167` instead catches per-job failures into `loaded.unreadable`, so it is not the cited chain) | `import/jobs/store.rs:102/342` |
| `Network` | `develop/denoise_tool.rs:147` (denoise job `job.run` propagates `find_noise` errors via `?` at `ai_denoise.rs:163`; only `Cancelled` suppressed; the export path flattens `Network` into `report.failed` strings (`export/batch.rs:214-217`), so it is not cited) | `develop/network.rs:31/75` (`NetworkError::Failed`) via `ai_denoise.rs:27` / `enlarge.rs:21` `NETWORK` statics |
| `TemplateFile` | `develop/layer_templates.rs:358` `show_service_error(DevelopErrorTemplatesImport)` ← `import_templates` and `:408` `show_service_error(DevelopErrorTemplatesExport)` ← `export_templates` (verified: these are the only two call sites of functions that produce `TemplateFile`; sites `:339`/`:429`/`:492` receive `ServiceError::Template` from `LayerTemplate::from_session`/`template.layers()`, and `:460`/`:500` use `show_task_error` on call chains that do not produce `TemplateFile`) | `develop/layer_template.rs` `file_error()` (was `:368`, now constructs `TemplateFileKind` variants) |
| `LookFile` | `develop/look_panel.rs:510/556/568/572` | `add_ons/look_library.rs:76` |
| `LensProfileFile` | `develop/lens_panel.rs:496` `show_task_error(DevelopErrorLensProfilesImport)` (`CheckedLensProfiles::read` Err in `finish_lens_profile_check`) and `:499` `library.add(*checked)` Err arm → `:512` `show_service_error` (`read_stored` failures) | `add_ons/lens_profiles.rs:44-45/64` (`file_problem`) |
| `InvalidParameter` | `develop/lens_panel.rs:499` `library.add(*checked)` Err arm → `:512` `show_service_error` (lens import flow) | `add_ons/lens_profiles.rs:192`; other producers `develop/validation.rs:497`, `develop/commands.rs:176` (MCP boundary), `library/comments.rs:56` (raw display path) — noted, not mapper-routed. The app-created no-catalog case in app `library/comments.rs` `load_comments` was migrated to the `ErrorInvalidParameter` wrapper with the raw literal as `technical-details` in the 2026-12-29 library-residuals increment (section 3.5); the general raw display path at app `library/comments.rs` `load`/colored-label remains deferred |

### 1.7.2 Wrapper exclusion re-verification (2026-12-29 people-error increment)

The four remaining domain-deferred transparent wrappers — `ServiceError::Io`, `ServiceError::Xmp`, `ServiceError::Print`, `ServiceError::Chart` — were independently re-verified against the actual code paths in this increment (the original wrapper-paths research never returned, so the earlier notes were not trusted blindly). All four exclusion verdicts are **confirmed**: `Xmp`, `Print`, and `Chart` payloads never reach a mapper-routed UI display at all (flattened into strings, legacy raw/fixed-ID rendering, or handled by an existing separate mapper), and `Io` does reach mapper-routed UI paths but the raw fallback there already implements the correct origin-R treatment — the localized operation wrapper with the raw OS diagnostic as identified technical details — because `std::io::Error` carries no domain structure to map. All four keep the raw fallback with byte-identical Display/log. Evidence:

| Wrapper | Verdict | Re-verification evidence (exact file:line) |
|---|---|---|
| `ServiceError::Io(io::Error)` | Excluded — raw fallback is already the correct origin-R treatment | `std::io::Error` carries no domain structure to map (only `ErrorKind` + raw OS message). It does reach mapper-routed UI paths — e.g. produced in `read_bounded_with_limit`/`ensure_size` (services `develop/layer_template.rs:297-308`; `?` on `File::open`/`read_to_end` at `:298`,`:300` and the explicit `Err(std::io::Error::from(ErrorKind::FileTooLarge).into())` at `:307`) → `import_templates` → app `develop/layer_templates.rs:358` `show_service_error(DevelopErrorTemplatesImport)` — but the raw fallback already renders the localized operation wrapper with the raw OS diagnostic as identified `technical-details`, which is exactly the origin-R treatment defined in the classification scheme above; no domain mapper is possible or needed |
| `ServiceError::Xmp(XmpError)` | Excluded — all variants flattened into strings or log-only before display | Producers convert via `#[from]` in `read_file_hashed` (services `metadata/sidecar.rs:282-286`, `read(&text)?` at `:285`) and `write_photo` (`:461`, `read_file(target)?`; `:487`, `update_with_custom(...)?`), but every display-bound path flattens first: `read_for` (`sidecar.rs:241-251`) → `warn!` log + `e.to_string()` into `FailedFile.reason`; reimport preview (`metadata/sidecar/reimport.rs:69-77`) → `error.to_string()` into `report.failed`; `write_sidecars` (`sidecar.rs:379-383`) and `save_sidecars` (`:415-418`) → `warn!` + `e.to_string()` into `report.failed`; export (`export.rs:346` `xmp::for_export_with_custom(...)?` in `exported_metadata`) → per-photo errors flattened into `report.failed` strings (`export/batch.rs:215-217`); embedded XMP read (`import/photo_metadata.rs:122-128`) → `warn!` log-only, skipped. The app sidecar display sites (`library/sidecar_writer.rs:244`, `:267`, `:279`) receive only the catalog/io errors that escape the per-photo flattening, never `ServiceError::Xmp`. `XmpError` is also not nameable in the app crate (services `mod metadata` is private, no re-export) |
| `ServiceError::Print(PrintError)` | Excluded — all display paths are legacy raw / fixed-ID | Printer enumeration errors (bare `PrintError` from `backend.printers()`) displayed via `StatusMessage::legacy(error.to_string())` at app `print.rs:722-725` until the 2026-12-29 printer-error slice migrated them to `StatusMessage::localized` with the new `MessageId::ErrorPrinterList` generic wrapper and the raw diagnostic as `technical-details`. Print job failures (`PrintRun::run` → `platform_backend().submit(job)?` at services `print/job.rs:105` → `ServiceError::Print` via `#[from]`) reach app `finish_print` (`print.rs:1309-1327`), whose Err arm at `:1319-1324` logs `error!(error = %e)` and renders `e.to_string()` as `technical-details` into the fixed `MessageId::ErrorPrint` — it does not route through `task_error_message`/`service_error_message`. `PrintError::Unsupported` has **no production constructor**: its only construction site is the `#[cfg(test)]` test at `print/backend/mod.rs:123` |
| `ServiceError::Chart(ChartProblem)` | Excluded — an existing separate mapper already handles it | All four `ChartProblem` variants are mapped by the separate contextual mappers in app `develop/color_chart.rs`: `chart_problem_key` (`:65-71`, stable select keys), `chart_error_kind` (`:77-83`, matches `ServiceError::Chart`), and `profile_error_message` (`:87-97`, intercepts `ServiceError::Chart` → `DevelopErrorChartProfile` with the kind select, delegating every other error to `service_error_message`). Display sites: retained read/measure errors render through `chart_error_kind` + `DevelopChartProblem` at `:330-338` (`ChartTool::ui`); profile-creation errors through `profile_error_message` at `:289-290` (`create_chart_profile`). (The render helpers at `:433-446` are `#[cfg(test)]` checks beginning at `:426`, not production display sites.) The chart search task error at `:149` (`show_task_error(DevelopErrorChartSearch)`) only receives `ServiceError::Image` errors — `find_color_chart` returns `Result<Option<ChartArea>, ImageError>` (image `color_chart.rs:296-299`), never `ChartProblem`. Wiring `ServiceError::Chart` into `service_error_message` would duplicate these mappers and change operation/log behavior at those call sites, so it is not done |

### 1.7.3 TemplateFileKind descriptor conversion (2026-12-29 templatefile-kind increment)

`ServiceError::TemplateFile(String)` was converted to `ServiceError::TemplateFile(TemplateFileKind)` — a neutral descriptor enum with 21 variants, each with a stable `key()`, raw payload accessors (`index()`, `name()`, `version()`, `expected_version()`, `error()`, `mask_problem()`), and a byte-identical `Display` impl. A nested `MaskImageProblem` enum (13 variants) handles subject-mask sub-problems.

**Phase 0 persistence/contract check: CLEAR** — verified before implementation:

| Check | Evidence |
|---|---|
| Definition | `crates/lumenark-services/src/error.rs:237` — `#[error("The template file cannot be used: {0}")] TemplateFile(String)` (now `TemplateFile(TemplateFileKind)`) |
| Only constructor | `file_error()` in `crates/lumenark-services/src/develop/layer_template.rs` — all call sites flow through it |
| All matchers | app `app.rs` `service_error_message` mapper arm; app test; MCP `render.rs:114` `render_service_error` catch-all (`other => internal_kind("render_failed", other.to_string())`); MCP `server.rs:1020` `service_client_error` catch-all (`_ => false`) |
| Catalog DB | `grep -rn "TemplateFile" crates/lumenark-catalog/src/` → ZERO results |
| Hub sync | `grep -rn "TemplateFile" crates/lumenark-hub/src/` → ZERO results |
| Settings | `PresetStore::save` (`preset_store.rs:102-112`) serializes only `LayerTemplate` structs (name, size, layer_count, edits); error strings never stored. `.lumtemplate` exchange file (`LayerTemplateFile`) contains only `format`, `version`, `templates` |
| MCP tools | `grep -rn "layer_template\|import_templates\|export_templates" crates/lumenark-mcp/` → ZERO results. Layer-template import/export/validate are NOT exposed as MCP tools |
| Git migrations | `git log -S "TemplateFile" -- crates/lumenark-services/src/error.rs` → only `489cd4d feat: share layer templates as files` (the introducing commit); no migration has modified it |

**Deliberately left flattened (double-flattening sites):**

| Site | Producer | Reason |
|---|---|---|
| B1: `EditGraph::from_json` error | `develop/layer_template.rs` `validate_for_file` — `EditGraphParse { index, name, error }` variant | `CoreError` Display through the `problem()` prefix (`template {index} {name:?}: {core_error_display}`) differs from the `ServiceError::Template(CoreError)` wrapper (`The template cannot be used: {core_error_display}`) used by `core_error_template_message`. Propagating the structured error would change the wrapper message. The flattened `error.to_string()` is stored as a raw payload field. |
| B6: `validate_template_edit_graph` error | `develop/layer_template.rs` `validate_for_file` — `EditGraphValidation { index, name, error }` variant | `ServiceError::InvalidParameter` Display (`Invalid parameter: {0}`) through the `problem()` prefix differs from direct propagation through `service_error_message`. The flattened `error.to_string()` is stored as a raw payload field. |

**App boundary mapping:** `template_file_kind_args()` (`app.rs`) extracts the stable key and raw payloads; the `ServiceError::TemplateFile` arm in `service_error_message` passes them as named arguments to `ErrorTemplateFile`. The `error-template-file` Fluent message was extended with a `{ $problem-kind -> ... }` select (21 branches + raw fallback). Mask image sub-problems use a nested `{ $mask-kind -> ... }` select inside the `[mask-image]` branch (13 sub-branches + raw fallback).

**Verified UI display paths (corrected from the previous inventory row):** only `develop/layer_templates.rs:358` (`show_service_error(DevelopErrorTemplatesImport)` ← `import_templates`) and `:408` (`show_service_error(DevelopErrorTemplatesExport)` ← `export_templates`) receive `TemplateFile` errors. Sites `:339`/`:429`/`:492` receive `ServiceError::Template` (from `LayerTemplate::from_session`/`template.layers()`), and `:460`/`:500` use `show_task_error` on call chains (`TemplateSearch::run`, `TemplateJob::run`) that do not produce `TemplateFile`.

### 1.8 Other services error types

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `XmpError` | `metadata/xmp.rs:67` | S/M | `Damaged(roxmltree::Error)` M (app-owned prefix); `NoXmp`/`Unsupported` S; `Edits(CoreError)` M (app-owned prefix); `CaptureTime(String)`/`CustomMetadata(String)`/`Comments(String)` M |
| `PrintError` | `print/backend/mod.rs:62` | S/M | `NoPrinters`/`Unsupported` S; `PrinterNotFound(String)`/`ServerUnreachable(String)`/`JobRejected(String)` M |
| `PresetStoreError` | `preset_store.rs:21` | S/M | `Io`/`Json` M (app-owned prefixes); `Invalid(String)` M |
| `SyncError` | `hub/sync.rs:26` | S/M | `Hub(HubError)`/`Catalog(CatalogError)` M (app-owned prefixes); `Cancelled` S |
| `TetherError` | (lumenark-tether) | S/M | Mapped in app via `tether_error_text` |
| `NetworkError` | `develop/network.rs:17` | S/M | `Cancelled` S; `Failed(String)` M |

### 1.9 `lumenark-people`

| Type | File:Line | Origin | Notes |
|---|---|---|---|
| `PeopleError::Model(String)` | `lib.rs:44-47` | M | Single variant; app-owned "Searching the photo failed: " prefix + raw payload string |

### 1.9.1 PeopleError mapping status (2026-12-29 people-error increment, UI-only filter)

The single `PeopleError` variant is mapped live through the new `people_error_message` mapper (app.rs) and the `ServiceError::People` delegation arm in `mixed_service_error_message`. `PeopleError` is not directly nameable in the app crate (no `lumenark-people` dependency), so `lumenark-services` re-exports it with the one-line `pub use lumenark_people::PeopleError;` in `crates/lumenark-services/src/lib.rs` (PR #305 `PluginErrorKind` precedent; a re-export, not a new dependency — `lumenark-services` already depends on `lumenark-people`). The outer variant structure maps to `MessageId::ErrorPeopleModel` while the raw payload string stays an identified `technical-details` argument, so the output stays byte-identical to the previous Display ("Searching the photo failed: {0}"). The mapper uses stable Rust variant identity; English strings are never matched.

**Included variants (1 mapped through ServiceError::People delegation):**

| Variant | Origin | App UI display path (file:line) | Notes |
|---|---|---|---|
| `Model(String)` | M | `develop/people_tool.rs:261` `show_task_error(DevelopErrorNothingSelected)` (people search task; producer services `develop/people.rs:115` `People::find(...)?` in `PeopleSearch::run`); `develop/repair_search.rs:332` `show_task_error(DevelopErrorRepairsFind)` (producer services `develop/repair_search.rs:162` `People::find(...)?` in `RepairSearch::people`); `develop/area_tools.rs:428` `show_task_error(DevelopErrorNothingSelected)` in `finish_sky` (producer services `develop/sky.rs:33` `find_sky(...)?`, which returns `Result<_, PeopleError>` — lumenark-people `sky.rs:24`); `develop/layer_templates.rs:460` `show_task_error(DevelopErrorAddLayers)` in `finish_placing_template` (producer services `develop/layer_template.rs:742` `PeopleSearch::new(...).run()?` in `SubjectFinder::people`, propagated unflattened through `TemplateSearch::run` → `find_masks`) | Raw payload string as `technical-details`; all four paths dispatch via `show_task_error` → `task_error_message` → `service_error_message` |

**Excluded variants:** none — `Model(String)` is the only `PeopleError` variant (lumenark-people `lib.rs:44-47`) and it has verified mapper-routed UI display paths. The services-side batch template path (`TemplateFitter::run`, services `develop/layer_template.rs:826-838`) catches `fit` errors (which can include `PeopleError` via `find_masks`) into a `warn!` log at `:832-834` plus a failed count in the report — the error text never reaches display there, so that path stays raw (log-only, `error = %e`).

Tests in `app.rs` (`people_errors_map_to_stable_messages_through_service_people`, `people_errors_keep_owned_args_for_rerender`) prove exact previous English, raw args, operation/log identity, Display byte-identity, and owned-args re-rendering.

## 2. Generated English string producers in services

These are `format!`/literal strings generated in `lumenark-services` that flow to app display as raw strings. All are origin `R` (raw) or `M` (mixed) — they are **not** structured domain types and cannot be mapped without changing the producing code.

### 2.1 `library/trash.rs` — 22 generated strings (all origin R)

`TrashFailure.reason: String` (line 56) and `Unit.problem: String` (line 68) carry raw English strings produced at 22 sites (lines 108-502). Examples:

| Line | String |
|---|---|
| 108 | `"Files were moved, but refreshing the library failed: {e}"` |
| 140 | `"Could not recheck the photo before processing: {error}"` |
| 150 | `"The catalog or files changed before processing. Its entries were kept; retry the trash action"` |
| 175 | `"Could not move {} to the trash: {e}"` |
| 276 | `"The original and its companion are the same file"` |
| 312 | `"Sidecar {} is also cataloged as photo {}"` |
| 435 | `"{} is also used by {} (catalog ID {}). Select every virtual copy and reference before moving it to trash"` |
| 446 | `"{} is not a regular file"` |

**Flow:** `TrashFailure.reason` → `DeletedPhotos.problem` (`hub/received_files.rs:56`) → `WatchStatus.trash_problems` (`hub/project_watch.rs:98`) → app display.

**Classification:** `R` — raw generated English. These are app-owned prose produced in services, not structured domain types. Converting them to structured descriptors requires changing the producing code in services to emit stable kinds instead of formatted strings. **Deferred** — this is a services-side change requiring its own increment.

### 2.1.1 Trash descriptor conversion (2026-12-29 trash-descriptors increment)

**Phase 0 persistence/contract check — CLEAR.** Verified by reading actual code:

| Check | Evidence | Result |
|---|---|---|
| Catalog DB persistence | `grep -rn "trash_problems\|TrashFailure\|refresh_error\|DeletedPhotos\|trash_failures" crates/lumenark-catalog/src/` → no matches. Only "trash" reference is a comment at `schema.rs:766` about the `deletes_files` boolean column (not a string). | CLEAR |
| Hub sync payloads | `grep -rn "WatchStatus\|trash_problem\|TrashFailure\|DeletedPhotos" crates/lumenark-services/src/hub/sync.rs crates/lumenark-hub/src/` → no matches. | CLEAR |
| Serde/serialization | No `serde`/`Serialize`/`Deserialize` in `trash.rs`, `received_files.rs`, `project_watch.rs`. | CLEAR |
| MCP server | `grep -rn "trash\|Trash" crates/lumenark-mcp/src/` → no matches. MCP tools directory has no trash tool. | CLEAR |
| Settings storage | No matches in settings files. | CLEAR |
| `WatchStatus` lifetime | Lives in `Mutex` inside `Shared` struct (`project_watch.rs:128-134`), never serialized. Only used in `sign.rs` (app display) and `shared_projects.rs` (app state). | CLEAR |
| Git history | `git log --all -S "trash_problems"` shows only feature commits (e82334e, d5e45db), no migrations. `git log --all -S "TrashFailure" -- crates/lumenark-catalog/` → empty. | CLEAR |
| `hub_outbox.problem` / `hub_galleries.problem` | These columns are for sync/publishing problems, not trash failure reasons. No data flow from `TrashFailure.reason` to these columns. | CLEAR |

**Conversion implemented:** The 22 generated-English strings are replaced by a `TrashProblem` enum (23 variants including `Raw` for unstructured `ServiceError` fallback) in `crates/lumenark-services/src/library/trash.rs`. Each variant has a stable `key()`, raw payload accessors (`path()`, `other()`, `catalog_id()`, `error()`, `raw_text()`), and a byte-identical `Display` impl. The type changes flow through:

- `TrashFailure.reason: String` → `TrashProblem` (`trash.rs`)
- `TrashReport.refresh_error: Option<String>` → `Option<TrashProblem>` (`trash.rs`)
- `Unit.problem: Option<String>` → `Option<TrashProblem>` (`trash.rs`)
- `DeletedPhotos.problem: Option<String>` → `Option<TrashProblem>` (`received_files.rs:27`)
- `WatchStatus.trash_problems: HashMap<Uuid, String>` → `HashMap<Uuid, TrashProblem>` (`project_watch.rs:98`)

**App-boundary mapping:** The app maps `TrashProblem` descriptors to Fluent messages via `trash_problem_args()` (`app.rs`) which extracts the stable `problem-kind` key and raw payload arguments. The existing messages `StatusTrash`, `LibraryTrashFailure`, `LibrarySignTrashProblem`, and `ErrorReceivedNotDeleted` are extended with `problem-kind`/`problem-path`/`problem-other`/`problem-catalog-id` arguments and `{ $problem-kind -> ... }` select branches. A new `TrashProblemText` message provides the standalone reason text for the `refresh_error` display in the trash report dialog.

**Included variants (all 23, each with verified UI display path):**

| Variant | Key | App UI display path (file:line) |
|---|---|---|
| `RefreshFailed { error }` | `refresh-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:184-190` (TrashProblemText in report dialog) |
| `RecheckPhotoFailed { error }` | `recheck-photo-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `ChangedBeforeProcessing` | `changed-before-processing` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `CatalogChangedDuringMove` | `catalog-changed-during-move` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `RecheckCatalogFailed { error }` | `recheck-catalog-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `MoveFailed { path, error }` | `move-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure), `sign.rs:102-112` (LibrarySignTrashProblem), `window.rs:406-420` (ErrorReceivedNotDeleted) |
| `CatalogChangedRetry` | `catalog-changed-retry` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `CatalogRemoveFailed { error }` | `catalog-remove-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `SameFileAsCompanion` | `same-file-as-companion` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `CompareCompanionFailed { error }` | `compare-companion-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `InspectSidecarsFailed { path, error }` | `inspect-sidecars-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `SidecarCatalogedAsPhoto { sidecar, photo }` | `sidecar-cataloged-as-photo` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `CheckSidecarCatalogedFailed { sidecar, error }` | `check-sidecar-cataloged-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `CheckSidecarOwnershipFailed { path, error }` | `check-sidecar-ownership-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `SidecarShared { sidecar, other }` | `sidecar-shared` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `FileShared { path, other, catalog_id }` | `file-shared` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `NotRegularFile { path }` | `not-regular-file` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `FileMissing { path }` | `file-missing` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `FileInaccessible { path, error }` | `file-inaccessible` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `CheckSharedFailed { path, error }` | `check-shared-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `DuplicatePathInPlan { path }` | `duplicate-path-in-plan` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `SameFileCheckFailed { first, second, error }` | `same-file-check-failed` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure) |
| `Raw(String)` | `raw` | `removing.rs:154-167` (StatusTrash), `removing.rs:259-278` (LibraryTrashFailure), `sign.rs:102-112` (LibrarySignTrashProblem), `window.rs:406-420` (ErrorReceivedNotDeleted) — used for the `ServiceError` fallback in `project_watch.rs:697` |

**Excluded:** none — all 22 generated-English string sites have verified UI display paths and are converted. The `Raw` variant handles the `ServiceError` fallback in `project_watch.rs:697` which is not a generated-English string but a structured error's Display output; it stays raw as `technical-details`.

**Tests:** `trash_problem_display_is_byte_identical_to_previous_english` in `trash.rs` (services) proves Display byte-identity for all 23 variants. `trash_problem_messages_are_byte_identical_to_previous_english` in `library/view/tests.rs` (app) proves Fluent output byte-identity for all 23 variants through `TrashProblemText` (which includes the "Technical details: " prefix matching the previous `TechnicalDetails` wrapper at the refresh-error display site), and also verifies Display byte-identity. `trash_wrapper_messages_are_byte_identical_for_structured_variants` verifies byte-identical output through all four wrapper messages (`StatusTrash`, `LibraryTrashFailure`, `LibrarySignTrashProblem`, `ErrorReceivedNotDeleted`) for a structured variant with path and error payloads.

### 2.2 `hub/received_files.rs`

No `format!` calls and no newly generated user-facing English error strings. `DeletedPhotos.problem: Option<String>` (line 26) receives propagated trash text or a flattened `ServiceError` from `hub/project_watch.rs:697`.

**Classification:** `R` — the field is a raw string, but no new English is generated in this file.

### 2.3 Import/job descriptors — `FailedFile.reason`

`FailedFile { path: PathBuf, reason: String }` (`import/photo_import/report.rs:48`). The `reason` field is an unstructured raw `String`.

**Origin classification of `reason` producers:**

| Producer | File:Line | Origin |
|---|---|---|
| Ordinary import failure | `report.rs:97-107` | Structured error → raw via `.to_string()` |
| Folder enumeration | `sources.rs:105-108,152-153` | Structured `ServiceError` → raw |
| Camera enumeration | `usb_camera.rs:50-54` | Raw `format!` literal |
| Sidecar read | `metadata/sidecar.rs:237-249` | Structured error → raw |
| Sidecar copy | `metadata/sidecar.rs:294-303` | Raw formatted string |
| Comment-envelope problem | `metadata/xmp/comments.rs:19-98` | Raw `String` (11 fixed strings) |
| Recorded per-file failure | `recorded.rs:169-170` | Structured `ServiceError` → raw |
| Recorded whole-job failure | `recorded.rs:58-80` | Structured `ServiceError` → raw |
| Watched-folder failure | `watched_folder.rs:312-556` | Structured error → raw |
| Missing files | `library/missing_files.rs:276` | `io::Error` → raw |
| Pairs | `library/pairs.rs:257` | `ImageError` → raw |
| Perceptual hashes | `library/perceptual_hashes.rs:162` | `ServiceError` → raw |

**Persistence:** `FailedFile.reason` is persisted as `StoredProblem.reason` in import-jobs JSON (`import/jobs.rs:370-388`). The persisted format stores **text only**, not the originating error variant. The variant identity is lost at recording time (`.to_string()` call).

**Classification:** `P` (persisted/contract data) for already-stored records; `R` (raw) for transient display. **Must not rewrite persisted English errors.** If neutral persisted descriptors are required, an append-only migration/version with upgrade path is needed. **Deferred** — this requires a services-side format change.

**Current app display:** `FailedFile.reason` is displayed via `MessageId::TechnicalDetails` wrapper (`import.rs:320`), which is the correct treatment for raw unstructured diagnostics.

### 2.4 Other services-generated English strings

Extensive lists in the svc-errors agent report. Categories include:
- **Add-ons** (`add_ons/lens_profiles.rs`, `add_ons/look_library.rs`, `add_ons/plugins.rs`): lens profile validation, look file problems, plugin unusable-file reasons
- **Develop** (`develop/validation.rs`, `develop/network.rs`, `develop/commands.rs`): ~50 validation parameter strings, network errors. (`develop/layer_template.rs` template file problems were converted to `TemplateFileKind` descriptors in the 2026-12-29 templatefile-kind increment — see section 1.7.3.)
- **Library** (`library/query.rs`, `library/comments.rs`): query validation, comment problems
- **Metadata** (`metadata/xmp/comments.rs`, `metadata/xmp/custom_metadata.rs`, `metadata/custom_metadata.rs`): XMP envelope problems, custom metadata issues
- **Export/Hub** (`hub/gallery.rs`, `hub/connection.rs`, `hub/shared_files.rs`, `export/batch.rs`): publishing problems, connection errors
- **Printing** (`print/backend/gdi_backend.rs`, `print/backend/ipp_backend.rs`, `print/render.rs`): printer errors
- **AI** (`ai/onnx/execute.rs`, `ai/onnx/image.rs`, `ai/onnx/runtime.rs`, `ai/onnx/provider.rs`, `ai/builtin_denoise.rs`, `ai/model_download/`): ONNX runtime errors, model download errors
- **Tethering** (`tethering.rs`): camera problems
- **Backup/profiles/themes** (`backup.rs`, `settings_profile.rs`, `theme.rs`): restore/profile/theme errors

**Classification:** Predominantly `R` (raw generated English) or `M` (structured outer `ServiceError` variant with raw `String` payload). These are app-owned prose produced in services. Converting them to structured descriptors requires services-side changes. **Deferred.**

## 3. App display call sites

### 3.1 Already mapped (structured → MessageId)

| Mapper | Location | Covers |
|---|---|---|
| `service_error_message` | `app.rs:578` (+ `remaining_service_error_message`, `mixed_service_error_message` category sub-mappers) | 63 ServiceError/CatalogError variants (7 previous + 20 first increment + 36 second increment under the UI-only filter, paths in 1.7.1); 4 remaining wrapper-excluded (`Io`, `Xmp`, `Print`, `Chart` — re-verified in 1.7.2) + 14 UI-only-excluded variants explicitly not mapped; `ServiceError::Image` delegates 7 UI-displayed ImageError variants through `image_error_message`; `ServiceError::Merge` delegates 11 UI-displayed MergeError variants through `merge_error_message` plus `MergeError::Image` through `image_error_message`; `ServiceError::Catalog` delegates 12 CatalogError variants through `catalog_error_message` plus CoreError variants through `CatalogError::Edits`/`ServiceError::Template`; `ServiceError::People` delegates `PeopleError::Model` through `people_error_message` |
| `image_error_message` | `app.rs` (called from `mixed_service_error_message`) | 7 UI-displayed ImageError variants (Decode, Heif, Codec, UnsupportedFormat, LensCorrection, Io, InvalidDimensions) through the `ServiceError::Image` delegation; Raw guarded to raw fallback through ServiceError::Image but rendered localized through the `ServiceError::Merge` delegation (MergeError::Image first-phase, section 1.2.2); 14 excluded variants keep the raw fallback (section 1.2.1) |
| `merge_error_message` | `app.rs` (called from `mixed_service_error_message`) | 11 UI-displayed MergeError variants (Count, NotRaw, OtherCamera, OtherSize, UnknownExposure, OtherScene, SameExposure, OtherFocalLength, NoOverlap, Moved, Write) through the `ServiceError::Merge` delegation; `Image` delegates to `image_error_message`; `Cancelled` keeps the raw fallback (section 1.2.2) |
| `people_error_message` | `app.rs` (called from `mixed_service_error_message`) | The single UI-displayed PeopleError variant (`Model(String)`) through the `ServiceError::People` delegation; raw payload string as `technical-details` (section 1.9.1) |
| `custom_metadata_error_message` | `app.rs:903` | 5 CatalogError custom-metadata variants |
| `task_error_message` | `app.rs:948` | Downcasts to ServiceError, delegates |
| `hub_error_message` | `settings/hub_settings.rs:190` | **All 18 HubError variants** |
| `ai_error_message` + family | `app.rs:185-559` | **All AiError/AiConfigError/AiKeychainError/AiOperationError variants** |
| `plugin_error_message` | `plugin_window.rs` | **All 8 PluginErrorKind variants** |
| `BackupErrorInfo` | `backup_window.rs:94` | Structured backup/catalog variants; since the 2026-12-29 recovery-error increment also the damaged-catalog recovery window's failed step through the new `BackupOperation::Recovery` → `MessageId::RecoveryReason` kind table (section 3.4) |
| `tether_error_text` | `tether.rs:195` | TetherError variants |
| `chart_problem_key` | `develop/color_chart.rs:65` | ChartProblem variants |
| Codec guidance | `localization/codec.rs` | MissingCodecKind, CodecAvailability, etc. |

### 3.2 Fixed in this increment

| Call site | File:Line | Before | After |
|---|---|---|---|
| Shared-projects window problem | `library/shared_projects/window.rs:205` | `ProjectProblem::Raw(e.to_string())` | `ProjectProblem::Hub(e)` → `hub_error_message()` (raw variants keep TechnicalDetails wrapper) |
| Shared-projects task error | `library/shared_projects/window.rs:288` | `ProjectProblem::Raw(to_hub_error(e).to_string())` | `ProjectProblem::Hub(to_hub_error(e))` → `hub_error_message()` (raw variants keep TechnicalDetails wrapper) |
| Members window problem | `library/shared_projects/members.rs:344` | `ProjectProblem::Raw(to_hub_error(e).to_string())` | `ProjectProblem::Hub(to_hub_error(e))` → `hub_error_message()` (raw variants keep TechnicalDetails wrapper) |
| Gallery connection error | `export/gallery_window.rs:319` | `StatusMessage::legacy(e.to_string())` | `StatusMessage::localized(hub_error_message(&e))` |
| Gallery task error | `export/gallery_window.rs:384` | `StatusMessage::legacy(e.to_string())` | `StatusMessage::localized(hub_error_message(&e))` |

**Reverted after review:** The `library/feedback.rs` change (replacing `show_message_error(ErrorFeedbackChangeVisible, &e)` with `hub_error_message`) was reverted. It removed the operation wrapper and changed the stable log identifier, which requires explicit design authorization. The base behavior is retained.

**Intended text changes (documented for review):**

1. **Shared-projects/members Hub errors (`project_problem_text`):** The base rendered `ProjectProblem::Raw(String)` via `MessageId::TechnicalDetails` ("Technical details: { $technical-details }"), where the stored string was `to_hub_error(e).to_string()` (the full `HubError::Display` output). The new code stores the structured `HubError` and renders via `hub_error_message()` for structured variants, producing the same English text without the redundant "Technical details:" prefix (e.g., `hub-error-key-refused` = "The Hub does not accept the key of this computer any more. Connect it again"). For raw-only variants (`HubError::Local`, `HubError::Connection` with `ConnectionProblem::Raw`), the render function retains the `MessageId::TechnicalDetails` wrapper, preserving the base English output byte-for-byte.

2. **Gallery window Hub errors (`gallery_window.rs`):** The base used `StatusMessage::legacy(e.to_string())`, storing the raw `HubError::Display` string with no wrapper. The new code uses `StatusMessage::localized` with `hub_error_message()`, producing byte-identical English output for every variant. Structured variants gain re-rendering on language change; raw-only variants (`HubError::Local`, `ConnectionProblem::Raw`) format to the same raw string as before since their `hub-error-*` messages are `{ $technical-details }`.

3. **Feedback visibility error (`feedback.rs`):** No change in this increment. The base `show_message_error(ErrorFeedbackChangeVisible, &e)` path is retained. Mapping this path to structured Hub messages would lose the operation wrapper ("Failed to change what visitors see") and change the stable log identifier, which requires explicit design authorization. Deferred.

### 3.3 Remaining raw display call sites (deferred)

| Call site | File:Line | Origin | Reason deferred |
|---|---|---|---|
| `import_raw_error` | `import/view.rs:55` | R | Intentional raw path for unstructured diagnostics; correct as-is |
| Profile import missing-item | `settings/profiles.rs:465` | R | Migrated 2026-12-29 (profile-path-problems increment): services `MissingPathProblem` descriptor (`settings_profile.rs`) with stable `MissingPathKind::key()`; app maps via `missing_path_problem_status` (`settings/profiles.rs:526`) to `MessageId::ProfileImportMissingPath` (`profile-import-missing-path`, select over 8 kind keys + raw `path`); app-owned labels localized, user paths raw; byte-identical English pinned by services and app tests |
| Print printer enumeration | `print.rs:722` | R | OS/printer diagnostic; migrated to the localized generic wrapper `ErrorPrinterList` (`error-printer-list`) with the raw diagnostic as `technical-details` (2026-12-29 printer-error slice) |
| `app.rs:1534` placeholder | `app.rs:1534` | — | Empty string placeholder; not an error display |
| Catalog error displays in feedback.rs | `feedback.rs:230,278,302,322,373` | M | Bare `CatalogError` (not wrapped in ServiceError); needs catalog error mapper |
| `FailedFile.reason` displays | `import.rs:320`, `library/view/removing.rs:266`, `library/missing_files.rs:232`, `library/pairs.rs:159`, `library/sidecar_writer.rs:251,286,464` | P/R | Persisted raw strings; correct as technical details; structural fix requires services-side descriptor change |
| 4 wrapper-excluded ServiceError variants (`Io`, `Xmp`, `Print`, `Chart`; `ServiceError::Image`, `ServiceError::Merge`, `ServiceError::Catalog`, `ServiceError::Template`, and `ServiceError::People` are partially or fully mapped — see sections 1.2.1, 1.2.2, 1.6.1, and 1.9.1) | Various | T/M | Re-verified with exact file:line evidence in section 1.7.2 (2026-12-29 people-error increment): raw fallback already correct for `Io`; flattened/log-only before display for `Xmp`; legacy raw/fixed-ID display paths for `Print`; existing separate mapper for `Chart`; not claimed as mapped |
| 14 UI-only-excluded ServiceError variants (`NoPlayer`, `Profile`, `Theme`, `PrintPdf`, `CommentNotFound`, `CommentConflict`, `Plugin`, `CameraNotRecorded`, `CameraPhotosMissing`, `NothingToReplace`, `UnreadSidecar`, `TooLargeToEnlarge`, `CannotExportDngFromNonRaw`, `PreviewTooLarge`) | Various | S/M | No mapper-routed UI display path (fixed-ID wrappers, legacy raw rendering, report-string flattening, log-only, or own separate mapper); raw Display/log preserved; documented in section 1.7 |
| ~20 unmapped CatalogError variants | Various | S/M | Need new MessageId entries; separate increment |
| CoreError displays; excluded ImageError variants and `ImageError::Raw` through ServiceError::Image; `MergeError::Cancelled` | Various | S/M/T | CoreError app-boundary mapper does not exist yet; separate increment. Seven ImageError variants are mapped (section 1.2.1) and eleven MergeError variants plus the `MergeError::Image` delegation (section 1.2.2); excluded ImageError variants, Raw-through-ServiceError::Image, and MergeError::Cancelled keep the raw fallback |

### 3.4 Catalog-recovery window error routing (2026-12-29 recovery-error increment)

Scope: `crates/lumenark-app/src/backup_window/recovery.rs`, plus the shared `BackupErrorInfo` descriptor in `backup_window.rs`, the `RecoveryReason` registry entry (`localization/messages.rs:107`), and the `recovery-reason` message (`locales/en.ftl:79`). Strict UI-only filter; byte-identical English output proven by the tests in `recovery.rs` (`replacing_errors_route_through_the_kind_table_byte_identically`, `unmapped_replacing_errors_keep_the_raw_fallback_byte_identically`).

**Changed — `finish_replacing` Err arm (site 1).** Was `Err(e) => failed(e.to_string(), None)`, flattening the `TaskError` to a raw string. The two producers of `TaskResult::DamagedReplaced` — `move || backups.use_repaired(&report)` (`recovery.rs:283`) and `move || backups.start_empty()` (`recovery.rs:289`) — return `Result<_, ServiceError>` (services `backup/recovery.rs:76,96`), and `tasks.rs` `run` boxes the error unflattened (`result.map_err(TaskError::from)`, `tasks.rs:231`), so the variant identity is still available at `finish_replacing` (`recovery.rs:188`, Err arm `:207-211`). It now routes through `BackupErrorInfo::from_task(BackupOperation::Recovery, e.as_ref())` — the same `TaskError` → `ServiceError` downcast pattern as `backup_window.rs:134-153` — and renders through the new `BackupOperation::Recovery` (`backup_window.rs:87`) → `MessageId::RecoveryReason` (`backup_window.rs:198`) kind table. `Step::Failed.reason` changed from `String` to `BackupErrorInfo` (`recovery.rs:50`) so the failure is kept as a neutral descriptor and re-rendered in the active catalog instead of caching English text; `ui_reason`/`ui_failed` render `reason.text(localization)` (`recovery.rs:377`, `:519`).

**Byte-identity mechanism and design choice.** The previous display was the old `recovery-reason` pattern, exactly `Details: { $technical-details }` around `e.to_string()`. The message is now a `{ $kind }` select (`en.ftl:79-88`) whose every branch keeps the `Details: ` wrapper and whose branch texts equal the mapped variants' `Display` (the same stable kind keys as the `backup-error-*` tables), and whose `*[raw]` branch is `Details: { $technical-details }`. Mapped variants (`ServiceError::{RestoreFromItself, BackupMissing, DamagedCopy}` and `ServiceError::Catalog(CatalogError::{UnsupportedVersion, NotFound, InUse, Damaged})`) render byte-identically through their kind branches; every unmapped variant (other `ServiceError` variants, bare `CatalogError`, `JoinError` panic reports) keeps the raw fallback with `details = e.to_string()`, byte-identical. Design choice documented: the existing `RecoveryReason` message ID was reused (converted to a kind select) rather than routing through `service_error_message` or adding a new message ID, because that is the minimal change that preserves the window's existing display structure (same message, same `ui_reason` helper, same weak-label rendering) and adds zero new registry IDs; `service_error_message` maps variants to dedicated messages without the legacy `Details: ` wrapper, which would change the English output. Registry impact: `RecoveryReason`'s registered argument shape changed from `[TECHNICAL_DETAILS]` to the five kind-table arguments (`messages.rs:107`); the registry/en.ftl 1:1 audit remains exact (2,628/2,628 unique IDs, 0 added, 0 removed, 1 modified message).

**Verified and left raw — `finish_repair` Err arm (site 2).** Reachability verified against the code, not trusted from research. `TaskResult::CatalogRepaired` has exactly one producer, `Choice::Repair` (`recovery.rs:273`): `let work = move || Ok(backups.repair());` — `Backups::repair` returns `RepairOutcome`, not a `Result` (services `backup/recovery.rs:49`), so the closure's `Result<RepairOutcome, ServiceError>` is always `Ok`. In `tasks.rs` `run` (`tasks.rs:218-235`) the `Ok(result)` arm (`:231`) therefore always yields `Ok`; the only `Err` reaching `finish_repair` (`recovery.rs:154`) comes from `:232` `Err(e) => Err(e.into())`, where `e` is the `JoinError` of `spawn_blocking` (`:227`) — task-infrastructure panic reporting (comment at `:229`). Panic diagnostics are origin-R and stay raw: the arm now uses `BackupErrorInfo::raw(BackupOperation::Recovery, e.as_ref())` (`recovery.rs:180-184`), which performs no downcast and renders the raw branch byte-identically.

**Already correct, unchanged:**

- `finish_catalog_check`'s Err arm (`recovery.rs:136-139`) is log-only (`tracing::warn!` at `:137`, the error is discarded to `None`) — stays raw, byte-identical.
- The `Ok(RepairOutcome::Failed { reason, backup })` arm (`recovery.rs:175`): services `repair()` already flattened the error into `reason: e.to_string()` (services `backup/recovery.rs:69`), so the variant identity is lost before the app boundary; it keeps the raw branch via `raw_reason` (`recovery.rs:342`), byte-identical. Recorded as candidate work for the services-side descriptor increment. **Superseded by section 3.4.1** (2026-12-29 recovery-descriptors increment): the reason now crosses the boundary structured.
- The catalog damage text (`find_damage` → `Option<String>`, origin R) rendered in `ui_damaged` keeps the raw branch via `raw_reason`, byte-identical. **Superseded by section 3.4.1**: `find_damage` now returns the `CatalogError` itself and `ui_damaged` routes it through the kind table.
- `ui_lost_files` raw path rendering, `RepairReport` structured args, and all other windows are untouched.

### 3.4.1 Catalog-recovery descriptors across the service boundary (2026-12-29 recovery-descriptors increment)

Scope: the two producers that flattened structured errors into English strings before the app boundary — `lumenark-catalog` `find_damage` (`crates/lumenark-catalog/src/repair.rs`) and `lumenark-services` `Backups::repair` / `Backups::damage` (`crates/lumenark-services/src/backup/recovery.rs`) — plus their app call sites in `crates/lumenark-app/src/backup_window/recovery.rs`, `backup_window.rs`, and `tasks.rs`. This is the services-side descriptor increment that section 3.4 recorded as candidate work. Phase 0 persistence/contract check: CLEAR — the reasons are in-memory only (verified: nothing persisted, no MCP repair/recovery tools, no Hub/settings exposure), so no append-only migration is needed; Hub API and MCP stay English.

**Changed — `find_damage` signature.** `Result<Option<String>, CatalogError>` → `Result<Option<CatalogError>, CatalogError>`: `Ok(Some(e))` carries the actual `CatalogError` that proves the damage (was `Ok(Some(e.to_string()))`); `Ok(None)` (intact / `UnsupportedVersion`) and `Err(e)` (no-access) arms are unchanged. `CatalogError` is unchanged, so every `Display` stays byte-identical. Its internal caller in `salvage` keeps the previous error value byte-identical: `Some(damage) => Err(CatalogError::Damaged(damage.to_string()))` — returning the bare error would change the Display from `The catalog is damaged: {e}` to `{e}` on the `RepairOutcome::Failed` display path, so the `Damaged` wrapper around the underlying error's Display text is retained (the kind table treats `catalog-damaged` as a structured wrapper with a raw payload, per the PR #323 design).

**Changed — services boundary.** `Backups::damage()` returns `Result<Option<CatalogError>, ServiceError>` (pass-through of `find_damage`); `RepairOutcome::Failed` carries `reason: ServiceError` instead of `reason: String` (`Backups::repair`'s `Err(e)` arm is now `Failed { reason: e, .. }`, was `reason: e.to_string()`). `ServiceError` is unchanged, so `Display` stays byte-identical.

**Changed — app call sites.** `TaskResult::CatalogChecked.result` is `Result<Option<CatalogError>, TaskError>` (`tasks.rs`); `Recovery.damage` is `Option<CatalogError>`; `finish_catalog_check` logs via the unchanged `Display` (`tracing::error!(%damage, ...)`, byte-identical log output). `ui_damaged` routes the `CatalogError` through `BackupErrorInfo::from_catalog(BackupOperation::Recovery, …)` (was `raw_reason` on the flattened string); the Show-backups choice routes it through `BackupErrorInfo::from_catalog(BackupOperation::CatalogOpenProblem, …)` (was `from_check` on the flattened string; the now-unused `from_check` constructor was removed). `finish_repair`'s `RepairOutcome::Failed` arm routes the `ServiceError` through `BackupErrorInfo::from_task(BackupOperation::Recovery, &reason)` (was `raw_reason` on the flattened string) — the same downcast pattern as `finish_replacing`. Unmapped variants keep the raw `RecoveryReason` + technical-details branch; the no-damage-value case keeps the previous empty raw rendering via `raw_reason(String::new())`.

**Byte-identity evidence.** New app tests in `backup_window/recovery.rs`: `repair_failures_route_through_the_kind_table_byte_identically` (mapped `RestoreFromItself` / `Catalog(Damaged)` and unmapped `PhotoMissing` / `Catalog(Io)` `ServiceError` reasons render exactly `Details: {Display}`) and `catalog_damage_routes_through_the_kind_table_byte_identically` (mapped `Damaged` and unmapped `NameExists` / `Io` `CatalogError` values render exactly `Details: {Display}` under Recovery and `The catalog cannot be opened: {Display}` under CatalogOpenProblem), alongside the existing PR #323 tests. No registry or en.ftl change: 0 IDs added, 0 removed, 0 modified.

### 3.5 Library residual literals (2026-12-29 library-residuals increment)

Scope: two residual-literal fixes in `crates/lumenark-app/src/library/` identified by a scoped read-only audit (parent session), on the base `origin/main` @ `f383c94`. Strict UI-only; Hub API and MCP stay English; no stored or persisted data changed; no cross-crate `Display` contract changed; the general arbitrary-`ServiceError` raw display path in the comment editor is untouched.

**Fix 1 — conflict-window color label (`library/shared_projects/conflicts.rs`).** `value_text`'s `SharedField::Color` arm manually capitalized the stored color name for display. Canonical keys now render through the existing `MessageId::LibraryColorLabel` (`library-color-label` select) with the raw stored key as the `color` argument, mirroring `library/filter.rs` `ui_label_button_localized`. Guard: `ColorLabel::from_name(text)`. The "mine" side always carries canonical keys (`photo_value` uses `ColorLabel::as_str()`), but the "theirs" side is stored as raw, unvalidated Hub JSON in `hub_conflicts` (`hub_sync.rs` `receive_value` inserts the raw `SharedChange`; `ColorLabel::from_name` validation only happens later in `apply_photo_value`), so a non-canonical key from a non-validating peer can reach the display. Such keys keep the previous manual-capitalization fallback byte-identically, because the message's select would otherwise fall through to its `*[magenta]` default branch and show the wrong color. All seven canonical keys (red/orange/yellow/green/blue/purple/magenta) are covered by the select. Exact-English test: `test_value_texts` now asserts all seven canonical keys render "Red"…"Magenta", plus the unknown-key ("crimson" → "Crimson") and empty-key fallbacks. No registry or en.ftl change.

**Fix 2 — app-created "catalog is not open" error (`library/comments.rs`).** `load_comments` constructed `ServiceError::InvalidParameter("the catalog is not open")` when no catalog is open; the editor stored `error.to_string()` and rendered it raw. Verified against the code: the displayed string is the full `Display` output "Invalid parameter: the catalog is not open" (thiserror `#[error("Invalid parameter: {0}")]` in services `error.rs`), not the bare literal. Per the parent session's direction, the case now renders through the EXISTING generic wrapper `MessageId::ErrorInvalidParameter` (`error-invalid-parameter` = "Invalid parameter: { $technical-details }", mapped in PR #314) with the raw literal as the `technical-details` argument — rendered output byte-identical, zero new MessageIds. Mechanism: the wrapper is formatted at construction in `load_comments` with the app's `Localizer` and stored via the new `CommentEditor::load_app_error` (which shares the extracted `prepare_load` state handling with `load`). Construction-time formatting matches the neighboring code: every error of this editor is stored as text (`error: Option<String>`) and none re-renders on a language change, so re-render behavior is preserved exactly; storing id+args instead would have required restructuring the general raw path, which is out of scope. The general arbitrary-`ServiceError` raw display path (`load`'s `Err` arm and the colored-label render) and the cross-crate `Display` contract are unchanged. Exact-English tests: `app_created_catalog_error_renders_byte_identically` asserts the wrapper rendering equals both the expected string and the previous `ServiceError::InvalidParameter(...).to_string()` output; `app_error_is_keyed_by_photo_like_a_load` covers the state handling. No registry or en.ftl change.

**Excluded (owner decision pending):** the keyword editor placeholder "Places/Italy" at `library/details.rs:334` stays raw (format-example hints were deliberately kept raw in an earlier increment). The six design-clearance items from the audit (including the comment editor's general raw `ServiceError` display path) remain deferred. Registry: 2,630 → 2,630 (0 added, 0 removed, 0 modified; `messages.rs` and `en.ftl` unchanged).

## 4. Persisted/contract data (must not rewrite)

| Data | Location | Format | Notes |
|---|---|---|---|
| `StoredProblem.reason` | `import/jobs.rs:371` | JSON string | Persisted import-job failure reasons; text only, variant identity lost |
| `StoredImportJob.problem` | `import/jobs.rs:48` | JSON string | Persisted whole-job failure reason |
| `ImportFileState::Failed.reason` | `import/jobs.rs:267` | JSON string | Persisted per-file failure reason in journal |
| `ImportFileResult.failed_sidecars` etc. | `import/jobs.rs:354-366` | JSON strings | Persisted sidecar/comment/removal problems |
| `ImportFileResult.foreign_edits` | `import/jobs.rs:357` | JSON `Vec<String>` | Application names ("Lightroom or Camera Raw", "darktable", etc.) |
| Export queue failure strings | `export/queue.rs:29` | Catalog TEXT | Stored queue failure strings (noted in tasks.md log) |
| Gallery photo label | catalog | Catalog TEXT | Catalog-persisted gallery photo label (kept byte-identical via `stored_label`) |
| Built-in preset names/descriptions | services | Serialized | Services-owned stored data |
| Codec-registry guidance | core/services | Provider-owned | Shared with out-of-scope Codecs settings page |
| Camera contract values | tether | Protocol | Camera/product contract values |
| Plugin-provided content | plugin | Plugin-controlled | Manifest name/description/author/license, parameter names, etc. |
| `'Computer'` attribution fallback | `settings/hub_settings.rs` | Persisted/sent | Attribution data, not UI prose |

**Rule:** None of these may be rewritten. Existing stored formats remain readable. If neutral descriptors are required for any of these, an append-only migration/version with an explicit upgrade path must be designed first.

## 5. Summary counts

| Metric | Count |
|---|---:|
| Error types inventoried across 7 crates | ~15 enum/struct types |
| Total error variants classified | ~250+ |
| Variants already mapped to MessageId | ~155 (Hub: 18, AI: ~25, Plugin: 8, Service: 64, ImageError: 7, MergeError: 11, CatalogError: 12, CoreError: 6, PeopleError: 1, CustomMetadata: 5, Backup: ~6, Tether: ~5, Chart: 4, Codec: ~10) |
| Variants classified but not yet mapped | ~95 |
| Generated English string producers in services | ~200+ sites |
| Persisted/contract data fields | ~10 |
| App display call sites fixed in this increment | 6 |
| App display call sites remaining (deferred) | ~30+ |

## 6. Recommended parent splitting

The full row (tasks.md line 145) is too large for one coherent PR. Recommended splits:

1. **Done (PR #308):** Inventory document + Hub error display path fixes (6 call sites)
2. **Done (PR #309):** Extend `service_error_message` for 20 structured ServiceError variants (camera, import/job, file operations/backup/destination)
3. **Done (PR #314):** Extend `service_error_message` for 36 ServiceError variants under the **UI-only filter** — only variants with a verified mapper-routed UI display path (exact app file:line recorded in 1.7.1; set revised from 43 after two independent re-reviews found seven without a mapper-routed UI display path); mixed variants keep raw payloads as identified technical details; 14 variants without a mapper-routed UI path explicitly excluded with raw Display/log preserved; 9 variants domain-deferred (8 transparent wrappers + `Template(CoreError)`)
4. **Done (PR #317):** Add `image_error_message` mapper for 7 UI-displayed ImageError variants under the **UI-only filter** and wire the `ServiceError::Image` delegation arm — only variants with a verified mapper-routed UI display path (exact app file:line recorded in 1.2.1); mixed variants keep raw payloads as identified technical details; 14 variants without a mapper-routed UI path explicitly excluded with raw Display/log preserved; Raw mapped in the mapper for the follow-up Merge PR but kept on raw fallback through ServiceError::Image
5. **Done (this PR):** Add `merge_error_message` mapper for 11 UI-displayed MergeError variants under the **UI-only filter** and wire the `ServiceError::Merge` delegation arm — every MergeError variant except `Cancelled` is mapper-routed at `library/merge_window.rs:213` (exact app file:line recorded in 1.2.2); file-name payloads pass the file name only (`merge.rs:101-103`) to stay byte-identical; `MergeError::Image` delegates to `image_error_message` so Raw and Io render localized through the verified Merge first-phase path; `Cancelled` explicitly excluded (the app guard at `merge_window.rs:210-212` shows `StatusMergingStopped` instead) with raw Display/log preserved
6. **Next:** Add app-boundary mappers for any remaining CatalogError variants and re-examine XmpError/PrintError only if a mapper-routed UI display path is ever found (both re-verified as excluded in section 1.7.2: XmpError flattened/log-only before display, PrintError legacy raw/fixed-ID only); the remaining wrapper exclusions (`Io`, `Xmp`, `Print`, `Chart`) are documented in section 1.7.2
7. **Done (this PR):** Services-side descriptor conversion for trash.rs generated strings (22 sites + 1 Raw fallback) — `TrashProblem` enum with stable keys, byte-identical Display, app-boundary Fluent mapping via `problem-kind` selects; Phase 0 persistence check CLEAR (section 2.1.1)
8. **Next:** Services-side descriptor conversion for import/job FailedFile.reason — requires append-only persistence migration
9. **Next:** Services-side descriptor conversion for develop/validation.rs and other generated English producers (layer_template.rs done in the 2026-12-29 templatefile-kind increment — see section 1.7.3)
10. **Final:** All-area literal/cache audit (tasks.md line 146) — separate row

//! Application layer for Lumenark: import, edit, and export workflows.
//!
//! Every frontend (desktop, and later CLI and MCP) goes through this crate, so
//! behavior and safety checks are the same everywhere. It has no UI
//! dependencies. See ADR-011.

mod add_ons;
mod ai;
mod backup;
mod color_profiles;
mod develop_commands;
mod develop_preset;
mod edit_copy;
mod error;
mod export;
mod export_batch;
mod export_preset;
mod export_queue;
mod history;
mod import;
mod layer_template;
mod layers;
mod lens_profiles;
mod library;
mod look_library;
mod mask_moves;
mod metadata;
mod open_photo;
mod pen_pressure;
mod people;
mod plugins;
mod preset_store;
mod preview;
mod profile_check;
mod ready_photos;
mod render_job;
mod repair_search;
mod repairs;
mod session;
mod settings_profile;
mod starting_detail;
mod starting_lens;
mod step_name;
#[cfg(unix)]
mod tethering;
pub mod theme;
mod thumbnails;
mod upright;
mod validation;
mod video_player;

pub use add_ons::{AddOnKind, AddOns, MissingAddOn, RestoredAddOns};
pub use ai::{BuiltinDenoiseProvider, OnnxProvider};
pub use backup::{
    AppFiles, BackupFile, BackupInterval, BackupKind, BackupSettings, Backups, RestoreReport,
    RestoredSettings,
};
pub use develop_commands::{
    DevelopCommand, DevelopCommandOutcome, LayerParameter, NewLayer, apply_develop_command,
    apply_develop_command_detailed,
};
pub use develop_preset::{CopiedAdjustments, DevelopPreset, rename_develop_preset};
pub use edit_copy::{
    CopiedEdits, DevelopPresetOutcome, EditChange, apply_develop_preset,
    apply_develop_preset_detailed, change_edit_graph, change_edits, copy_edits,
};
pub use error::ServiceError;
pub use export::{
    ExportJob, ExportOutcome, OverwritePolicy, export_image, export_image_with_policy,
};
pub use export_batch::{
    BatchExportReport, ExportBatch, ExportItem, ExportProgress, ExportRun, PhotoExport,
    export_names,
};
pub use export_preset::{ExportPreset, builtin_presets, find_export_preset, rename_export_preset};
pub use export_queue::{ExportQueueFile, StoredPhoto, StoredQueue};
pub use history::History;
pub use import::{
    CameraFileIdentity, Destination, DuplicateAction, FailedFile, ImportCandidate,
    ImportComparison, ImportFileResult, ImportFileState, ImportJob, ImportJobRun, ImportJobState,
    ImportJobStore, ImportOptions, ImportOutcome, ImportPreset, ImportProgress, ImportReport,
    ImportScan, ImportSource, ImportStep, ImportedPhoto, LibraryMatch, LoadedImportJobs, MatchKind,
    NewPhotoOptions, PhotoLook, RemovingStep, ScanOptions, ScanUpdate, StartingEdits, StoredCamera,
    StoredDestination, StoredDuplicate, StoredImportFile, StoredImportJob, StoredImportOptions,
    StoredImportSource, StoredPath, StoredProblem, StoringStep, UsbCamera, WatchOptions,
    WatchUpdate, WatchedFolder, find_devices, is_on_camera, parse_keywords,
    read_missing_descriptions,
};
pub use layer_template::{
    LAYER_TEMPLATE_EXTENSION, LayerTemplate, MaskDoubt, PlacedLayers, TemplateImportReport,
    TemplateJob, TemplateReport, TemplateSearch, add_placed_layers, export_templates,
    finish_template, import_templates,
};
pub use layers::{
    add_brush_stroke, add_layer, add_mask_component, clear_brush_strokes, duplicate_layer,
    extend_brush_stroke, group_layers, move_layer_to, move_mask, remove_layer,
    remove_mask_component, rename_layer, reorder_layer, set_effect_value, set_layer_adjustments,
    set_layer_blend_mode, set_layer_color_tag, set_layer_enabled, set_layer_opacity,
    set_mask_component_combine, set_mask_component_shape, set_mask_density,
    set_mask_edge_smoothness, set_mask_feather, set_mask_inverted, ungroup_layers,
};
pub use lens_profiles::{
    CheckedLensProfiles, LensProfileImportReport, LensProfileLibrary, MAX_INPUT_BYTES,
    MAX_LIBRARY_FILES, MAX_LIBRARY_XML_BYTES, MAX_XML_BYTES,
};
pub use library::{
    FileSearch, FileSearchReport, FoundSimilar, KeywordPathOutcome, Library, NewTime, Pair,
    PairChoice, Pairs, PerceptualHashReport, SeparateReport, SimilarGroup, SimilarNewPhoto,
    SimilarPhoto, SystemTrash, TimeChange, TrashFailure, TrashMover, TrashReport, UndoneStep,
    calculate_perceptual_hashes, can_use_file_of, combine_pairs, find_missing_files, find_pairs,
    find_similar_photos, missing_photos, parse_library_query, separate_pairs,
};
pub use look_library::{CheckedLook, ImportedLook, LookFileKind, LookLibrary, LookPreviews};
pub use lumenark_catalog::HistoryEntry;
pub use lumenark_core::{PhotoFilter, Place, SmartRule};
pub use lumenark_image::{
    BitDepth, EncodeOptions, OutputColor, Renderer, effect_problem, look_file_problem,
};
pub use lumenark_plugin::{Manifest, Parameter, ParameterKind, Plugin, PluginError};
#[cfg(unix)]
pub use lumenark_tether::{
    CameraInfo, FoundCamera, Setting, SettingKind, TetherError, check_library,
};
pub use metadata::{
    CustomMetadataBatchReport, CustomMetadataFailure, CustomMetadataFailureKind,
    DevelopReimportPreview, DevelopReimportPreviewReport, ReimportReport, SavedSidecars,
    SidecarNaming, SidecarReport, SidecarSettings, apply_custom_metadata_template,
    create_custom_field, create_custom_template, custom_field_definitions, custom_field_values,
    custom_metadata_projection, custom_metadata_templates, delete_custom_field,
    delete_custom_template, fill_custom_field_values, preview_develop_reimport, reimport_sidecars,
    reimport_sidecars_confirmed, rename_custom_field, rename_custom_template, save_sidecars,
    set_custom_field_values, write_sidecars,
};
pub use open_photo::{LoadedPhoto, load_photo, open_image, open_loaded, photo_path, read_photo};
pub use pen_pressure::{PenFactors, PenSettings, PressureUse};
pub use people::{FoundPeople, PeopleSearch};
pub use plugins::{InstalledPlugin, Plugins, UnusableFile, new_effect};
pub use preset_store::{Preset, PresetStore, PresetStoreError};
pub use preview::{
    DEFAULT_JPEG_QUALITY, DEFAULT_PREVIEW_EDGE, EncodedPreview, MAX_PREVIEW_BYTES,
    MAX_PREVIEW_EDGE, MAX_THUMBNAIL_BYTES, PreviewFormat, PreviewJob, PreviewOptions,
    validate_encoded_preview,
};
pub use profile_check::ProfileCheck;
pub use ready_photos::{Candidate, ReadyPhotos};
pub use render_job::{PhotoKey, RenderJob};
pub use repair_search::{
    CopiedRepairs, FoundRepairs, RepairCopy, RepairCopyJob, RepairCopyReport, RepairSearch,
    add_found_repairs, finish_repair_copy,
};
pub use repairs::{
    RepairPlace, RepairSettings, add_repair, clear_repairs, find_other_source, middle_of,
    move_repair, move_repair_source, remove_repair, set_repair_settings,
};
pub use session::{ImageSession, LensChoice, Shown, SubjectSearch};
pub use settings_profile::{
    PROFILE_EXTENSION, SettingsProfile, free_profile_name, set_default_profile,
};
pub use starting_detail::use_starting_detail;
pub use starting_lens::use_starting_lens;
pub use step_name::step_names;
#[cfg(unix)]
pub use tethering::{
    ConnectedCamera, LiveFrame, SessionFolder, SessionSubfolders, Tethering, setting_text,
};
pub use thumbnails::{LAYER_THUMBNAIL_SIZE, THUMBNAIL_SIZE, Thumbnails};
pub use upright::UprightSearch;
pub use validation::validate_develop_preset;
pub use video_player::play_video;

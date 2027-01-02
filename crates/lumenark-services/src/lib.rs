//! Application layer for Lumenark: import, edit, and export workflows.
//!
//! Every frontend (desktop, and later CLI and MCP) goes through this crate, so
//! behavior and safety checks are the same everywhere. It has no UI
//! dependencies. See ADR-011.

mod add_ons;
mod ai;
mod api_keys;
mod app_folders;
mod assistants;
mod backup;
mod credentials;
mod develop;
mod error;
mod export;
mod hub;
mod import;
mod library;
mod metadata;
mod open_photo;
mod places;
mod preset_store;
mod preview;
mod print;
mod problem_report;
mod ready_photos;
mod render_job;
mod settings_profile;
#[cfg(unix)]
mod tethering;
pub mod theme;
mod thumbnails;
mod video_player;

pub use add_ons::{
    AddOnFailure, AddOnKind, AddOns, CheckedLensProfiles, CheckedLook, ImportedLook,
    InstalledPlugin, LensProfileImportReport, LensProfileLibrary, LookFileKind, LookLibrary,
    LookPreviews, MAX_INPUT_BYTES, MAX_LIBRARY_FILES, MAX_LIBRARY_XML_BYTES, MAX_XML_BYTES,
    MissingAddOn, Plugins, ProfileCheck, RestoredAddOns, UnusableFile, missing_add_ons, new_effect,
};
pub use ai::{
    AiSettings, BuiltinDenoiseProvider, DownloadedModel, MAX_AI_FAILURES, ModelDownloadHandle,
    OnnxProvider, available_models, build_consent, download_offered_model, photo_for_ai,
    suggest_keywords,
};
pub use api_keys::{ApiKeyStore, SavedKey};
pub use app_folders::{IS_DEVELOPMENT, app_folders};
pub use assistants::{AssistantChange, AssistantImport, AssistantSettings, AssistantWatch};
pub use backup::{
    AppFiles, BackupFile, BackupInterval, BackupKind, BackupSettings, Backups, RepairOutcome,
    RestoreReport, RestoredSettings, UsableBackup, back_up_before_update,
};
pub use credentials::{
    BUNDLED_TRUST_LIST_DATE, ContentCredentialsSettings, Credentials, CredentialsState,
    IngredientCredentials, IngredientState, SignatureState, TRUST_LIST_BASE_URL, TrustListUpdate,
    TrustListUpdateError, TrustLists, bundled_trust_lists, has_credentials, read_credentials,
    remove_stored_trust_lists, trust_lists, update_trust_lists,
};
pub use develop::{
    ChartSearch, ChartUse, CopiedAdjustments, CopiedEdits, CopiedRepairs, DenoiseJob,
    DenoisedPhoto, DevelopCommand, DevelopCommandOutcome, DevelopPreset, DevelopPresetOutcome,
    DodgeBurn, EdgeArea, EdgeSearch, EdgeSettings, EditChange, EnlargeViewJob, EnlargedView,
    FoundMask, FoundPeople, FoundRepairs, History, HistoryChangeDescriptor, HistoryPartDescriptor,
    HistoryStepDescriptor, ImageSession, LAYER_TEMPLATE_EXTENSION, LayerChangeDescriptor,
    LayerParameter, LayerTemplate, LensChoice, LightChange, LightSliderKind, MAX_PARTS, MaskDoubt,
    MaskImageProblem, MaskSearch, MergeProgress, MergedPhoto, NetworkProgress, NewLayer,
    PenFactors, PenSettings, PeopleSearch, PlacedLayers, PressureUse, RepairCopy, RepairCopyJob,
    RepairCopyReport, RepairPlace, RepairSearch, RepairSettings, Retouch, Shown,
    SimilaritySettings, SkySearch, SubjectSearch, TemplateFileKind, TemplateImportReport,
    TemplateJob, TemplateReport, TemplateSearch, Tones, UprightSearch, WantedMask,
    add_brush_stroke, add_found_mask, add_found_repairs, add_layer, add_mask_component,
    add_placed_layers, add_repair, apply_develop_command, apply_develop_command_detailed,
    apply_develop_preset, apply_develop_preset_detailed, change_edit_graph, change_edits,
    clear_brush_strokes, clear_repairs, copy_edits, duplicate_layer, export_templates,
    extend_brush_stroke, find_other_source, finish_repair_copy, finish_template, group_layers,
    import_templates, merge_photos_to_hdr, merge_photos_to_panorama, middle_of, move_layer_to,
    move_mask, move_repair, move_repair_source, read_edits, remove_layer, remove_mask_component,
    remove_repair, rename_develop_preset, rename_layer, reorder_layer, set_edge_settings,
    set_effect_value, set_layer_adjustments, set_layer_blend_mode, set_layer_color_tag,
    set_layer_enabled, set_layer_opacity, set_mask_component_combine, set_mask_component_shape,
    set_mask_density, set_mask_edge_smoothness, set_mask_feather, set_mask_inverted,
    set_repair_settings, start_color_stroke, start_edge_stroke, step_descriptors, ungroup_layers,
    use_starting_detail, use_starting_lens, validate_develop_preset,
};
pub use error::ServiceError;
pub use export::{
    BatchExportReport, BuiltinExportPreset, BuiltinExportPresetKind, ExportBatch,
    ExportDestination, ExportFiles, ExportItem, ExportJob, ExportOutcome, ExportPreset,
    ExportProgress, ExportQueueFile, ExportRun, ExportTargets, LOGO_FOLDER, LOGO_FORMATS,
    OverwritePolicy, PhotoExport, StoredPhoto, StoredQueue, WatermarkPreview, add_logo,
    builtin_preset_descriptors, builtin_presets, export_image, export_image_with_policy,
    find_export_preset, font_families, logo_folder, preview_watermark, rename_export_preset,
    was_lossless,
};
pub use hub::{
    DeletedPhotos, Exchange, FeedbackNews, HubCheck, HubConnection, HubExchange, HubSetup,
    HubStatus, NewConnection, ProjectState, ProjectWatch, PublishProgress, PublishStatus,
    PublishWait, ReceivedFeedback, SyncError, SyncReport, WatchStatus, delete_received_photos,
    find_own_key, load_preview, preview_path, publish_estimate, shared_settings, sync_project,
};
pub use import::{
    AddedByImport, CameraCopy, CameraFileIdentity, Destination, DuplicateAction, FailedFile,
    ImportCandidate, ImportComparison, ImportFileResult, ImportFileState, ImportJob, ImportJobRun,
    ImportJobState, ImportJobStore, ImportOptions, ImportOutcome, ImportPreset, ImportProgress,
    ImportReport, ImportScan, ImportSource, ImportStep, ImportedPhoto, LibraryMatch,
    LoadedImportJobs, MatchKind, NewPhotoOptions, PhotoLook, RemovingStep, ScanOptions, ScanUpdate,
    StartingEdits, StoredCamera, StoredDestination, StoredDuplicate, StoredImportFile,
    StoredImportJob, StoredImportOptions, StoredImportSource, StoredPath, StoredProblem,
    StoringStep, SystemEjector, ThumbnailResult, UsbCamera, VolumeEjector, WatchOptions,
    WatchUpdate, WatchedFolder, cards_of, find_devices, is_on_camera, parse_keywords,
    read_missing_descriptions,
};
pub use library::camera_jpeg::open_camera_jpeg;
pub use library::{
    FaceHint, FileSearch, FileSearchReport, FoundSimilar, KeywordPathOutcome, Library,
    LibraryStepKind, NewTime, Pair, PairChoice, Pairs, PerceptualHashReport, PhotoDetails,
    PhotoHint, ProjectFolderCheck, ProjectPlace, SeparateReport, SharpPart, SimilarGroup,
    SimilarNewPhoto, SimilarPhoto, SystemTrash, TimeChange, TrashFailure, TrashMover, TrashProblem,
    TrashReport, UndoneStep, add_comment, calculate_perceptual_hashes, can_use_file_of,
    check_project_folder, combine_pairs, comment_projection, delete_comment,
    delete_comment_at_revision, edit_comment, edit_comment_at_revision, export_folders_inside,
    find_missing_files, find_pairs, find_similar_photos, list_comments, missing_photos,
    parse_library_query, photo_details, photo_hints, prepare_new_files, separate_pairs,
};
pub use lumenark_catalog::HistoryEntry;
pub use lumenark_core::{PhotoFilter, Place, SmartRule};
pub use lumenark_hub::{
    AddressProblem, CertificateInfo, Computer as HubComputer, ConnectionProblem, HubAddress,
    HubError, HubMember, HubProject, HubVersion, PairingCode, Share as HubShare,
    TrustedCertificate, split_port,
};
pub use lumenark_image::{
    BitDepth, EncodeOptions, OutputColor, Renderer, effect_problem, format_shutter_speed,
    look_file_problem,
};
pub use lumenark_people::PeopleError;
pub use lumenark_plugin::{
    Manifest, Parameter, ParameterKind, Plugin, PluginError, PluginErrorKind,
};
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
pub use places::place_name;
pub use preset_store::{Preset, PresetStore, PresetStoreError};
pub use preview::{
    DEFAULT_JPEG_QUALITY, DEFAULT_PREVIEW_EDGE, EncodedPreview, MAX_PREVIEW_BYTES,
    MAX_PREVIEW_EDGE, MAX_THUMBNAIL_BYTES, PreviewFormat, PreviewJob, PreviewOptions,
    validate_encoded_preview,
};
pub use print::{
    Alignment, CaptionCheck, CaptionOptions, CaptionText, ContactSheetOptions, LayoutTemplate,
    MM_PER_INCH, Orientation, PageSetup, PaperSize, PhotoSize, PicturePackageOptions, Placement,
    PrintBackend, PrintError, PrintJob, PrintPage, PrintPhoto, PrintPreset, PrintProgress,
    PrintRun, PrintSettings, PrintTarget, PrintTexts, PrinterInfo, RenderedPage,
    SingleImageOptions, builtin_print_presets, check_captions, find_print_preset,
    page_to_print_page, photos_to_enlarge, platform_backend, print_placements, render_pages,
    render_preview, write_pdf,
};
pub use problem_report::{
    CrashedSession, ProblemFacts, ProblemLog, ReportedSession, log_graphics_card, log_opened_photo,
    log_photo_to_open, problem_report,
};
pub use ready_photos::{Candidate, ReadyPhotos};
pub use render_job::{PhotoKey, RenderJob};
pub use settings_profile::{
    MissingPathKind, MissingPathProblem, PROFILE_EXTENSION, SettingsProfile, free_profile_name,
    set_default_profile,
};
#[cfg(unix)]
pub use tethering::{
    ConnectedCamera, LiveFrame, SessionFolder, SessionSubfolders, Tethering, setting_text,
};
pub use thumbnails::{LAYER_THUMBNAIL_SIZE, THUMBNAIL_SIZE, Thumbnails, compare_edits};
pub use video_player::{open_folder, play_video};

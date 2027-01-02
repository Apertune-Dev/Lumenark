//! Where the app keeps its files.

use std::path::PathBuf;

use lumenark_services::{AddOns, AppFiles, IS_DEVELOPMENT, LOGO_FOLDER, app_folders};

/// Files that backups contain in addition to the catalog.
pub(crate) fn backup_files() -> AppFiles {
    AppFiles {
        settings: settings_path(),
        presets: presets_path(),
        export_presets: export_presets_path(),
        import_presets: import_presets_path(),
        layer_templates: layer_templates_path(),
        settings_profiles: settings_profiles_path(),
        themes: themes_path(),
        add_ons: AddOns {
            looks: looks_path(),
            lens_profiles: lens_profiles_path(),
            plugins: plugins_path(),
            logos: default_catalog().with_file_name(LOGO_FOLDER),
        },
        color_profiles: default_catalog().with_file_name("color-profiles"),
    }
}

/// Location of the catalog.
pub(crate) fn default_catalog() -> PathBuf {
    app_folders()
        .map(|dirs| dirs.data_dir().join("default.lumcat"))
        .unwrap_or_else(|| PathBuf::from("lumenark.lumcat"))
}

/// Folder with the logs of the last sessions. Not in the catalog's folder, which can be synchronized.
pub(crate) fn logs_path() -> PathBuf {
    app_folders()
        .map(|dirs| dirs.data_local_dir().join("logs"))
        .unwrap_or_else(|| std::env::temp_dir().join("lumenark-logs"))
}

/// Folder with the files that others sent in shared projects, next to the catalog.
pub(crate) fn shared_files_path() -> PathBuf {
    default_catalog().with_file_name("shared")
}

/// Location of the photos that are not exported yet.
pub(crate) fn export_queue_path() -> PathBuf {
    default_catalog().with_file_name("export-queue.json")
}

/// The app was called Apertune before. Edits saved under that name are copied on the first
/// start, but not by development builds, which start without photos.
pub(crate) fn previous_catalog() -> Option<PathBuf> {
    if IS_DEVELOPMENT {
        return None;
    }
    let folders = directories::ProjectDirs::from("dev", "apertune", "apertune")?;
    Some(folders.data_dir().join("default.apcat"))
}

/// Folder with imported looks and camera profiles, next to the catalog.
pub(super) fn looks_path() -> PathBuf {
    default_catalog().with_file_name("looks")
}

/// Folder with imported lens profiles, next to the catalog.
pub(super) fn lens_profiles_path() -> PathBuf {
    default_catalog().with_file_name("lens-profiles")
}

/// Folder with the user's plugins, next to the catalog.
pub(super) fn plugins_path() -> PathBuf {
    default_catalog().with_file_name("plugins")
}

/// Folder with the user's languages, next to the catalog.
pub(crate) fn languages_path() -> PathBuf {
    default_catalog().with_file_name("languages")
}

/// Location of thumbnails in the user's cache directory.
pub(super) fn thumbnail_path() -> PathBuf {
    app_folders()
        .map(|dirs| dirs.cache_dir().join("thumbnails"))
        .unwrap_or_else(|| std::env::temp_dir().join("lumenark-thumbnails"))
}

/// Location of cached map tiles in the user's cache directory.
pub(crate) fn map_tile_cache_path() -> PathBuf {
    app_folders()
        .map(|dirs| dirs.cache_dir().join("map-tiles"))
        .unwrap_or_else(|| std::env::temp_dir().join("lumenark-map-tiles"))
}

/// Location of the settings in the user's configuration directory.
pub(super) fn settings_path() -> PathBuf {
    app_folders()
        .map(|dirs| dirs.config_dir().join("settings.json"))
        .unwrap_or_else(|| PathBuf::from("lumenark-settings.json"))
}

/// The configuration directory of this computer, where downloaded trust lists
/// are stored next to the settings. `None` if the user has no home folder.
pub(crate) fn config_dir() -> Option<PathBuf> {
    app_folders().map(|dirs| dirs.config_dir().to_path_buf())
}

/// Location of develop presets in the user's configuration directory.
pub(super) fn presets_path() -> PathBuf {
    app_folders()
        .map(|dirs| dirs.config_dir().join("presets.json"))
        .unwrap_or_else(|| PathBuf::from("lumenark-presets.json"))
}

/// Location of the user's export presets, next to the develop presets.
pub(super) fn export_presets_path() -> PathBuf {
    presets_path().with_file_name("export-presets.json")
}

/// Location of the user's print presets, next to the export presets.
pub(super) fn print_presets_path() -> PathBuf {
    presets_path().with_file_name("print-presets.json")
}

/// Location of the user's import presets.
pub(super) fn import_presets_path() -> PathBuf {
    presets_path().with_file_name("import-presets.json")
}

/// Location of the user's settings profiles.
pub(super) fn settings_profiles_path() -> PathBuf {
    presets_path().with_file_name("settings-profiles.json")
}

/// Location of the user's themes.
pub(super) fn themes_path() -> PathBuf {
    presets_path().with_file_name("themes.json")
}

/// Location of the user's layer templates.
pub(crate) fn layer_templates_path() -> PathBuf {
    presets_path().with_file_name("layer-templates.json")
}

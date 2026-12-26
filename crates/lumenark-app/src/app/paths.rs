//! Where the app keeps its files.

use std::path::PathBuf;

use lumenark_services::{AddOns, AppFiles};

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
        },
        color_profiles: default_catalog().with_file_name("color-profiles"),
    }
}

/// Location of the catalog.
pub(crate) fn default_catalog() -> PathBuf {
    catalog_path("lumenark", "lumcat")
}

/// Location of the photos that are not exported yet.
pub(crate) fn export_queue_path() -> PathBuf {
    default_catalog().with_file_name("export-queue.json")
}

/// The app was called Apertune before. Edits saved under that name are copied on the first
/// start.
pub(crate) fn previous_catalog() -> PathBuf {
    catalog_path("apertune", "apcat")
}

/// Location of an app's default catalog in the user's data directory.
fn catalog_path(app: &str, extension: &str) -> PathBuf {
    directories::ProjectDirs::from("dev", app, app)
        .map(|dirs| dirs.data_dir().join(format!("default.{extension}")))
        .unwrap_or_else(|| PathBuf::from(format!("{app}.{extension}")))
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

/// Location of thumbnails in the user's cache directory.
pub(super) fn thumbnail_path() -> PathBuf {
    directories::ProjectDirs::from("dev", "lumenark", "lumenark")
        .map(|dirs| dirs.cache_dir().join("thumbnails"))
        .unwrap_or_else(|| std::env::temp_dir().join("lumenark-thumbnails"))
}

/// Location of the settings in the user's configuration directory.
pub(super) fn settings_path() -> PathBuf {
    directories::ProjectDirs::from("dev", "lumenark", "lumenark")
        .map(|dirs| dirs.config_dir().join("settings.json"))
        .unwrap_or_else(|| PathBuf::from("lumenark-settings.json"))
}

/// Location of develop presets in the user's configuration directory.
pub(super) fn presets_path() -> PathBuf {
    directories::ProjectDirs::from("dev", "lumenark", "lumenark")
        .map(|dirs| dirs.config_dir().join("presets.json"))
        .unwrap_or_else(|| PathBuf::from("lumenark-presets.json"))
}

/// Location of the user's export presets, next to the develop presets.
pub(super) fn export_presets_path() -> PathBuf {
    presets_path().with_file_name("export-presets.json")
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

//! The folders of the system in which Lumenark keeps its files.

use directories::ProjectDirs;

/// Whether this is a development build, which has its own catalog and settings. It can change the
/// format of the catalog, and an installed version could not open that any more.
pub const IS_DEVELOPMENT: bool = cfg!(debug_assertions);

/// The folders of this build for its catalog, settings, and cache. `None` if the user has no home
/// folder.
pub fn app_folders() -> Option<ProjectDirs> {
    let name = folder_name(IS_DEVELOPMENT);
    ProjectDirs::from("dev", name, name)
}

fn folder_name(is_development: bool) -> &'static str {
    if is_development {
        "lumenark-dev"
    } else {
        "lumenark"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_development_builds_have_their_own_folders() {
        // Never change the name for releases, or users lose their catalog.
        assert_eq!(folder_name(false), "lumenark");
        assert_ne!(folder_name(true), folder_name(false));
        if let Some(folders) = app_folders() {
            let name = folder_name(IS_DEVELOPMENT);
            for folder in [
                folders.data_dir(),
                folders.config_dir(),
                folders.cache_dir(),
            ] {
                assert!(folder.to_string_lossy().contains(name), "{folder:?}");
            }
        }
    }
}

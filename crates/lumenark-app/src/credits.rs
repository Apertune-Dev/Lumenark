//! Credits of the application and the data it bundles, shown in the About dialog.

use lumenark_image::LensDatabase;

/// One entry of the credits list.
pub(crate) struct Credit {
    /// Name of the application or data source.
    pub name: &'static str,
    /// Version or date of the source; empty if it has none.
    pub version: String,
    /// License of the source.
    pub license: &'static str,
    /// Link to the license text.
    pub license_url: &'static str,
    /// Link to the home page of the source, if it has one.
    pub url: Option<&'static str>,
}

/// The credits shown in the About dialog, in order. Every data source the
/// application bundles or uses adds one entry here.
pub(crate) fn credits() -> Vec<Credit> {
    vec![
        Credit {
            name: "Lumenark",
            version: env!("CARGO_PKG_VERSION").to_string(),
            license: "Apache-2.0",
            license_url: "https://www.apache.org/licenses/LICENSE-2.0",
            url: Some("https://github.com/Apertune-Dev/Lumenark"),
        },
        Credit {
            name: "Lensfun lens database",
            version: LensDatabase::shared().date.clone(),
            license: "CC BY-SA 3.0",
            license_url: "https://creativecommons.org/licenses/by-sa/3.0/",
            url: Some("https://lensfun.github.io/"),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credits_contain_the_app_and_the_lens_database() {
        let credits = credits();
        assert_eq!(credits.len(), 2);

        let app = &credits[0];
        assert_eq!(app.name, "Lumenark");
        assert_eq!(app.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(app.license, "Apache-2.0");
        assert!(app.license_url.contains("apache.org"));

        let lens = &credits[1];
        assert_eq!(lens.name, "Lensfun lens database");
        assert_eq!(lens.license, "CC BY-SA 3.0");
        assert!(lens.license_url.contains("creativecommons.org"));
        assert_eq!(lens.url, Some("https://lensfun.github.io/"));
    }
}

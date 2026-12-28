//! The user's ordered preferred languages from Foundation.

use objc2_foundation::NSLocale;

pub fn preferred_languages() -> Vec<String> {
    NSLocale::preferredLanguages()
        .iter()
        .map(|language| language.to_string())
        .collect()
}

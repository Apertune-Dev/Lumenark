//! Fonts of the system for characters that the fonts of the app do not have.
//!
//! Chinese, Japanese, and Korean share characters that each of them writes differently, so the
//! language decides which font fits. `eframe` only asks the system for its language. If the user
//! chose another one, characters could have the shapes of a third language.

use std::sync::Arc;

use eframe::egui::{
    Context,
    epaint::{
        mutex::Mutex,
        text::{
            FallbackRequest, FontData, FontInsert, FontPriority, FontProvider, InsertFontFamily,
        },
    },
};
use egui_system_font_provider::SystemFontProvider;
use fontique::{Collection, CollectionOptions, Language, QueryStatus, Script, SourceCache};

use super::Localizer;
use crate::settings::LanguagePreference;

/// Find fonts for the language that the user chose. Call this again when it changes.
pub(crate) fn use_fonts(ctx: &Context, preference: &LanguagePreference, localizer: &Localizer) {
    let script = localizer.active_metadata().map(|it| it.script.as_str());
    let mut providers: Vec<Arc<dyn FontProvider>> = Vec::new();
    let locale = font_locale(preference, script).and_then(|it| Language::parse(it).ok());
    if let Some(locale) = locale {
        providers.push(Arc::new(LanguageFont::new(locale)));
    }
    providers.push(Arc::new(SystemFontProvider::new()));
    ctx.set_font_providers(providers);
}

/// The font of the system for one of the languages that share characters.
///
/// `SystemFontProvider` can be told a language as well, but asks the general fonts of the system
/// first. On Linux these include fonts for all languages, in the order for that of the system.
///
/// `fontique` keeps the result of the first search as that for Simplified Chinese. So this has its
/// own collection, which is never searched for another language.
struct LanguageFont {
    fonts: Mutex<(Collection, SourceCache)>,
    locale: Language,
}

impl LanguageFont {
    fn new(locale: Language) -> Self {
        let collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: true,
        });
        Self {
            fonts: Mutex::new((collection, SourceCache::default())),
            locale,
        }
    }
}

impl FontProvider for LanguageFont {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let character = request.cluster.chars().next()?;
        let mut fonts = self.fonts.lock();
        let (collection, sources) = &mut *fonts;
        let mut query = collection.query(sources);
        query.set_fallbacks((Script::from_bytes(*b"Hani"), &self.locale));
        let mut found = None;
        query.matches_with(|font| {
            let glyph = font.charmap().and_then(|charmap| charmap.map(character));
            if glyph.is_some_and(|glyph| glyph != 0) {
                found = Some(font.clone());
            }
            // Only the first font is for this language.
            QueryStatus::Stop
        });
        drop(query);
        let font = found?;
        let family = collection.family_name(font.family.0).unwrap_or("unknown");
        let name = format!("language:{family}:{}:{}", font.family.1, font.index);
        tracing::debug!(name, "Using a font for the chosen language");
        let (blob, _) = font.blob.into_raw_parts();
        Some(FontInsert {
            name,
            data: FontData::from_blob(blob, font.index),
            families: vec![InsertFontFamily {
                family: request.family.clone(),
                priority: FontPriority::Lowest,
            }],
        })
    }
}

/// The language for choosing fonts, or `None` for that of the system. It stays that of the system
/// for scripts without shared characters, so that file names in Japanese look right in an English
/// app on a Japanese system.
fn font_locale(preference: &LanguagePreference, script: Option<&str>) -> Option<&'static str> {
    if *preference == LanguagePreference::System {
        return None;
    }
    match script? {
        "Hans" => Some("zh-Hans"),
        "Hant" => Some("zh-Hant"),
        "Jpan" => Some("ja"),
        "Kore" => Some("ko"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chosen_language_decides_the_shapes_of_characters() {
        let chosen = LanguagePreference::Explicit("zh-hant".into());
        assert_eq!(font_locale(&chosen, Some("Hans")), Some("zh-Hans"));
        assert_eq!(font_locale(&chosen, Some("Hant")), Some("zh-Hant"));
        assert_eq!(font_locale(&chosen, Some("Latn")), None);
        assert_eq!(font_locale(&chosen, None), None);
        // Hong Kong has shapes of its own, which only the system tells.
        assert_eq!(font_locale(&LanguagePreference::System, Some("Hant")), None);
    }
}

//! Localization of app-owned UI text with Fluent catalogs. English is part of the program, and
//! every other language is a file in a folder (see `files.rs`).
//!
//! This module contains the typed message registry ([`MessageId`]), catalog
//! metadata and validation, loading, per-message fallback from the
//! active catalog to the English source catalog, OS language resolution, and
//! localization-dependent status caches. A test in
//! `literals.rs` finds text in UI code that does not use it.
//!
//! Not implemented yet: right-to-left layout. Catalogs are Fluent (`.ftl`)
//! files; the kernel rejects terms, attributes, numeric literals, and function,
//! message, and term references until an increment needs them or a checked
//! formatting path exists.
//!
//! Rules the kernel enforces:
//!
//! - Every app-owned message has a stable registered ID and named argument
//!   shape; a present translation must reference exactly those arguments.
//! - The English source catalog is complete; other catalogs may be partial and
//!   fall back per message to English.
//! - The catalog that supplies a message also supplies its formatting locale,
//!   so an English fallback message uses English plural rules.
//! - Catalog metadata separates the permanent origin (english-source,
//!   ai-assisted, human), the current review status (unreviewed, reviewed), the
//!   current technical status (unvalidated, validated), and the Unicode script
//!   with an optional variant and the ltr/rtl direction. Only technically
//!   validated catalogs that load are available; unvalidated or broken catalogs
//!   are hidden. Review never controls availability, only the selector label.
//! - A catalog that fails validation is logged and skipped; English remains
//!   available and startup continues.
//! - Sentences are never assembled by concatenating translated fragments;
//!   translations reorder named arguments instead.

mod catalog;
mod codec;
mod files;
mod fonts;
#[cfg(test)]
mod literals;
mod messages;
mod os;
mod resolve;
mod safety;
mod status;

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::PathBuf;
#[cfg(test)]
use std::sync::{Arc, LazyLock};

pub(crate) use codec::{
    codec_availability_text, codec_detail_text, codec_operation_text, codec_provider_text,
    missing_codec_hint, missing_codec_hint_for_export,
};
pub(crate) use fonts::use_fonts;
pub(crate) use os::preferred_languages;
pub(crate) use status::{LoadedPhotoStatus, StatusMessage};

// The kernel API is re-exported here for the app and the next increments of
// the multilingual change; the tests exercise all of it, and the binary target
// consumes only part of it so far.
#[cfg_attr(not(test), allow(unused_imports))]
pub use catalog::{
    CatalogEntry, CatalogError, CatalogMetadata, CatalogRegistry, CatalogRegistryError, Direction,
    LoadedCatalog, MetadataError, Origin, Review, Technical, app_catalog_registry, load_catalog,
};
pub use files::{LanguageProblem, shipped_folders};
#[cfg_attr(not(test), allow(unused_imports))]
pub use messages::{
    ArgValue, MessageArgs, MessageId, MessageRegistry, MessageRegistryError, MessageShape,
    OwnedMessageArgs, TECHNICAL_DETAILS, app_message_registry,
};
#[cfg_attr(not(test), allow(unused_imports))]
pub use resolve::{
    CatalogIndex, CatalogIndexError, MatchKind, Resolution, SOURCE_TAG, normalize_tag,
    resolve_catalog, valid_subtags,
};

/// The localizer: the loaded catalogs and the active one, with per-message
/// fallback to the English source catalog.
pub struct Localizer {
    messages: MessageRegistry,
    catalogs: HashMap<String, LoadedCatalog>,
    active: String,
    match_kind: MatchKind,
    problems: Vec<LanguageProblem>,
}

impl Localizer {
    /// Only the English source, without files. All tests share it, because loading it
    /// for each of them took most of their time.
    #[cfg(test)]
    pub fn bootstrap() -> Arc<Self> {
        static ENGLISH: LazyLock<Arc<Localizer>> =
            LazyLock::new(|| Arc::new(Localizer::with_preferences(&[], &[])));
        Arc::clone(&ENGLISH)
    }

    /// Bootstrap with ordered OS or explicit language tags, and the folders
    /// with languages, most important first. Invalid optional catalogs are logged and skipped without discarding English. Formatting
    /// degrades to message IDs only if the English source itself is unavailable.
    pub fn with_preferences(preferences: &[String], folders: &[PathBuf]) -> Self {
        let preferences: Vec<&str> = preferences.iter().map(String::as_str).collect();
        match catalog::app_catalog_registry_for_startup() {
            Ok(registry) => {
                Self::load_with_folders(&registry, app_message_registry(), &preferences, folders)
            }
            Err(error) => {
                tracing::error!(%error, "Invalid English source catalog registry");
                Self {
                    messages: app_message_registry(),
                    catalogs: HashMap::new(),
                    active: SOURCE_TAG.to_string(),
                    match_kind: MatchKind::FinalFallback,
                    problems: Vec::new(),
                }
            }
        }
    }

    /// Load every registered catalog that is available and passes validation,
    /// and resolve the active catalog from ordered language preferences, most
    /// preferred first. An empty preference list resolves to the English final
    /// fallback.
    ///
    /// Availability: a catalog must declare the technical status `validated`
    /// and load successfully. Technically unvalidated or broken catalogs are
    /// hidden: they are logged, skipped, and never resolved. The native-review
    /// status never controls availability.
    #[cfg(test)]
    pub fn load(
        registry: &CatalogRegistry,
        messages: MessageRegistry,
        preferences: &[&str],
    ) -> Self {
        Self::load_with_folders(registry, messages, preferences, &[])
    }

    /// Like `load`, and also load the languages in folders, most important
    /// folder first. Registered catalogs have precedence over files.
    pub fn load_with_folders(
        registry: &CatalogRegistry,
        messages: MessageRegistry,
        preferences: &[&str],
        folders: &[PathBuf],
    ) -> Self {
        let mut catalogs = HashMap::new();
        let mut available = Vec::new();
        let mut aliases = Vec::new();
        for entry in registry.entries() {
            if entry.metadata.technical != Technical::Validated {
                tracing::debug!(
                    tag = %entry.metadata.tag,
                    "Catalog hidden: technically unvalidated"
                );
                continue;
            }
            match load_catalog(entry, &messages) {
                Ok(catalog) => {
                    available.push(entry.metadata.tag.clone());
                    for alias in entry.aliases {
                        aliases.push(((*alias).to_string(), entry.metadata.tag.clone()));
                    }
                    catalogs.insert(entry.metadata.tag.clone(), catalog);
                }
                Err(error) => {
                    tracing::error!(%error, "Catalog unavailable");
                }
            }
        }
        let found = files::load_folders(folders, &messages);
        for catalog in found.catalogs {
            let tag = catalog.metadata().tag.clone();
            if let Entry::Vacant(entry) = catalogs.entry(tag) {
                available.push(entry.key().clone());
                entry.insert(catalog);
            }
        }
        for (alias, tag) in files::aliases(&available) {
            if !aliases.iter().any(|(existing, _)| *existing == alias) {
                aliases.push((alias, tag));
            }
        }
        let index = CatalogIndex::new(available, aliases).unwrap_or_else(|error| {
            tracing::error!(%error, "Invalid catalog index");
            CatalogIndex::default()
        });
        let resolution = resolve_catalog(preferences, &index);
        tracing::debug!(
            tag = %resolution.tag,
            kind = ?resolution.kind,
            "Resolved the active catalog"
        );
        Self {
            messages,
            catalogs,
            active: resolution.tag,
            match_kind: resolution.kind,
            problems: found.problems,
        }
    }

    /// The normalized tag of the active catalog.
    pub fn active_tag(&self) -> &str {
        &self.active
    }

    /// How the active catalog matched the stored or OS preferences.
    pub fn match_kind(&self) -> MatchKind {
        self.match_kind
    }

    /// Metadata of the active catalog, if it loaded successfully.
    pub fn active_metadata(&self) -> Option<&CatalogMetadata> {
        self.catalogs.get(&self.active).map(LoadedCatalog::metadata)
    }

    /// Files with languages that are not used, or only partly.
    pub fn problems(&self) -> &[LanguageProblem] {
        &self.problems
    }

    /// How many messages the active catalog translates, and how many there are.
    pub fn progress(&self) -> (usize, usize) {
        let translated = self
            .catalogs
            .get(&self.active)
            .map_or(0, LoadedCatalog::message_count);
        (translated, self.messages.len())
    }

    /// The metadata of every loaded catalog, for the language selector.
    pub fn catalogs(&self) -> impl Iterator<Item = &CatalogMetadata> {
        self.catalogs.values().map(LoadedCatalog::metadata)
    }

    /// Format a registered message without arguments.
    pub fn text(&self, id: MessageId) -> String {
        // A message that needs arguments renders as its raw key otherwise, which nobody sees
        // in a log alone. A debug build stops here, where the call site is.
        debug_assert!(
            id.argument_names().is_empty(),
            "text() formats without arguments, but {id:?} needs {:?}",
            id.argument_names()
        );
        self.format(id, &MessageArgs::new())
    }

    /// Format a registered message in the active catalog, falling back per
    /// message to the English catalog. The catalog that supplies the message
    /// also supplies its formatting locale, so an English fallback uses English
    /// plural rules.
    pub fn format(&self, id: MessageId, args: &MessageArgs) -> String {
        self.format_registered(id.as_str(), args)
    }

    /// Format a message by its catalog ID. App code uses [`Localizer::format`]
    /// with the typed [`MessageId`]; this entry point serves registered IDs
    /// outside that enum, such as test fixtures.
    pub(crate) fn format_registered(&self, id: &str, args: &MessageArgs) -> String {
        let Some(shape) = self.messages.get(id) else {
            tracing::error!(%id, "Unregistered message ID");
            return id.to_string();
        };
        validate_args(shape, args);
        if let Some(catalog) = self.catalogs.get(&self.active)
            && let Some(text) = catalog.format(id, args)
        {
            return text;
        }
        if self.active != SOURCE_TAG
            && let Some(english) = self.catalogs.get(SOURCE_TAG)
            && let Some(text) = english.format(id, args)
        {
            return text;
        }
        tracing::error!(
            %id,
            active = %self.active,
            "Message missing in the active and English catalogs"
        );
        id.to_string()
    }
}

/// Check the supplied arguments against the registered shape, logging every
/// mismatch. Formatting continues: a mismatch must not break the UI.
fn validate_args(shape: &MessageShape, args: &MessageArgs) {
    let mut seen = std::collections::HashSet::new();
    for name in args.names() {
        if !seen.insert(name) {
            tracing::error!(%name, message = %shape.id, "Argument supplied twice");
        }
        if !shape.arguments.iter().any(|argument| argument == name) {
            tracing::error!(%name, message = %shape.id, "Argument is not registered");
        }
    }
    for argument in &shape.arguments {
        if args.get(argument).is_none() {
            tracing::error!(%argument, message = %shape.id, "Required argument is missing");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::catalog::load_catalog;
    use crate::localization::messages::{MessageRegistry, MessageShape};

    /// Test fixtures live here, not in production catalogs.
    fn messages() -> MessageRegistry {
        MessageRegistry::new([
            MessageShape::new("fixture-hello", &[]),
            MessageShape::new("fixture-count", &["count"]),
            MessageShape::new("fixture-photos", &["count"]),
        ])
        .unwrap()
    }

    fn source(text: String) -> std::borrow::Cow<'static, [u8]> {
        text.into_bytes().into()
    }

    #[allow(clippy::too_many_arguments)]
    fn entry(
        tag: &str,
        autonym: &str,
        script: &str,
        variant: Option<&str>,
        direction: Direction,
        origin: Origin,
        review: Review,
        technical: Technical,
        aliases: &'static [&'static str],
        body: &str,
    ) -> CatalogEntry {
        let mut header = format!(
            "# lumenark: tag = {tag}\n\
             # lumenark: autonym = {autonym}\n\
             # lumenark: script = {script}\n"
        );
        if let Some(variant) = variant {
            header.push_str(&format!("# lumenark: variant = {variant}\n"));
        }
        header.push_str(&format!(
            "# lumenark: direction = {}\n\
             # lumenark: origin = {}\n\
             # lumenark: review = {}\n\
             # lumenark: technical = {}\n\n",
            direction.as_str(),
            origin.as_str(),
            review.as_str(),
            technical.as_str()
        ));
        CatalogEntry {
            metadata: CatalogMetadata {
                tag: tag.to_string(),
                autonym: autonym.to_string(),
                script: script.to_string(),
                variant: variant.map(str::to_string),
                direction,
                origin,
                review,
                technical,
            },
            aliases,
            source: source(format!("{header}{body}")),
        }
    }

    const EN_BODY: &str = "fixture-hello = Hello\n\
         fixture-count = { $count ->\n    [one] EN-ONE { $count }\n   *[other] EN-OTHER { $count }\n}\n\
         fixture-photos = { $count ->\n    [one] EN-ONE-PHOTO { $count }\n   *[other] EN-OTHER-PHOTOS { $count }\n}\n";

    const AR_BODY: &str = "fixture-hello = Marhaba\n\
         fixture-count = { $count ->\n    [zero] AR-ZERO { $count }\n    [one] AR-ONE { $count }\n    [two] AR-TWO { $count }\n    [few] AR-FEW { $count }\n    [many] AR-MANY { $count }\n   *[other] AR-OTHER { $count }\n}\n";

    fn en_entry() -> CatalogEntry {
        entry(
            "en",
            "English",
            "Latn",
            None,
            Direction::Ltr,
            Origin::EnglishSource,
            Review::Reviewed,
            Technical::Validated,
            &[],
            EN_BODY,
        )
    }

    fn draft(
        tag: &str,
        autonym: &str,
        script: &str,
        direction: Direction,
        body: &str,
    ) -> CatalogEntry {
        entry(
            tag,
            autonym,
            script,
            None,
            direction,
            Origin::AiAssisted,
            Review::Unreviewed,
            Technical::Validated,
            &[],
            body,
        )
    }

    fn ar_entry() -> CatalogEntry {
        // fixture-photos is deliberately missing: it must fall back to English.
        draft("ar", "العربية", "Arab", Direction::Rtl, AR_BODY)
    }

    fn count(value: i64) -> MessageArgs<'static> {
        MessageArgs::new().with("count", value)
    }

    #[test]
    fn bootstrap_formats_the_app_messages_with_the_current_english_text() {
        let localization = Localizer::bootstrap();
        assert_eq!(localization.active_tag(), "en");
        assert_eq!(
            localization.format(MessageId::MainWindowTitle, &MessageArgs::new()),
            "Lumenark"
        );
        assert_eq!(
            localization.format(MessageId::MainWindowTitleDevelopment, &MessageArgs::new()),
            "Lumenark (development)"
        );
        assert_eq!(
            localization.format(MessageId::StartupErrorTitle, &MessageArgs::new()),
            "Lumenark"
        );
        // Byte-identical to the previous `format!("Lumenark had to close: {error}")`.
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::StartupErrorDescription, &args),
            "Lumenark had to close: disk failure"
        );
        let catalogs: Vec<&CatalogMetadata> = localization.catalogs().collect();
        assert_eq!(catalogs.len(), 1);
        assert_eq!(catalogs[0].tag, "en");
        assert_eq!(catalogs[0].autonym, "English");
        assert_eq!(catalogs[0].script, "Latn");
        assert_eq!(catalogs[0].variant, None);
        assert_eq!(catalogs[0].direction, Direction::Ltr);
        assert_eq!(catalogs[0].origin, Origin::EnglishSource);
        assert_eq!(catalogs[0].review, Review::Reviewed);
        assert_eq!(catalogs[0].technical, Technical::Validated);
        assert_eq!(
            catalogs[0].selector_label_id(),
            Some(MessageId::CatalogLabelSource)
        );
    }

    #[test]
    fn every_registered_app_message_formats_with_its_registered_arguments() {
        let localization = Localizer::bootstrap();
        for id in MessageId::ALL {
            let mut args = MessageArgs::new();
            for name in id.argument_names() {
                args = if *id == MessageId::StatusPhotoCount && *name == "count" {
                    args.with(name, 2_i64)
                } else {
                    args.with(name, "value")
                };
            }
            let text = localization.format(*id, &args);
            assert_ne!(text, id.as_str(), "message did not format: {id:?}");
            assert!(!text.contains("{ $"), "unformatted argument: {id:?}");
        }
        assert_eq!(
            localization.format(MessageId::StatusPhotoCount, &count(1)),
            "1 photo"
        );
        assert_eq!(
            localization.format(MessageId::StatusPhotoCount, &count(2)),
            "2 photos"
        );
        assert_eq!(
            localization.format(MessageId::StatusPhotoCount, &count(1000)),
            "1000 photos"
        );
    }

    #[test]
    fn a_partial_catalog_falls_back_per_message() {
        let de = draft(
            "de",
            "Deutsch",
            "Latn",
            Direction::Ltr,
            "fixture-hello = Hallo\n",
        );
        let registry = CatalogRegistry::new(vec![en_entry(), de]).unwrap();
        let localization = Localizer::load(&registry, messages(), &["de-DE"]);
        assert_eq!(localization.active_tag(), "de");
        assert_eq!(localization.match_kind(), MatchKind::Truncated);
        assert_eq!(
            localization
                .active_metadata()
                .map(|metadata| metadata.tag.as_str()),
            Some("de")
        );
        // Present in German: the translation wins.
        assert_eq!(
            localization.format_registered("fixture-hello", &MessageArgs::new()),
            "Hallo"
        );
        // Missing in German: English supplies the message and its plural rules.
        assert_eq!(
            localization.format_registered("fixture-count", &count(2)),
            "EN-OTHER 2"
        );
        assert_eq!(
            localization.format_registered("fixture-photos", &count(1)),
            "EN-ONE-PHOTO 1"
        );
    }

    #[test]
    fn formatting_errors_fall_back_instead_of_exposing_partial_text() {
        // fluent-bundle stops after 100 placeables and returns partial text with
        // `TooManyPlaceables`. The active catalog must report failure so the
        // complete English message wins instead.
        let body = format!("fixture-hello = {}\n", "{\"x\"}".repeat(101));
        let de = draft("de", "Deutsch", "Latn", Direction::Ltr, &body);
        let registry = CatalogRegistry::new(vec![en_entry(), de]).unwrap();
        let localization = Localizer::load(&registry, messages(), &["de"]);
        assert_eq!(localization.active_tag(), "de");
        assert!(
            localization
                .catalogs
                .get("de")
                .and_then(|catalog| catalog.format("fixture-hello", &MessageArgs::new()))
                .is_none()
        );
        assert_eq!(
            localization.format_registered("fixture-hello", &MessageArgs::new()),
            "Hello"
        );
    }

    #[test]
    #[should_panic]
    fn text_refuses_a_message_that_needs_arguments() {
        // Found by trying the app: the validity row of the certificate dialog called text()
        // on a message with arguments, and the raw key leaked into the dialog.
        let localization = Localizer::bootstrap();
        let _ = localization.text(MessageId::HubCertificateValid);
    }

    #[test]
    fn the_supplying_catalog_supplies_the_plural_rules() {
        let registry = CatalogRegistry::new(vec![en_entry(), ar_entry()]).unwrap();
        let localization = Localizer::load(&registry, messages(), &["ar"]);
        assert_eq!(localization.active_tag(), "ar");
        // Present in Arabic: Arabic plural categories select the form.
        for (value, expected) in [
            (0, "AR-ZERO 0"),
            (1, "AR-ONE 1"),
            (2, "AR-TWO 2"),
            (3, "AR-FEW 3"),
            (11, "AR-MANY 11"),
            (100, "AR-OTHER 100"),
        ] {
            assert_eq!(
                localization.format_registered("fixture-count", &count(value)),
                expected,
                "count {value}"
            );
        }
        // Missing in Arabic: the English fallback uses English plural rules,
        // so 2 is "other", not the Arabic "two".
        assert_eq!(
            localization.format_registered("fixture-photos", &count(1)),
            "EN-ONE-PHOTO 1"
        );
        assert_eq!(
            localization.format_registered("fixture-photos", &count(2)),
            "EN-OTHER-PHOTOS 2"
        );
        assert_eq!(
            localization.format_registered("fixture-photos", &count(0)),
            "EN-OTHER-PHOTOS 0"
        );
    }

    #[test]
    fn a_broken_catalog_is_skipped_and_english_remains() {
        let mut broken = draft(
            "de",
            "Deutsch",
            "Latn",
            Direction::Ltr,
            "fixture-hello = Hallo { $unclosed\n",
        );
        broken.source = source(format!(
            "{}{}",
            "# lumenark: tag = de\n# lumenark: autonym = Deutsch\n# lumenark: script = Latn\n# lumenark: direction = ltr\n# lumenark: origin = ai-assisted\n# lumenark: review = unreviewed\n# lumenark: technical = validated\n\n",
            "fixture-hello = Hallo { $unclosed\n"
        ));
        let registry = CatalogRegistry::new(vec![en_entry(), broken]).unwrap();
        let localization = Localizer::load(&registry, messages(), &["de"]);
        // German is unavailable, so the final fallback is English.
        assert_eq!(localization.active_tag(), "en");
        assert_eq!(localization.match_kind(), MatchKind::FinalFallback);
        assert_eq!(localization.catalogs().count(), 1);
        assert_eq!(
            localization.format_registered("fixture-hello", &MessageArgs::new()),
            "Hello"
        );
        // The broken catalog fails validation on its own, too.
        let error = load_catalog(&registry.entries()[1], &messages())
            .err()
            .unwrap();
        assert!(
            matches!(error, CatalogError::MalformedFluent { .. }),
            "{error}"
        );
    }

    #[test]
    fn malicious_optional_catalogs_are_unavailable_and_english_remains() {
        let literal = draft(
            "de",
            "Deutsch",
            "Latn",
            Direction::Ltr,
            &format!("fixture-hello = Hallo {}\n", '\u{202e}'),
        );
        let escaped = draft(
            "de",
            "Deutsch",
            "Latn",
            Direction::Ltr,
            r#"fixture-hello = { "\u202E" }"#,
        );
        let mut invalid_utf8 = draft(
            "de",
            "Deutsch",
            "Latn",
            Direction::Ltr,
            "fixture-hello = Hallo\n",
        );
        invalid_utf8.source = std::borrow::Cow::Borrowed(&[0xff]);

        for malicious in [literal, escaped, invalid_utf8] {
            let registry = CatalogRegistry::new(vec![en_entry(), malicious]).unwrap();
            let localization = Localizer::load(&registry, messages(), &["de"]);
            assert_eq!(localization.active_tag(), "en");
            assert_eq!(localization.match_kind(), MatchKind::FinalFallback);
            assert_eq!(localization.catalogs().count(), 1);
            assert!(localization.catalogs().all(|metadata| metadata.tag != "de"));
            assert_eq!(
                localization.format_registered("fixture-hello", &MessageArgs::new()),
                "Hello"
            );
            assert!(matches!(
                load_catalog(&registry.entries()[1], &messages()),
                Err(CatalogError::Safety { .. } | CatalogError::MalformedFluent { .. })
            ));
        }
    }

    #[test]
    fn technically_unvalidated_catalogs_are_hidden() {
        // A catalog that loads fine but declares the technical status
        // `unvalidated` is hidden: neither listed nor resolved. Review status
        // does not matter for availability.
        let unvalidated = entry(
            "de",
            "Deutsch",
            "Latn",
            None,
            Direction::Ltr,
            Origin::AiAssisted,
            Review::Reviewed,
            Technical::Unvalidated,
            &[],
            "fixture-hello = Hallo\nfixture-count = { $count }\nfixture-photos = { $count }\n",
        );
        let registry = CatalogRegistry::new(vec![en_entry(), unvalidated]).unwrap();
        let localization = Localizer::load(&registry, messages(), &["de"]);
        assert_eq!(localization.active_tag(), "en");
        assert_eq!(localization.catalogs().count(), 1);
        assert_eq!(
            localization.format_registered("fixture-hello", &MessageArgs::new()),
            "Hello"
        );
        // The same catalog with `validated` is available, even unreviewed.
        let validated = draft(
            "de",
            "Deutsch",
            "Latn",
            Direction::Ltr,
            "fixture-hello = Hallo\nfixture-count = { $count }\nfixture-photos = { $count }\n",
        );
        let registry = CatalogRegistry::new(vec![en_entry(), validated]).unwrap();
        let localization = Localizer::load(&registry, messages(), &["de"]);
        assert_eq!(localization.active_tag(), "de");
        assert_eq!(localization.catalogs().count(), 2);
    }

    #[test]
    fn a_script_variant_is_declared_separately() {
        // Western Punjabi: the Unicode script is Arab; Shahmukhi is a variant,
        // not the script. The catalog loads with both declarations intact.
        let pnb = entry(
            "pnb",
            "پنجابی",
            "Arab",
            Some("Shahmukhi"),
            Direction::Rtl,
            Origin::AiAssisted,
            Review::Unreviewed,
            Technical::Validated,
            &[],
            "fixture-hello = سلام\nfixture-count = { $count }\nfixture-photos = { $count }\n",
        );
        let registry = CatalogRegistry::new(vec![en_entry(), pnb]).unwrap();
        let localization = Localizer::load(&registry, messages(), &["pnb"]);
        assert_eq!(localization.active_tag(), "pnb");
        let metadata: Vec<&CatalogMetadata> = localization.catalogs().collect();
        let punjabi = metadata.iter().find(|meta| meta.tag == "pnb").unwrap();
        assert_eq!(punjabi.script, "Arab");
        assert_eq!(punjabi.variant.as_deref(), Some("Shahmukhi"));
        assert_eq!(punjabi.direction, Direction::Rtl);
        assert_eq!(
            punjabi.selector_label_id(),
            Some(MessageId::CatalogLabelAiDraft)
        );
        assert_eq!(
            localization.format_registered("fixture-hello", &MessageArgs::new()),
            "سلام"
        );
    }

    #[test]
    fn resolution_runs_through_the_loader_with_aliases() {
        let mut nb = draft(
            "nb",
            "Norsk bokmål",
            "Latn",
            Direction::Ltr,
            "fixture-hello = Hei\nfixture-count = { $count }\nfixture-photos = { $count }\n",
        );
        nb.aliases = &["no"];
        let registry = CatalogRegistry::new(vec![en_entry(), nb]).unwrap();
        // The registered alias `no` resolves to the `nb` catalog.
        let localization = Localizer::load(&registry, messages(), &["no"]);
        assert_eq!(localization.active_tag(), "nb");
        assert_eq!(
            localization.format_registered("fixture-hello", &MessageArgs::new()),
            "Hei"
        );
        // An unsupported preference falls back to English only at the end.
        let localization = Localizer::load(&registry, messages(), &["fr-CA"]);
        assert_eq!(localization.active_tag(), "en");
        let resolution: Resolution = resolve_catalog(
            &["fr-CA"],
            &CatalogIndex::new(
                ["en".to_string(), "nb".to_string()],
                [("no".to_string(), "nb".to_string())],
            )
            .unwrap(),
        );
        assert_eq!(resolution.kind, MatchKind::FinalFallback);
        assert_eq!(resolution.tag, SOURCE_TAG);
    }

    #[test]
    fn unregistered_messages_and_argument_mismatches_do_not_panic() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.format_registered("not-registered", &MessageArgs::new()),
            "not-registered"
        );
        // An extra, unregistered argument is logged and ignored by Fluent.
        let args = MessageArgs::new().with("bogus", "value");
        assert_eq!(
            localization.format(MessageId::MainWindowTitle, &args),
            "Lumenark"
        );
        // A missing required argument is logged; formatting continues.
        let text = localization.format(MessageId::StartupErrorDescription, &MessageArgs::new());
        assert!(!text.is_empty());
    }

    #[test]
    fn kernel_api_edges() {
        // Metadata and registry errors are typed and matchable.
        let mut invalid = CatalogMetadata {
            tag: "en".to_string(),
            autonym: String::new(),
            script: "Latn".to_string(),
            variant: None,
            direction: Direction::Ltr,
            origin: Origin::EnglishSource,
            review: Review::Reviewed,
            technical: Technical::Validated,
        };
        assert!(matches!(
            invalid.validate(),
            Err(MetadataError::EmptyAutonym { .. })
        ));
        invalid.autonym = "English".to_string();
        invalid.tag = "en_US".to_string();
        assert!(matches!(
            invalid.validate(),
            Err(MetadataError::InvalidTag(_))
        ));
        assert!(matches!(
            MessageRegistry::new([MessageShape::new("a", &[]), MessageShape::new("a", &[])]),
            Err(MessageRegistryError::DuplicateId(_))
        ));
        assert!(matches!(
            CatalogIndex::new(["EN".to_string()], []),
            Err(CatalogIndexError::InvalidTag(_))
        ));
        assert!(valid_subtags("pt-br"));
        assert_eq!(normalize_tag("de_DE.UTF-8").as_deref(), Some("de-de"));
        assert!(matches!(
            CatalogRegistry::new(vec![]),
            Err(CatalogRegistryError::MissingSource)
        ));
        let args = MessageArgs::new().with("count", 3_i64);
        assert_eq!(args.get("count"), Some(ArgValue::Number(3.0)));
        assert!(app_catalog_registry().is_ok());
        assert_eq!(app_message_registry().len(), MessageId::ALL.len());
        // The metadata axes are independent.
        assert_eq!(Origin::EnglishSource.as_str(), "english-source");
        assert_eq!(Origin::AiAssisted.as_str(), "ai-assisted");
        assert_eq!(Origin::Human.as_str(), "human");
        assert_eq!(Review::Unreviewed.as_str(), "unreviewed");
        assert_eq!(Review::Reviewed.as_str(), "reviewed");
        assert_eq!(Technical::Unvalidated.as_str(), "unvalidated");
        assert_eq!(Technical::Validated.as_str(), "validated");
    }
}

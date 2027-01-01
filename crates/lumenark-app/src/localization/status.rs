//! Localization-dependent status text.
//!
//! A status keeps its source instead of only its currently formatted string.
//! Localized statuses therefore render again in a newly active catalog. Raw
//! legacy call sites remain explicit while their UI areas are migrated.

use super::{Localizer, MessageArgs, MessageId, OwnedMessageArgs, TECHNICAL_DETAILS};

/// Presentation-neutral data for a loaded-photo status. Foreign field names
/// remain raw values and are joined only when the status is rendered.
#[derive(Clone, Debug)]
pub(crate) struct LoadedPhotoStatus {
    filename: String,
    width: u32,
    height: u32,
    foreign_fields: Vec<String>,
}

impl LoadedPhotoStatus {
    pub fn new(filename: String, width: u32, height: u32, foreign_fields: Vec<String>) -> Self {
        Self {
            filename,
            width,
            height,
            foreign_fields,
        }
    }

    fn render(&self, localization: &Localizer) -> String {
        let width = self.width.to_string();
        let height = self.height.to_string();
        if self.foreign_fields.is_empty() {
            let args = MessageArgs::new()
                .with("filename", self.filename.as_str())
                .with("width", width.as_str())
                .with("height", height.as_str());
            localization.format(MessageId::StatusPhotoLoaded, &args)
        } else {
            let fields = self.foreign_fields.join(", ");
            let args = MessageArgs::new()
                .with("filename", self.filename.as_str())
                .with("width", width.as_str())
                .with("height", height.as_str())
                .with("fields", fields.as_str());
            localization.format(MessageId::StatusPhotoLoadedForeignEdits, &args)
        }
    }
}

/// The stable source of a status message.
#[derive(Clone, Debug)]
enum StatusSource {
    /// An unmigrated app-owned string or a raw diagnostic. This remains raw
    /// when the language changes; new call sites must use `Localized`.
    Legacy(String),
    /// A registered message and owned arguments, renderable in any catalog.
    Localized {
        id: MessageId,
        args: OwnedMessageArgs,
    },
    /// A complete outer message with an optional, independently localized
    /// problem. The inner status retains its own source and is reloaded before
    /// every outer render; its formatted text is never cached in the outer args.
    LocalizedWithProblem {
        id: MessageId,
        args: OwnedMessageArgs,
        problem: Option<Box<StatusMessage>>,
    },
    /// Structured loaded-photo data, including an unformatted foreign-field list.
    LoadedPhoto(LoadedPhotoStatus),
}

/// The status bar text, its stable source, and its rendered cache.
#[derive(Clone, Debug)]
pub(crate) struct StatusMessage {
    source: StatusSource,
    /// An unstructured renderer notice, kept separate from the translated
    /// status and identified as technical details by the wrapper message.
    technical_notice: Option<String>,
    text: String,
    is_error: bool,
}

impl StatusMessage {
    /// Record an unmigrated raw status. Existing call sites use this until
    /// their UI area receives registered messages.
    pub fn legacy(localization: &Localizer, text: String, is_error: bool) -> Self {
        let mut status = Self {
            source: StatusSource::Legacy(text),
            technical_notice: None,
            text: String::new(),
            is_error,
        };
        status.rebuild(localization);
        status
    }

    /// Record a registered status and own its arguments for later re-rendering.
    pub fn localized(
        localization: &Localizer,
        id: MessageId,
        args: &MessageArgs,
        is_error: bool,
    ) -> Self {
        let mut status = Self {
            source: StatusSource::Localized {
                id,
                args: args.to_owned(),
            },
            technical_notice: None,
            text: String::new(),
            is_error,
        };
        status.rebuild(localization);
        status
    }

    /// Record a complete outer message and an optional problem status. The
    /// outer catalog message owns the `problem` and `problem-kind` arguments;
    /// the inner status is rendered from its stable source on every rebuild,
    /// rather than storing a prelocalized nested fragment in the outer args.
    pub fn localized_with_problem(
        localization: &Localizer,
        id: MessageId,
        args: &MessageArgs,
        problem: Option<StatusMessage>,
        is_error: bool,
    ) -> Self {
        let mut status = Self {
            source: StatusSource::LocalizedWithProblem {
                id,
                args: args.to_owned(),
                problem: problem.map(Box::new),
            },
            technical_notice: None,
            text: String::new(),
            is_error,
        };
        status.rebuild(localization);
        status
    }

    /// Record structured loaded-photo data for rendering in any catalog.
    pub fn loaded_photo(localization: &Localizer, photo: LoadedPhotoStatus) -> Self {
        let mut status = Self {
            source: StatusSource::LoadedPhoto(photo),
            technical_notice: None,
            text: String::new(),
            is_error: false,
        };
        status.rebuild(localization);
        status
    }

    /// The currently rendered text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether this is the given registered message.
    pub fn shows(&self, message: MessageId) -> bool {
        match &self.source {
            StatusSource::Localized { id, .. } | StatusSource::LocalizedWithProblem { id, .. } => {
                *id == message
            }
            StatusSource::Legacy(_) | StatusSource::LoadedPhoto(_) => false,
        }
    }

    /// Whether this status is an error.
    pub fn is_error(&self) -> bool {
        self.is_error
    }

    /// Change only the presentation kind, retaining the stable source and
    /// owned arguments. This is needed by a legacy page-exit path that used to
    /// flatten an inline problem into a non-error status.
    pub fn with_error_kind(mut self, is_error: bool) -> Self {
        self.is_error = is_error;
        self
    }

    /// Invalidate the rendered cache after the active catalog changes.
    pub fn reload(&mut self, localization: &Localizer) {
        self.rebuild(localization);
    }

    /// Append an unstructured renderer notice through the registered wrapper.
    /// Notices stay raw technical details and survive later language changes.
    /// Repeated notices retain the previous cumulative raw-diagnostic behavior.
    pub fn push_technical_notice(&mut self, localization: &Localizer, notice: String) {
        if let Some(existing) = &mut self.technical_notice {
            existing.push_str(" — ");
            existing.push_str(&notice);
        } else {
            self.technical_notice = Some(notice);
        }
        self.rebuild(localization);
    }

    /// Rebuild the rendered cache from the stable source and current catalog.
    fn rebuild(&mut self, localization: &Localizer) {
        // Reload the nested source first, so the outer message never retains a
        // formatted problem from the previous catalog.
        if let StatusSource::LocalizedWithProblem {
            problem: Some(problem),
            ..
        } = &mut self.source
        {
            problem.reload(localization);
        }
        let base = match &self.source {
            StatusSource::Legacy(text) => text.clone(),
            StatusSource::Localized { id, args } => localization.format(*id, &args.as_args()),
            StatusSource::LocalizedWithProblem { id, args, problem } => {
                let args = args.as_args();
                let args = match problem {
                    Some(problem) => args
                        .with("problem-kind", "present")
                        .with("problem", problem.text()),
                    None => args.with("problem-kind", "none").with("problem", ""),
                };
                localization.format(*id, &args)
            }
            StatusSource::LoadedPhoto(photo) => photo.render(localization),
        };
        self.text = if let Some(notice) = &self.technical_notice {
            let args = MessageArgs::new()
                .with("status", base.as_str())
                .with(TECHNICAL_DETAILS, notice.as_str());
            localization.format(MessageId::StatusWithTechnicalDetails, &args)
        } else {
            base
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{
        CatalogEntry, CatalogMetadata, CatalogRegistry, Direction, MessageRegistry, MessageShape,
        Origin, Review, Technical,
    };

    const ENGLISH: &str = r#"# lumenark: tag = en
# lumenark: autonym = English
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = english-source
# lumenark: review = reviewed
# lumenark: technical = validated

status-ready = Ready
status-with-technical-details = { $status } — { $technical-details }
status-photo-count = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
status-photo-loaded = Loaded: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Loaded: { $filename } ({ $width }x{ $height }). Foreign edits found: { $fields }. Supported global fields are imported when compatible
"#;

    const GERMAN: &str = r#"# lumenark: tag = de
# lumenark: autonym = Deutsch
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

status-ready = Bereit
status-with-technical-details = { $status } – { $technical-details }
status-photo-loaded = Geladen: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Geladen: { $filename } ({ $width }x{ $height }). Fremde Bearbeitungen: { $fields }. Kompatible globale Felder werden importiert
"#;

    fn metadata(tag: &str, autonym: &str, origin: Origin, review: Review) -> CatalogMetadata {
        CatalogMetadata {
            tag: tag.to_string(),
            autonym: autonym.to_string(),
            script: "Latn".to_string(),
            variant: None,
            direction: Direction::Ltr,
            origin,
            review,
            technical: Technical::Validated,
        }
    }

    fn localizer(preference: &str) -> Localizer {
        let catalogs = CatalogRegistry::new(vec![
            CatalogEntry {
                metadata: metadata("en", "English", Origin::EnglishSource, Review::Reviewed),
                aliases: &[],
                source: ENGLISH.as_bytes().into(),
            },
            CatalogEntry {
                metadata: metadata("de", "Deutsch", Origin::AiAssisted, Review::Unreviewed),
                aliases: &[],
                source: GERMAN.as_bytes().into(),
            },
        ])
        .unwrap();
        let messages = MessageRegistry::new([
            MessageShape::new(MessageId::StatusReady.as_str(), &[]),
            MessageShape::new(
                MessageId::StatusWithTechnicalDetails.as_str(),
                &["status", TECHNICAL_DETAILS],
            ),
            MessageShape::new(MessageId::StatusPhotoCount.as_str(), &["count"]),
            MessageShape::new(
                MessageId::StatusPhotoLoaded.as_str(),
                &["filename", "width", "height"],
            ),
            MessageShape::new(
                MessageId::StatusPhotoLoadedForeignEdits.as_str(),
                &["filename", "width", "height", "fields"],
            ),
        ])
        .unwrap();
        Localizer::load(&catalogs, messages, &[preference])
    }

    #[test]
    fn localized_status_rerenders_after_catalog_change() {
        let english = localizer("en");
        let german = localizer("de");
        let mut status =
            StatusMessage::localized(&english, MessageId::StatusReady, &MessageArgs::new(), false);
        assert_eq!(status.text(), "Ready");

        status.reload(&german);
        assert_eq!(status.text(), "Bereit");
    }

    #[test]
    fn technical_notice_is_separate_and_survives_catalog_change() {
        let english = localizer("en");
        let german = localizer("de");
        let mut status =
            StatusMessage::localized(&english, MessageId::StatusReady, &MessageArgs::new(), false);
        status.push_technical_notice(&english, "GPU lost".to_string());
        assert_eq!(status.text(), "Ready — GPU lost");
        status.push_technical_notice(&english, "CPU fallback".to_string());
        assert_eq!(status.text(), "Ready — GPU lost — CPU fallback");

        status.reload(&german);
        assert_eq!(status.text(), "Bereit – GPU lost — CPU fallback");
    }

    #[test]
    fn owned_plural_arguments_fall_back_with_source_locale_rules() {
        let english = localizer("en");
        let german = localizer("de");
        let args = MessageArgs::new().with("count", 2_i64);
        let mut status =
            StatusMessage::localized(&english, MessageId::StatusPhotoCount, &args, false);
        assert_eq!(status.text(), "2 photos");

        // The partial German catalog falls back to the complete English message.
        status.reload(&german);
        assert_eq!(status.text(), "2 photos");
    }

    #[test]
    fn loaded_photo_descriptor_rerenders_with_raw_field_order() {
        let english = localizer("en");
        let german = localizer("de");
        let photo = LoadedPhotoStatus::new(
            "photo.jpg".to_string(),
            100,
            200,
            vec!["Caption".to_string(), "Rating".to_string()],
        );
        let mut status = StatusMessage::loaded_photo(&english, photo);
        assert_eq!(
            status.text(),
            "Loaded: photo.jpg (100x200). Foreign edits found: Caption, Rating. Supported global fields are imported when compatible"
        );

        status.reload(&german);
        assert_eq!(
            status.text(),
            "Geladen: photo.jpg (100x200). Fremde Bearbeitungen: Caption, Rating. Kompatible globale Felder werden importiert"
        );

        let plain = LoadedPhotoStatus::new("photo.jpg".to_string(), 100, 200, Vec::new());
        let status = StatusMessage::loaded_photo(&english, plain);
        assert_eq!(status.text(), "Loaded: photo.jpg (100x200)");
    }

    #[test]
    fn changing_presentation_kind_preserves_the_localized_source() {
        let english = localizer("en");
        let german = localizer("de");
        let status =
            StatusMessage::localized(&english, MessageId::StatusReady, &MessageArgs::new(), true);
        let mut status = status.with_error_kind(false);
        assert!(!status.is_error());
        assert_eq!(status.text(), "Ready");

        status.reload(&german);
        assert_eq!(status.text(), "Bereit");
        assert!(!status.is_error());
    }

    #[test]
    fn legacy_source_is_explicit_and_remains_raw() {
        let english = localizer("en");
        let german = localizer("de");
        let mut status = StatusMessage::legacy(&english, "Working".to_string(), false);
        status.push_technical_notice(&english, "details".to_string());
        assert_eq!(status.text(), "Working — details");

        status.reload(&german);
        assert_eq!(status.text(), "Working – details");
    }
}

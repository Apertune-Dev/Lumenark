//! The Collaboration page: the display name that new comments are signed with (ADR-049), and the
//! Lumenark Hub, which is in [`hub_settings`](super::hub_settings).
//!
//! The name is attribution, not an authenticated identity. It belongs to this user and
//! computer, so it is excluded from settings profiles and exported profile files.

use eframe::egui;
use lumenark_core::{CommentAuthorProblem, MAX_COMMENT_AUTHOR_CHARS, validate_comment_author};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use tracing::warn;

use crate::app::LumenarkApp;
use crate::export::gallery::GallerySettings;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::settings::hub_settings::HubSettings;
use crate::settings::window::title;

/// The display name for new comments, and the Lumenark Hub. Changing the name does not change
/// existing comments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CollaborationSettings {
    /// The author name of new comments.
    #[serde(deserialize_with = "name_or_default")]
    pub user_name: String,
    #[serde(deserialize_with = "or_default")]
    pub hub: HubSettings,
    /// The choices for the last gallery.
    #[serde(deserialize_with = "or_default")]
    pub gallery: GallerySettings,
}

impl Default for CollaborationSettings {
    fn default() -> Self {
        Self {
            user_name: os_default_name(),
            hub: HubSettings::default(),
            gallery: GallerySettings::default(),
        }
    }
}

/// Presentation-neutral author-validation problems. These are classified from
/// the input structure, never by matching an English CoreError string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CollaborationNameProblem {
    Empty,
    TooLong,
    ControlCharacter,
}

impl From<CommentAuthorProblem> for CollaborationNameProblem {
    fn from(problem: CommentAuthorProblem) -> Self {
        match problem {
            CommentAuthorProblem::Empty => Self::Empty,
            CommentAuthorProblem::TooLong => Self::TooLong,
            CommentAuthorProblem::ControlCharacter => Self::ControlCharacter,
        }
    }
}

impl CollaborationNameProblem {
    /// Render the problem in the active catalog at display time.
    fn render(self, localization: &Localizer) -> String {
        match self {
            Self::Empty => localization.text(MessageId::CollaborationNameErrorEmpty),
            Self::TooLong => {
                // Keep the core limit as a raw numeric token, without adding
                // locale-specific grouping or a Fluent numeric literal.
                let max = MAX_COMMENT_AUTHOR_CHARS.to_string();
                let args = MessageArgs::new().with("max", max.as_str());
                localization.format(MessageId::CollaborationNameErrorTooLong, &args)
            }
            Self::ControlCharacter => localization.text(MessageId::CollaborationNameErrorControl),
        }
    }
}

/// The rule for comment author names: trimmed, nonempty, at most 128 Unicode scalar values,
/// and no NUL or other control characters except newline, carriage return, and tab.
/// Core owns normalization and the structured problem; the app only maps that
/// neutral identity to its presentation descriptor, never to English prose.
pub(crate) fn validate_name(name: &str) -> Result<String, CollaborationNameProblem> {
    validate_comment_author(name).map_err(CollaborationNameProblem::from)
}

/// The first valid name, or the nonempty fallback when there is none.
fn or_fallback(names: impl IntoIterator<Item = String>) -> String {
    names
        .into_iter()
        .find_map(|name| validate_name(&name).ok())
        // This is persisted and sent attribution data, not UI prose.
        .unwrap_or_else(|| "User".into())
}

/// The name of this computer's user account: the username, then the real name, then a
/// nonempty fallback. Empty or invalid values from the OS are skipped.
pub fn os_default_name() -> String {
    let names = [whoami::username().ok(), whoami::realname().ok()];
    or_fallback(names.into_iter().flatten())
}

/// One damaged group of settings must not damage the others.
fn or_default<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(
    deserializer: D,
) -> Result<T, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// A damaged stored name must not damage the other settings: the OS default is used instead.
fn name_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    let name = serde_json::from_value::<String>(value)
        .ok()
        .and_then(|name| validate_name(&name).ok());
    match name {
        Some(name) => Ok(name),
        None => {
            warn!("The stored collaboration name is invalid, using the OS account name");
            Ok(os_default_name())
        }
    }
}

/// The draft of the name field, so that a failed save keeps the invalid input while the
/// previous valid name stays active.
#[derive(Default)]
pub(crate) struct CollaborationEditor {
    /// What the user typed. `None` shows the saved name.
    draft: Option<String>,
    /// Why the last save failed. This neutral descriptor renders on demand.
    error: Option<CollaborationNameProblem>,
}

impl CollaborationEditor {
    /// Show the saved name again, for example when another page is opened.
    pub fn cancel(&mut self) {
        self.draft = None;
        self.error = None;
    }
}

impl LumenarkApp {
    pub(crate) fn ui_collaboration_page(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.weak(localization.text(MessageId::CollaborationNameDescription));
        ui.add_space(8.0);
        title(ui, &localization.text(MessageId::CollaborationNameTitle));

        let saved = self.settings.collaboration.user_name.clone();
        let mut text = self
            .settings_window
            .collaboration
            .draft
            .clone()
            .unwrap_or(saved);
        let mut save = false;
        let mut reset = false;
        {
            let editor = &mut self.settings_window.collaboration;
            ui.horizontal(|ui| {
                ui.label(localization.text(MessageId::SettingsNameLabel));
                let field = ui.add(egui::TextEdit::singleline(&mut text).desired_width(240.0));
                if field.changed() {
                    editor.draft = Some(text.clone());
                    editor.error = None;
                }
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                save = enter
                    || ui
                        .button(localization.text(MessageId::CollaborationSaveName))
                        .clicked();
                reset = ui
                    .button(localization.text(MessageId::CollaborationResetOsName))
                    .on_hover_text(localization.text(MessageId::CollaborationResetOsNameHint))
                    .clicked();
            });
            if let Some(problem) = editor.error {
                // Render from the neutral descriptor on every frame, so a
                // language change cannot leave a cached English error behind.
                ui.colored_label(ui.visuals().error_fg_color, problem.render(&localization));
            }
        }
        if reset {
            self.settings.collaboration.user_name = os_default_name();
            self.settings_window.collaboration.cancel();
            self.save_settings();
            self.show_message(MessageId::StatusCollaborationNameOs, &MessageArgs::new());
            self.send_name_to_hub(ui.ctx());
        } else if save {
            match validate_name(&text) {
                Ok(name) => {
                    self.settings.collaboration.user_name = name;
                    self.settings_window.collaboration.cancel();
                    self.save_settings();
                    self.show_message(MessageId::StatusCollaborationNameSaved, &MessageArgs::new());
                    self.send_name_to_hub(ui.ctx());
                }
                Err(problem) => {
                    // The previous valid name stays active; the draft keeps the input.
                    let editor = &mut self.settings_window.collaboration;
                    editor.draft = Some(text);
                    editor.error = Some(problem);
                }
            }
        }
        self.ui_hub_settings(ui);
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{MAX_COMMENT_AUTHOR_CHARS, normalize_comment_author};

    use super::*;

    #[test]
    fn test_validate_name() {
        // Trims, and the limit counts Unicode scalar values, not bytes.
        assert_eq!(validate_name("  Alice  ").unwrap(), "Alice");
        assert_eq!(validate_name("José").unwrap(), "José");
        let longest = "é".repeat(MAX_COMMENT_AUTHOR_CHARS);
        assert_eq!(validate_name(&longest).unwrap(), longest);
        // Newline, carriage return, and tab are allowed.
        assert_eq!(validate_name("A\nB\rC\tD").unwrap(), "A\nB\rC\tD");

        // Blank, overlong, and control characters are rejected; NUL is a control character.
        assert_eq!(validate_name(""), Err(CollaborationNameProblem::Empty));
        assert_eq!(validate_name("   "), Err(CollaborationNameProblem::Empty));
        assert_eq!(
            validate_name(&"a".repeat(MAX_COMMENT_AUTHOR_CHARS + 1)),
            Err(CollaborationNameProblem::TooLong)
        );
        assert_eq!(
            validate_name("A\0B"),
            Err(CollaborationNameProblem::ControlCharacter)
        );
        assert_eq!(
            validate_name("A\u{7f}B"),
            Err(CollaborationNameProblem::ControlCharacter)
        );
        assert_eq!(
            validate_name("A\u{1}B"),
            Err(CollaborationNameProblem::ControlCharacter)
        );
    }

    #[test]
    fn validation_matches_core_and_preserves_exact_english_problems() {
        let localization = Localizer::bootstrap();
        let long = "a".repeat(MAX_COMMENT_AUTHOR_CHARS + 1);
        let cases = [
            (
                "",
                CollaborationNameProblem::Empty,
                "Invalid comment: a comment author cannot be empty".to_string(),
            ),
            (
                "   ",
                CollaborationNameProblem::Empty,
                "Invalid comment: a comment author cannot be empty".to_string(),
            ),
            (
                long.as_str(),
                CollaborationNameProblem::TooLong,
                format!(
                    "Invalid comment: a comment author cannot exceed {MAX_COMMENT_AUTHOR_CHARS} characters"
                ),
            ),
            (
                "A\0B",
                CollaborationNameProblem::ControlCharacter,
                "Invalid comment: a comment author contains an unsupported control character"
                    .to_string(),
            ),
            (
                "A\u{1}B",
                CollaborationNameProblem::ControlCharacter,
                "Invalid comment: a comment author contains an unsupported control character"
                    .to_string(),
            ),
        ];
        for (value, expected_problem, expected_text) in cases {
            assert_eq!(
                validate_name(value).ok(),
                normalize_comment_author(value).ok()
            );
            let problem = validate_name(value).unwrap_err();
            assert_eq!(problem, expected_problem);
            assert_eq!(problem.render(&localization), expected_text);
        }
        for value in ["Alice", "  José  ", "A\nB\rC\tD", "é"] {
            assert_eq!(
                validate_name(value).ok(),
                normalize_comment_author(value).ok()
            );
        }
    }

    #[test]
    fn test_default_name_fallback() {
        // The first valid name wins; empty and invalid ones are skipped.
        assert_eq!(or_fallback(Vec::<String>::new()), "User");
        assert_eq!(or_fallback(vec![String::new(), "  ".to_string()]), "User");
        assert_eq!(or_fallback(vec!["  Alice  ".to_string()]), "Alice");
        assert_eq!(
            or_fallback(vec![
                "a".repeat(MAX_COMMENT_AUTHOR_CHARS + 1),
                "Bob".to_string()
            ]),
            "Bob"
        );
        assert_eq!(
            or_fallback(vec!["A\0B".to_string(), "Bob".to_string()]),
            "Bob"
        );

        // The real OS default is always valid and nonempty.
        let default = os_default_name();
        assert!(!default.is_empty());
        assert_eq!(validate_name(&default).unwrap(), default);
        assert_eq!(CollaborationSettings::default().user_name, default);
    }

    #[test]
    fn test_cancel_clears_the_transient_draft_and_error() {
        let mut editor = CollaborationEditor {
            draft: Some("draft".into()),
            error: Some(CollaborationNameProblem::Empty),
        };
        editor.cancel();
        assert!(editor.draft.is_none());
        assert!(editor.error.is_none());
    }

    #[test]
    fn test_stored_names_are_normalized_or_replaced() {
        let default = os_default_name();
        let load = |json: &str| {
            serde_json::from_str::<CollaborationSettings>(json)
                .unwrap()
                .user_name
        };
        // Missing and invalid stored names fall back to the OS default.
        assert_eq!(load(r#"{}"#), default);
        assert_eq!(load(r#"{"user_name": ""}"#), default);
        assert_eq!(load(r#"{"user_name": "   "}"#), default);
        assert_eq!(
            load(&format!(
                r#"{{"user_name": "{}"}}"#,
                "a".repeat(MAX_COMMENT_AUTHOR_CHARS + 1)
            )),
            default
        );
        // \u0000 is a JSON escape for NUL, which is a control character.
        assert_eq!(load(r#"{"user_name": "A\u0000B"}"#), default);
        assert_eq!(load(r#"{"user_name": 42}"#), default);
        // Damaged settings of the Hub do not change it.
        assert_eq!(
            load(r#"{"user_name": "Alice", "hub": {"port": -1}}"#),
            "Alice"
        );
        // A valid stored name is kept, trimmed.
        assert_eq!(load(r#"{"user_name": "  Alice  "}"#), "Alice");
    }
}

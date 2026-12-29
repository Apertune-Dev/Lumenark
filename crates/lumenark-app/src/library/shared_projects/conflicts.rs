//! Choosing between values that the user and somebody else changed without knowing of each other.
//!
//! Nothing is sent for them until then, and the photo keeps the value of the user.

use std::collections::HashMap;

use eframe::egui;
use lumenark_catalog::{SharedConflict, shared_edits};
use lumenark_core::{ColorLabel, SharedField, SharedValue};
use lumenark_services::compare_edits;
use serde_json::Value;
use uuid::Uuid;

use super::SharedResult;
use crate::app::LumenarkApp;
use crate::library::sidebar::ui_confirm_localized;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::settings::window::centered;
use crate::tasks::{TaskError, TaskResult};

/// Width of a picture with edits.
const PICTURE: f32 = 200.0;

enum Pictures {
    Loading,
    Ready([egui::TextureHandle; 2]),
    /// For example without the file.
    Failed,
}

#[derive(Default)]
pub(super) struct ConflictWindow {
    /// The project that it is about, while it is open.
    project: Option<Uuid>,
    list: Vec<SharedConflict>,
    /// By the change of the other person.
    pictures: HashMap<Uuid, Pictures>,
    /// Whether to use all values of others, or all own ones.
    question: Option<bool>,
}

/// The stable app-side key of a field for the select message.
fn field_key(field: &SharedField) -> &'static str {
    match field {
        SharedField::Edits => "edits",
        SharedField::Rating => "rating",
        SharedField::Color => "color",
        SharedField::Flag => "flag",
        SharedField::Title => "title",
        SharedField::Caption => "caption",
        SharedField::Creator => "creator",
        SharedField::Copyright => "copyright",
        SharedField::Location => "location",
        SharedField::CaptureTime => "capture-time",
        SharedField::Custom(_) => "custom",
        SharedField::Name => "name",
        SharedField::Record
        | SharedField::Folder
        | SharedField::Keyword(_)
        | SharedField::Comment(_)
        | SharedField::InFolder(_) => "value",
    }
}

/// The name of a field for the user.
fn field_name(field: &SharedField, localization: &Localizer) -> String {
    let args = MessageArgs::new().with("field", field_key(field));
    localization.format(MessageId::LibraryConflictField, &args)
}

fn value_text(
    field: &SharedField,
    value: Option<&SharedValue>,
    localization: &Localizer,
) -> String {
    let Some(value) = value else {
        return localization.text(MessageId::LibraryConflictValueNone);
    };
    match (field, &value.value) {
        (SharedField::Rating, value) => {
            let value = value.to_string();
            let args = MessageArgs::new().with("value", value.as_str());
            localization.format(MessageId::LibraryConflictValueRating, &args)
        }
        (SharedField::Flag, value) if value.as_i64().is_some_and(|flag| flag < 0) => {
            localization.text(MessageId::LibraryConflictValueRejected)
        }
        (SharedField::Flag, _) => localization.text(MessageId::LibraryConflictValuePicked),
        (SharedField::Location, Value::Array(place)) => {
            // Raw coordinates.
            let place: Vec<_> = place.iter().filter_map(Value::as_f64).collect();
            let place: Vec<_> = place.iter().map(|angle| format!("{angle:.5}")).collect();
            place.join(", ")
        }
        (SharedField::Location, _) => localization.text(MessageId::LibraryConflictValueRemoved),
        (SharedField::Color, Value::String(text)) => {
            // The stored color name is a canonical catalog key. It renders through
            // the color-label message with the raw key as the argument, as in the
            // Library filter (filter.rs). A key outside the canonical set — only
            // reachable from a Hub peer that did not validate it, because the
            // conflict stores the raw incoming value — keeps the raw capitalized
            // fallback: the message's select would otherwise fall through to its
            // default branch and show the wrong color.
            match ColorLabel::from_name(text) {
                Some(label) => {
                    let args = MessageArgs::new().with("color", label.as_str());
                    localization.format(MessageId::LibraryColorLabel, &args)
                }
                None => {
                    let mut letters = text.chars();
                    let first = letters.next().map(char::to_uppercase);
                    first.into_iter().flatten().chain(letters).collect()
                }
            }
        }
        (_, Value::String(text)) => text.clone(),
        (_, value) => {
            let time = value.get("local").and_then(Value::as_str);
            time.unwrap_or_default().replace('T', " ")
        }
    }
}

impl ConflictWindow {
    /// The conflicts of the project that is shown.
    fn shown(&self) -> impl Iterator<Item = &SharedConflict> {
        let list = self.list.iter();
        list.filter(|conflict| Some(conflict.project) == self.project)
    }
}

impl LumenarkApp {
    pub(super) fn open_conflicts(&mut self, project: Uuid) {
        self.library.shared.conflicts = ConflictWindow {
            project: Some(project),
            ..ConflictWindow::default()
        };
        self.reload_conflicts();
    }

    pub(super) fn reload_conflicts(&mut self) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        if self.library.shared.conflicts.project.is_none() {
            return;
        }
        let list = match catalog.shared_conflicts() {
            Ok(list) => list,
            Err(e) => return self.show_message_error(MessageId::ErrorReadConflicts, &e),
        };
        let window = &mut self.library.shared.conflicts;
        // The user can have edited a photo while the window is open.
        let is_same = |id: &Uuid| {
            let find = |list: &[SharedConflict]| {
                let found = list.iter().find(|conflict| conflict.theirs.id == *id);
                found.map(|conflict| conflict.mine.clone())
            };
            let new = find(&list);
            new.is_some() && new == find(&window.list)
        };
        let known: Vec<_> = window.pictures.keys().copied().collect();
        for id in known.iter().filter(|id| !is_same(id)) {
            window.pictures.remove(id);
        }
        window.list = list;
        if window.shown().next().is_none() {
            *window = ConflictWindow::default();
        }
    }

    pub(super) fn ui_conflicts(&mut self, ctx: &egui::Context) {
        if self.library.shared.conflicts.project.is_none() {
            return;
        }
        self.compare_next_edits(ctx);
        let localization = self.localization.clone();
        let mut is_open = true;
        let mut decision = None;
        let mut question = None;
        let window = egui::Window::new(localization.text(MessageId::LibraryConflictsTitle))
            .id(egui::Id::unique("Changed by you and others"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(PICTURE * 2.0 + 60.0);
        centered(window, ctx).show(ctx, |ui| {
            ui.label(localization.text(MessageId::LibraryConflictsText));
            let conflicts = &self.library.shared.conflicts;
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.6)
                .show(ui, |ui| {
                    for conflict in conflicts.shown() {
                        ui.separator();
                        ui.push_id(conflict.theirs.id, |ui| {
                            let chosen = self.ui_conflict(ui, conflict);
                            let chosen = chosen.map(|theirs| (conflict.clone(), theirs));
                            decision = decision.take().or(chosen);
                        });
                    }
                });
            if conflicts.shown().count() > 1 {
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(localization.text(MessageId::LibraryConflictsKeepMine))
                        .clicked()
                    {
                        question = Some(false);
                    }
                    if ui
                        .button(localization.text(MessageId::LibraryConflictsUseTheirs))
                        .clicked()
                    {
                        question = Some(true);
                    }
                });
            }
        });
        if question.is_some() {
            self.library.shared.conflicts.question = question;
        }
        if let Some((conflict, takes_theirs)) = decision {
            self.resolve_conflicts(&[conflict], takes_theirs);
        }
        self.ui_all_conflicts(ctx);
        if !is_open {
            self.library.shared.conflicts = ConflictWindow::default();
        }
    }

    /// Returns whether to use the value of the other person, once the user decided.
    fn ui_conflict(&self, ui: &mut egui::Ui, conflict: &SharedConflict) -> Option<bool> {
        let localization = self.localization.clone();
        let image = self.library.library.image(conflict.image);
        let name = image.map_or("", |image| image.filename.as_str());
        let heading = {
            let field = field_name(&conflict.field, &localization);
            let args = MessageArgs::new()
                .with("field", field.as_str())
                .with("name", name);
            localization.format(MessageId::LibraryConflictsFieldOf, &args)
        };
        ui.strong(heading);
        let theirs = &conflict.theirs;
        let time = theirs.time.with_timezone(&chrono::Local);
        // The author and the time are raw values.
        let title = format!("{}, {}", theirs.author, time.format("%Y-%m-%d %H:%M"));
        let you = localization.text(MessageId::LibraryConflictsYou);
        let keep_mine = localization.text(MessageId::LibraryConflictsKeepMineButton);
        let use_theirs = localization.text(MessageId::LibraryConflictsUseTheirsButton);
        let sides = [
            (you.as_str(), conflict.mine.as_ref(), keep_mine.as_str()),
            (title.as_str(), theirs.value.as_ref(), use_theirs.as_str()),
        ];
        let pictures = self.library.shared.conflicts.pictures.get(&theirs.id);
        let mut decision = None;
        ui.columns(2, |columns| {
            for (index, (ui, (title, value, button))) in columns.iter_mut().zip(sides).enumerate() {
                ui.weak(title);
                match pictures {
                    _ if conflict.field != SharedField::Edits => {
                        ui.label(value_text(&conflict.field, value, &localization));
                    }
                    Some(Pictures::Ready(pictures)) => {
                        let picture = egui::Image::new(&pictures[index]);
                        ui.add(picture.max_size(egui::vec2(PICTURE, PICTURE)));
                    }
                    Some(Pictures::Failed) => {
                        ui.weak(localization.text(MessageId::LibraryNoPreview));
                    }
                    Some(Pictures::Loading) | None => {
                        ui.spinner();
                    }
                }
                if ui.button(button).clicked() {
                    decision = Some(index == 1);
                }
            }
        });
        decision
    }

    fn ui_all_conflicts(&mut self, ctx: &egui::Context) {
        let Some(takes_theirs) = self.library.shared.conflicts.question else {
            return;
        };
        let localization = self.localization.clone();
        let count = self.library.shared.conflicts.shown().count();
        let (title, text) = if takes_theirs {
            let args = MessageArgs::new().with("count", count);
            (
                localization.format(MessageId::LibraryConflictsUseAllQuestion, &args),
                localization.text(MessageId::LibraryConflictsUseAllText),
            )
        } else {
            let args = MessageArgs::new().with("count", count);
            (
                localization.format(MessageId::LibraryConflictsKeepAllQuestion, &args),
                localization.text(MessageId::LibraryConflictsKeepAllText),
            )
        };
        let accept = localization.text(MessageId::LibraryConflictsUseForAll);
        if let Some(is_confirmed) = ui_confirm_localized(ctx, &localization, &title, &text, &accept)
        {
            self.library.shared.conflicts.question = None;
            if is_confirmed {
                let all: Vec<_> = self.library.shared.conflicts.shown().cloned().collect();
                self.resolve_conflicts(&all, takes_theirs);
            }
        }
    }

    fn resolve_conflicts(&mut self, conflicts: &[SharedConflict], takes_theirs: bool) {
        // They must be in the history before others replace them.
        if let Err(e) = self.save_edits() {
            return self.show_service_error(MessageId::ErrorSaveEdits, &e);
        }
        let Some(catalog) = &self.catalog else {
            return;
        };
        let mut photos = Vec::new();
        let mut result = Ok(());
        for conflict in conflicts {
            let (project, record) = (conflict.project, conflict.record);
            result = catalog.resolve_conflict(project, record, &conflict.field, takes_theirs);
            if result.is_err() {
                break;
            }
            photos.push(conflict.image);
        }
        self.show_changes_of_others(&photos);
        if let Err(e) = result {
            self.show_message_error(MessageId::ErrorStoreDecision, &e);
        }
    }

    /// Render the pictures of one conflict after another.
    fn compare_next_edits(&mut self, ctx: &egui::Context) {
        let window = &self.library.shared.conflicts;
        let mut pictures = window.pictures.values();
        if pictures.any(|pictures| matches!(pictures, Pictures::Loading)) {
            return;
        }
        let next = window.shown().find(|conflict| {
            conflict.field == SharedField::Edits
                && !window.pictures.contains_key(&conflict.theirs.id)
        });
        let Some(next) = next.cloned() else {
            return;
        };
        let conflict = next.theirs.id;
        let sides = [next.mine.as_ref(), next.theirs.value.as_ref()];
        let edits = sides.map(|side| shared_edits(next.image, side?).ok());
        let image = self.library.library.image(next.image);
        let ([Some(mine), Some(theirs)], Some(image)) = (edits, image) else {
            let window = &mut self.library.shared.conflicts;
            window.pictures.insert(conflict, Pictures::Failed);
            return;
        };
        let (path, renderer) = (image.path.clone(), self.renderer.clone());
        let window = &mut self.library.shared.conflicts;
        window.pictures.insert(conflict, Pictures::Loading);
        self.tasks.run(
            ctx,
            move || compare_edits(&renderer, &path, &[mine, theirs]),
            move |result| TaskResult::SharedProjects(SharedResult::Compared { conflict, result }),
        );
    }

    pub(super) fn show_compared_edits(
        &mut self,
        ctx: &egui::Context,
        conflict: Uuid,
        result: Result<Vec<image::RgbaImage>, TaskError>,
    ) {
        let pictures = &mut self.library.shared.conflicts.pictures;
        // The window can be closed, or the edits changed.
        let Some(shown) = pictures.get_mut(&conflict) else {
            return;
        };
        let load = |picture: image::RgbaImage| {
            let size = [picture.width() as usize, picture.height() as usize];
            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &picture);
            ctx.load_texture("conflict", pixels, egui::TextureOptions::LINEAR)
        };
        let textures = result.map(|pictures| pictures.into_iter().map(load).collect::<Vec<_>>());
        *shown = match textures.map(<[_; 2]>::try_from) {
            Ok(Ok(textures)) => Pictures::Ready(textures),
            Ok(Err(_)) => Pictures::Failed,
            Err(e) => {
                tracing::warn!(error = %e, "Cannot show the edits of a conflict");
                Pictures::Failed
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn test_value_texts() {
        let localization = Localizer::bootstrap();
        let text =
            |field, value: Value| value_text(&field, Some(&SharedValue::new(value)), &localization);
        assert_eq!(value_text(&SharedField::Title, None, &localization), "None");
        assert_eq!(text(SharedField::Title, "Sea".into()), "Sea");
        assert_eq!(text(SharedField::Rating, 4.into()), "4 of 5 stars");
        // Every canonical color key renders through the color-label message,
        // byte-identical to the previous manual capitalization.
        for (key, expected) in [
            ("red", "Red"),
            ("orange", "Orange"),
            ("yellow", "Yellow"),
            ("green", "Green"),
            ("blue", "Blue"),
            ("purple", "Purple"),
            ("magenta", "Magenta"),
        ] {
            assert_eq!(text(SharedField::Color, key.into()), expected);
        }
        // A key outside the canonical set keeps the raw capitalized fallback.
        assert_eq!(text(SharedField::Color, "crimson".into()), "Crimson");
        assert_eq!(text(SharedField::Color, "".into()), "");
        assert_eq!(text(SharedField::Flag, (-1).into()), "Rejected");
        assert_eq!(text(SharedField::Flag, 1.into()), "Picked");
        let place = json!([52.516_271_4, 13.4]);
        assert_eq!(text(SharedField::Location, place), "52.51627, 13.40000");
        assert_eq!(text(SharedField::Location, false.into()), "Removed");
    }
}

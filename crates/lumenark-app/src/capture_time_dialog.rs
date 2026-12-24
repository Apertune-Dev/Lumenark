//! Dialog to correct when the selected photos were taken.

use chrono::{NaiveDateTime, TimeDelta};
use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{Library, NewTime, TimeChange};

use crate::app::LumenarkApp;
use crate::library_view::{paint_texture, photo_count};
use crate::thumbnail_textures::ThumbnailTextures;

/// How many photos the preview shows.
const PREVIEW_ROWS: usize = 5;
const FORMAT: &str = "%Y-%m-%d %H:%M:%S";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Move,
    Align,
}

pub(crate) struct TimeDialog {
    ids: Vec<ImageId>,
    mode: Mode,
    is_earlier: bool,
    /// Days, hours, minutes, and seconds.
    amount: [i64; 4],
    /// Index of the photo whose exact time the user enters.
    photo: usize,
    exact: String,
}

impl TimeDialog {
    fn new(library: &Library, ids: Vec<ImageId>, current: Option<ImageId>) -> Self {
        let photo = ids.iter().position(|id| Some(*id) == current);
        let mut dialog = Self {
            ids,
            mode: Mode::Move,
            is_earlier: false,
            amount: [0; 4],
            photo: photo.unwrap_or(0),
            exact: String::new(),
        };
        dialog.reset_exact(library);
        dialog
    }

    fn reset_exact(&mut self, library: &Library) {
        let id = self.ids.get(self.photo);
        let time = id.and_then(|id| library.image(*id)?.captured_at);
        self.exact = time.map(format_time).unwrap_or_default();
    }

    /// `None` while the user has not entered a valid one.
    fn change(&self) -> Option<TimeChange> {
        match self.mode {
            Mode::Move => {
                let [days, hours, minutes, seconds] = self.amount;
                let seconds = ((days * 24 + hours) * 60 + minutes) * 60 + seconds;
                let sign = if self.is_earlier { -1 } else { 1 };
                Some(TimeChange::Move(TimeDelta::seconds(sign * seconds)))
            }
            Mode::Align => Some(TimeChange::Align {
                photo: *self.ids.get(self.photo)?,
                time: parse_time(&self.exact)?,
            }),
        }
    }

    /// Returns the change if the user confirmed it, and whether the dialog is done.
    fn ui(
        &mut self,
        ctx: &egui::Context,
        library: &Library,
        thumbnails: &ThumbnailTextures,
    ) -> (Option<TimeChange>, bool) {
        let mut confirmed = None;
        let mut is_done = false;
        let modal = egui::Modal::new(egui::Id::unique("capture time")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.heading(format!(
                "Change the capture time of {}",
                photo_count(self.ids.len())
            ));
            ui.weak("The original files stay as they are.");
            ui.add_space(8.0);
            self.ui_amount(ui);
            ui.add_space(4.0);
            self.ui_exact(ui, library, thumbnails);
            ui.add_space(8.0);
            ui.separator();

            let change = self.change();
            let times = change.map(|change| library.preview_times(&self.ids, change));
            let times = times.unwrap_or_default();
            let changed = |time: &&NewTime| time.new.is_some() && time.new != time.old;
            let count = times.iter().filter(changed).count();
            if change.is_none() {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    "Enter a date and time like 2025-12-31 18:30:00",
                );
            } else {
                self.ui_preview(ui, library, &times);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let accept = ui.add_enabled(count > 0, egui::Button::new("Change"));
                if accept.clicked() {
                    confirmed = change;
                    is_done = true;
                }
                is_done |= ui.button("Cancel").clicked();
            });
        });
        (confirmed, is_done || modal.should_close())
    }

    fn ui_amount(&mut self, ui: &mut egui::Ui) {
        ui.radio_value(&mut self.mode, Mode::Move, "Move by an amount")
            .on_hover_text("For example after a trip with the wrong time zone");
        ui.indent("amount", |ui| {
            ui.horizontal(|ui| {
                let mut is_changed = false;
                for (is_earlier, name) in [(false, "Later"), (true, "Earlier")] {
                    let button = ui.selectable_value(&mut self.is_earlier, is_earlier, name);
                    is_changed |= button.clicked();
                }
                let units = [
                    (" d", 36_500, "Days"),
                    (" h", 23, "Hours"),
                    (" min", 59, "Minutes"),
                    (" s", 59, "Seconds"),
                ];
                for (value, (suffix, max, name)) in self.amount.iter_mut().zip(units) {
                    let field = egui::DragValue::new(value).range(0..=max).suffix(suffix);
                    let field = ui.add(field.speed(0.1)).on_hover_text(name);
                    is_changed |= field.changed();
                }
                if is_changed {
                    self.mode = Mode::Move;
                }
            });
        });
    }

    fn ui_exact(&mut self, ui: &mut egui::Ui, library: &Library, thumbnails: &ThumbnailTextures) {
        ui.radio_value(
            &mut self.mode,
            Mode::Align,
            "Enter the exact time of a photo",
        )
        .on_hover_text("For example of a clock in the photo, or from another camera");
        ui.indent("exact", |ui| {
            if self.ids.len() > 1 {
                ui.weak("The others move by the same amount.");
            }
            ui.horizontal(|ui| {
                let size = egui::vec2(96.0, 64.0);
                let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let id = self.ids.get(self.photo);
                if let Some(texture) = id.and_then(|id| thumbnails.get(*id)) {
                    paint_texture(ui.painter(), texture, area, egui::Color32::WHITE);
                }
                ui.vertical(|ui| {
                    self.ui_photo_choice(ui, library);
                    let is_valid = parse_time(&self.exact).is_some();
                    let mut field = egui::TextEdit::singleline(&mut self.exact)
                        .hint_text("2025-12-31 18:30:00")
                        .desired_width(150.0);
                    if !is_valid {
                        field = field.text_color(ui.visuals().error_fg_color);
                    }
                    let field = ui.add(field);
                    if field
                        .on_hover_text("Year-month-day hours:minutes")
                        .changed()
                    {
                        self.mode = Mode::Align;
                    }
                });
            });
        });
    }

    fn ui_photo_choice(&mut self, ui: &mut egui::Ui, library: &Library) {
        let mut photo = self.photo;
        ui.horizontal(|ui| {
            if self.ids.len() > 1 {
                let previous = ui.add_enabled(photo > 0, egui::Button::new("⏴"));
                if previous.on_hover_text("Previous photo").clicked() {
                    photo -= 1;
                }
                let has_next = photo + 1 < self.ids.len();
                let next = ui.add_enabled(has_next, egui::Button::new("⏵"));
                if next.on_hover_text("Next photo").clicked() {
                    photo += 1;
                }
            }
            let name = self.ids.get(self.photo).map(|id| name_of(library, *id));
            ui.add(egui::Label::new(name.unwrap_or_default()).truncate());
        });
        if photo != self.photo {
            self.photo = photo;
            self.mode = Mode::Align;
            self.reset_exact(library);
        }
    }

    fn ui_preview(&self, ui: &mut egui::Ui, library: &Library, times: &[NewTime]) {
        // The photo with the exact time comes first, because the user looks at it.
        let is_exact = |time: &&NewTime| {
            self.mode == Mode::Align && self.ids.get(self.photo) == Some(&time.photo)
        };
        let first = times.iter().filter(is_exact);
        let others = times.iter().filter(|time| !is_exact(time));
        egui::Grid::new("new times")
            .num_columns(3)
            .spacing([16.0, 4.0])
            .show(ui, |ui| {
                for title in ["Photo", "Now", "New"] {
                    ui.weak(title);
                }
                ui.end_row();
                for time in first.chain(others).take(PREVIEW_ROWS) {
                    ui.scope(|ui| {
                        ui.set_max_width(120.0);
                        let name = name_of(library, time.photo);
                        ui.add(egui::Label::new(name).truncate());
                    });
                    ui.label(time.old.map_or("Unknown".into(), format_time));
                    ui.label(time.new.map_or("Stays as it is".into(), format_time));
                    ui.end_row();
                }
            });
        if times.len() > PREVIEW_ROWS {
            ui.weak(format!("And {} more", times.len() - PREVIEW_ROWS));
        }
        let kept = times.iter().filter(|time| time.new.is_none()).count();
        if kept > 0 {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                format!(
                    "Without a time to change, so they stay as they are: {}",
                    photo_count(kept)
                ),
            );
        }
    }
}

fn name_of(library: &Library, id: ImageId) -> String {
    let image = library.image(id);
    image
        .map(|image| image.filename.clone())
        .unwrap_or_default()
}

fn format_time(time: NaiveDateTime) -> String {
    time.format(FORMAT).to_string()
}

/// The seconds are optional.
fn parse_time(text: &str) -> Option<NaiveDateTime> {
    let text = text.trim().replace('T', " ");
    let formats = [FORMAT, "%Y-%m-%d %H:%M"];
    let mut times = formats
        .into_iter()
        .filter_map(|format| NaiveDateTime::parse_from_str(&text, format).ok());
    times.next()
}

impl LumenarkApp {
    pub(crate) fn ask_for_time(&mut self, ids: Vec<ImageId>) {
        let view = &mut self.library;
        let dialog = TimeDialog::new(&view.library, ids, view.selection.current);
        view.time_dialog = Some(dialog);
    }

    pub(crate) fn ui_time_dialog(&mut self, ctx: &egui::Context) {
        let view = &mut self.library;
        let Some(dialog) = &mut view.time_dialog else {
            return;
        };
        let (change, is_done) = dialog.ui(ctx, &view.library, &view.thumbnails);
        if !is_done {
            return;
        }
        let Some(dialog) = self.library.time_dialog.take() else {
            return;
        };
        let Some(change) = change else { return };
        let count = self
            .change_library(|library, catalog| library.change_times(catalog, &dialog.ids, change));
        if let Some(count) = count {
            self.show_status(format!("Capture time changed: {}", photo_count(count)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_time() {
        let full = parse_time("2025-12-31 18:30:05").unwrap();
        assert_eq!(format_time(full), "2025-12-31 18:30:05");
        let short = parse_time(" 2025-12-31T18:30 ").unwrap();
        assert_eq!(format_time(short), "2025-12-31 18:30:00");
        for text in ["", "2025-12-31", "2025-02-30 10:00", "31.12.2025 10:00"] {
            assert_eq!(parse_time(text), None, "{text}");
        }
    }

    #[test]
    fn test_amount() {
        let mut dialog = TimeDialog::new(&Library::default(), vec![ImageId::new()], None);
        dialog.amount = [1, 2, 3, 4];
        let seconds = 86_400 + 2 * 3600 + 3 * 60 + 4;
        let expected = TimeChange::Move(TimeDelta::seconds(seconds));
        assert_eq!(dialog.change(), Some(expected));
        dialog.is_earlier = true;
        let expected = TimeChange::Move(TimeDelta::seconds(-seconds));
        assert_eq!(dialog.change(), Some(expected));
        dialog.mode = Mode::Align;
        assert_eq!(dialog.change(), None, "no time entered");
    }
}

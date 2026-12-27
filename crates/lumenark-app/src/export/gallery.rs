//! The gallery as a destination of the Export module, and the dialog before photos are published.

use chrono::{DateTime, Local, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use eframe::egui;
use lumenark_core::{
    FeedbackChoice, Gallery, GalleryMetadata, GalleryPictures, GalleryState, ImageFormat, ImageId,
    VisitorRights, WatermarkConfig,
};
use lumenark_services::publish_estimate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::LumenarkApp;
use crate::controls::{choice_row, segmented};
use crate::export::view::missing_encoder;
use crate::library::view::photo_count;
use crate::toggle::ToggleUi;

const DATE: &str = "%Y-%m-%d";
/// How long links work, in days.
const DURATIONS: [(u32, &str); 4] = [
    (7, "In 7 days"),
    (30, "In 30 days"),
    (90, "In 90 days"),
    (365, "In a year"),
];
const DEFAULT_DAYS: u32 = 30;
/// Longest name that a Hub accepts, in characters.
const MAX_NAME: usize = 200;
const FIELD_WIDTH: f32 = 240.0;

/// Where the Export module sends photos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportTo {
    #[default]
    Files,
    Gallery,
    Both,
}

/// The answers for the last gallery. The location is never kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GallerySettings {
    pub export_to: ExportTo,
    pub rights: VisitorRights,
    pub brings_back: FeedbackChoice,
    pub days: u32,
    pub metadata: GalleryMetadata,
    /// JPEG or WebP.
    pub format: ImageFormat,
    pub long_edge: u32,
    pub quality: u8,
}

impl Default for GallerySettings {
    fn default() -> Self {
        let pictures = GalleryPictures::default();
        Self {
            export_to: ExportTo::default(),
            rights: VisitorRights::default(),
            brings_back: FeedbackChoice::default(),
            days: DEFAULT_DAYS,
            metadata: GalleryMetadata::default(),
            format: pictures.format,
            long_edge: pictures.long_edge,
            quality: pictures.quality,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinkEnd {
    Days(u32),
    Date,
}

/// What the user can also change later.
pub(crate) struct Terms {
    pub rights: VisitorRights,
    pub brings_back: FeedbackChoice,
    end: LinkEnd,
    /// Used for [`LinkEnd::Date`].
    date: String,
}

impl Terms {
    fn new(settings: &GallerySettings) -> Self {
        let date = Local::now() + TimeDelta::days(settings.days.into());
        Self {
            rights: settings.rights,
            brings_back: settings.brings_back,
            end: LinkEnd::Days(settings.days),
            date: date.format(DATE).to_string(),
        }
    }

    pub fn of(gallery: &Gallery) -> Self {
        Self {
            rights: gallery.rights,
            brings_back: gallery.brings_back,
            end: LinkEnd::Date,
            date: shown_date(gallery.expires_at),
        }
    }

    /// `None` if the date is wrong or over. The link works until the end of that day.
    pub fn expires_at(&self) -> Option<DateTime<Utc>> {
        let now = Utc::now();
        let end = match self.end {
            LinkEnd::Days(days) => now + TimeDelta::days(days.into()),
            LinkEnd::Date => {
                let date = NaiveDate::parse_from_str(self.date.trim(), DATE).ok()?;
                let end = date.and_time(NaiveTime::from_hms_opt(23, 59, 59)?);
                Local.from_local_datetime(&end).latest()?.to_utc()
            }
        };
        (end > now).then_some(end)
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let rights = VisitorRights::ALL.map(|rights| (rights, rights.name()));
        ui.strong("Visitors may");
        segmented(ui, &mut self.rights, &rights);
        ui.weak(match self.rights {
            VisitorRights::View => "See the photos. Nobody can edit them.",
            VisitorRights::Comment => "See the photos and write comments. Nobody can edit them.",
            VisitorRights::CommentAndRate => {
                "See the photos, write comments, and give stars and color marks. Nobody can edit \
                 them."
            }
        });
        ui.add_space(6.0);
        ui.strong("Bring back into Lumenark");
        // Shown as they are used. The choices return if visitors may do more again.
        let mut shown = self.brings_back.within(self.rights);
        let before = shown;
        ui.add_enabled_ui(self.rights >= VisitorRights::Comment, |ui| {
            ui.toggle(&mut shown.comments, "Comments")
                .on_disabled_hover_text("Visitors may not comment");
        });
        ui.add_enabled_ui(self.rights >= VisitorRights::CommentAndRate, |ui| {
            ui.toggle(&mut shown.ratings, "Stars and colors")
                .on_disabled_hover_text("Visitors may not rate");
        });
        if shown.comments != before.comments {
            self.brings_back.comments = shown.comments;
        }
        if shown.ratings != before.ratings {
            self.brings_back.ratings = shown.ratings;
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.strong("The link ends");
            let name = |end| match end {
                LinkEnd::Date => "On a date",
                LinkEnd::Days(days) => {
                    let known = DURATIONS.iter().find(|(known, _)| *known == days);
                    known.map_or("On a date", |(_, name)| name)
                }
            };
            egui::ComboBox::from_id_salt("end of the link")
                .selected_text(name(self.end))
                .show_ui(ui, |ui| {
                    for (days, name) in DURATIONS {
                        ui.selectable_value(&mut self.end, LinkEnd::Days(days), name);
                    }
                    ui.selectable_value(&mut self.end, LinkEnd::Date, name(LinkEnd::Date));
                });
            if self.end == LinkEnd::Date {
                let field = egui::TextEdit::singleline(&mut self.date);
                ui.add(field.desired_width(90.0).hint_text("YYYY-MM-DD"));
            }
        });
        if self.expires_at().is_none() {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, "Enter a day in the future, like 2027-01-31");
        }
    }
}

pub(crate) fn shown_date(time: DateTime<Utc>) -> String {
    time.with_timezone(&Local).format(DATE).to_string()
}

/// The questions before photos are published.
pub(crate) struct PublishDialog {
    photos: Vec<(ImageId, String)>,
    /// Those that photos can be added to.
    existing: Vec<Gallery>,
    /// `None` for a new gallery.
    chosen: Option<Uuid>,
    name: String,
    terms: Terms,
    metadata: GalleryMetadata,
}

enum Answer {
    Publish,
    Cancel,
    /// Show the watermark in the Export module.
    ChangeWatermark,
}

impl PublishDialog {
    fn is_complete(&self) -> bool {
        self.chosen.is_some() || (!self.name.trim().is_empty() && self.terms.expires_at().is_some())
    }

    fn ui(&mut self, ui: &mut egui::Ui, watermark: Option<&WatermarkConfig>) -> Option<Answer> {
        let mut answer = None;
        ui.set_width(420.0);
        ui.heading(format!("Publish {}", photo_count(self.photos.len())));
        let height = ui.ctx().content_rect().height() - 180.0;
        egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| {
                ui.add_space(4.0);
                self.ui_gallery(ui);
                ui.add_space(6.0);
                match self
                    .existing
                    .iter()
                    .find(|other| Some(other.id) == self.chosen)
                {
                    Some(gallery) => ui_existing(ui, gallery),
                    None => {
                        self.terms.ui(ui);
                        ui.add_space(6.0);
                        self.ui_metadata(ui);
                    }
                }
                ui.add_space(6.0);
                ui.strong("Watermark");
                ui.horizontal(|ui| {
                    match watermark {
                        Some(watermark) => ui.label(format!("“{}”", watermark.text)),
                        None => ui.label("None. Visitors can download the pictures without one"),
                    };
                    if ui.link("Change").clicked() {
                        answer = Some(Answer::ChangeWatermark);
                    }
                });
                ui.add_space(6.0);
                ui.weak(estimate_text(self.photos.len()));
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let button = egui::Button::new("Publish");
            let button = ui.add_enabled(self.is_complete(), button);
            if button
                .on_disabled_hover_text("Enter a name and the end of the link first")
                .clicked()
            {
                answer = Some(Answer::Publish);
            }
            if ui.button("Cancel").clicked() {
                answer = Some(Answer::Cancel);
            }
        });
        answer
    }

    fn ui_gallery(&mut self, ui: &mut egui::Ui) {
        ui.strong("Gallery");
        if !self.existing.is_empty() {
            let chosen = (self.existing.iter()).find(|gallery| Some(gallery.id) == self.chosen);
            egui::ComboBox::from_id_salt("gallery")
                .selected_text(chosen.map_or("New gallery", |gallery| &gallery.name))
                .width(FIELD_WIDTH)
                .truncate()
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.chosen, None, "New gallery");
                    for gallery in &self.existing {
                        ui.push_id(gallery.id, |ui| {
                            let id = Some(gallery.id);
                            ui.selectable_value(&mut self.chosen, id, &gallery.name);
                        });
                    }
                });
        }
        if self.chosen.is_none() {
            ui.horizontal(|ui| {
                let name = ui.label("Name");
                let field = egui::TextEdit::singleline(&mut self.name);
                let field = field.desired_width(FIELD_WIDTH).char_limit(MAX_NAME);
                ui.add(field.hint_text("Visitors see it"))
                    .labelled_by(name.id);
            });
        }
    }

    fn ui_metadata(&mut self, ui: &mut egui::Ui) {
        ui.strong("Send with the photos");
        ui.weak("Everything else stays on this computer. This cannot be changed later.");
        let metadata = &mut self.metadata;
        ui.toggle(&mut metadata.title, "Title");
        ui.toggle(&mut metadata.caption, "Caption");
        ui.toggle(&mut metadata.capture_time, "Capture time");
        ui.toggle(&mut metadata.camera, "Camera and exposure");
        ui.toggle(&mut metadata.copyright, "Creator and copyright")
            .on_hover_text("Inside of the pictures. The gallery does not show it");
        ui.toggle(&mut metadata.location, "Location")
            .on_hover_text("Visitors can see where the photos were taken");
    }
}

fn ui_existing(ui: &mut egui::Ui, gallery: &Gallery) {
    ui.label(format!(
        "Visitors may: {}. The link ends on {}.",
        gallery.rights.name(),
        shown_date(gallery.expires_at)
    ));
    ui.label(if gallery.metadata.location {
        "This gallery shows the location of its photos."
    } else {
        "This gallery does not show the location of its photos."
    });
    ui.weak(
        "Photos that are in this gallery already get their new picture and keep the comments. \
         Browsers of visitors can show the old picture for some time. Titles and other metadata \
         stay as they were published.",
    );
}

fn estimate_text(photos: usize) -> String {
    let minutes = publish_estimate(photos).as_secs() / 60;
    let duration = match minutes {
        0 => return "You can go on working while the photos are sent.".into(),
        1 => "about a minute".to_string(),
        minutes => format!("about {minutes} minutes"),
    };
    format!(
        "This takes {duration} if the Hub has the usual limit of requests. You can go on working, \
         and close Lumenark. It continues at the next start."
    )
}

impl LumenarkApp {
    /// Where to send photos. Only files unless a Hub is connected.
    pub(crate) fn export_to(&self) -> ExportTo {
        if self.settings.collaboration.hub.has_galleries() && self.catalog.is_some() {
            self.settings.collaboration.gallery.export_to
        } else {
            ExportTo::Files
        }
    }

    /// Choose between files and a gallery. Nothing without a Hub.
    pub(crate) fn ui_export_to(&mut self, ui: &mut egui::Ui) {
        if !self.settings.collaboration.hub.has_galleries() || self.catalog.is_none() {
            return;
        }
        let choices = [
            (ExportTo::Files, "Files"),
            (ExportTo::Gallery, "Gallery"),
            (ExportTo::Both, "Both"),
        ];
        let export_to = &mut self.settings.collaboration.gallery.export_to;
        choice_row(ui, "Export to", export_to, &choices);
        ui.horizontal(|ui| {
            if ui.link("Show galleries").clicked() {
                self.open_galleries(ui.ctx());
            }
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
    }

    /// The pictures for galleries, which do not depend on the format of files.
    pub(crate) fn ui_gallery_pictures(&mut self, ui: &mut egui::Ui) {
        ui.strong("Gallery pictures");
        let settings = &mut self.settings.collaboration.gallery;
        let missing = missing_encoder(ImageFormat::Webp);
        ui.horizontal(|ui| {
            ui.label("Format");
            egui::ComboBox::from_id_salt("gallery format")
                .selected_text(match settings.format {
                    ImageFormat::Webp => "WebP",
                    _ => "JPEG",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut settings.format, ImageFormat::Jpeg, "JPEG");
                    ui.add_enabled_ui(missing.is_none(), |ui| {
                        ui.selectable_value(&mut settings.format, ImageFormat::Webp, "WebP")
                            .on_disabled_hover_text(missing.unwrap_or_default());
                    });
                });
        });
        ui.horizontal(|ui| {
            ui.label("Size");
            let name = |pixels: u32| format!("Long edge {pixels} px");
            egui::ComboBox::from_id_salt("gallery size")
                .selected_text(name(settings.long_edge))
                .show_ui(ui, |ui| {
                    for pixels in GalleryPictures::LONG_EDGES {
                        ui.selectable_value(&mut settings.long_edge, pixels, name(pixels));
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label("Quality");
            ui.add(egui::Slider::new(&mut settings.quality, 1..=100));
        });
        ui.weak("Colors are sRGB. Originals are never sent to a gallery.");
    }

    /// Ask how to publish the queued photos.
    pub(crate) fn open_publish_dialog(&mut self) {
        let photos = self.export_state.next_photos();
        if photos.is_empty() {
            return;
        }
        let project = self.export_state.project;
        let folders = self.library.library.folders();
        let project = folders.iter().find(|folder| Some(folder.id) == project);
        let server = self.hub_server();
        let now = Utc::now();
        let existing = self.galleries.list().filter(|gallery| {
            Some(&gallery.server) == server.as_ref()
                && gallery.state != GalleryState::Ended
                && gallery.expires_at > now
        });
        let settings = &self.settings.collaboration.gallery;
        self.galleries.dialog = Some(PublishDialog {
            photos,
            existing: existing.cloned().collect(),
            chosen: None,
            name: project
                .map(|project| project.name.clone())
                .unwrap_or_default(),
            terms: Terms::new(settings),
            metadata: GalleryMetadata {
                location: false,
                ..settings.metadata
            },
        });
    }

    pub(crate) fn ui_publish_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.galleries.dialog.take() else {
            return;
        };
        let watermark = self.export_watermark().filter(|config| !config.is_empty());
        let modal = egui::Modal::new(egui::Id::unique("publish"))
            .show(ctx, |ui| dialog.ui(ui, watermark.as_ref()));
        match modal.inner {
            Some(Answer::Publish) => self.publish(ctx, dialog, watermark.as_ref()),
            Some(Answer::ChangeWatermark) => {
                self.show_status("The watermark is in the Export module on the right");
            }
            Some(Answer::Cancel) => {}
            None if modal.should_close() => {}
            None => self.galleries.dialog = Some(dialog),
        }
    }

    /// Store the photos in the queue for the Hub, and export files as well if the user chose both.
    fn publish(
        &mut self,
        ctx: &egui::Context,
        dialog: PublishDialog,
        watermark: Option<&WatermarkConfig>,
    ) {
        // The edits are read from the catalog when it is the turn of a photo.
        if let Err(e) = self.save_edits() {
            self.show_error(
                "The photos were not published, because edits cannot be saved",
                &e,
            );
            return;
        }
        let (Some(server), Some(catalog)) = (self.hub_server(), &self.catalog) else {
            self.show_status("Connect to a Lumenark Hub first");
            return;
        };
        let settings = &mut self.settings.collaboration.gallery;
        let mut existing = dialog.existing.into_iter();
        let gallery = match existing.find(|gallery| Some(gallery.id) == dialog.chosen) {
            Some(gallery) => {
                // It may have changed since the dialog was opened.
                let gallery = catalog
                    .gallery(gallery.id)
                    .ok()
                    .flatten()
                    .unwrap_or(gallery);
                let pictures = GalleryPictures {
                    sharpening: self.settings.output_sharpening(),
                    uses_camera_jpeg: self.settings.export_camera_jpeg,
                    ..gallery.pictures
                };
                Gallery {
                    state: GalleryState::Publishing,
                    problem: None,
                    pictures,
                    ..gallery
                }
            }
            None => {
                let Some(expires_at) = dialog.terms.expires_at() else {
                    return;
                };
                settings.rights = dialog.terms.rights;
                settings.brings_back = dialog.terms.brings_back;
                if let LinkEnd::Days(days) = dialog.terms.end {
                    settings.days = days;
                }
                settings.metadata = GalleryMetadata {
                    location: false,
                    ..dialog.metadata
                };
                let pictures = GalleryPictures {
                    format: settings.format,
                    long_edge: settings.long_edge,
                    quality: settings.quality,
                    sharpening: self.settings.output_sharpening(),
                    uses_camera_jpeg: self.settings.export_camera_jpeg,
                };
                Gallery {
                    id: Uuid::new_v4(),
                    server,
                    name: dialog.name.trim().to_string(),
                    rights: dialog.terms.rights,
                    brings_back: dialog.terms.brings_back,
                    expires_at,
                    metadata: dialog.metadata,
                    pictures,
                    state: GalleryState::Publishing,
                    problem: None,
                    created_at: Utc::now(),
                    collection: None,
                    share: None,
                    link: None,
                    has_all_feedback: false,
                }
            }
        };
        if let Err(e) = catalog.publish_photos(&gallery, &dialog.photos, watermark) {
            self.show_error("The photos were not published", &e);
            return;
        }
        self.save_settings();
        let count = photo_count(dialog.photos.len());
        self.show_status(format!("{count} added to the gallery “{}”", gallery.name));
        self.galleries.check();
        if self.export_to() == ExportTo::Both {
            self.run_export(ctx, false);
        } else {
            // They wait in the gallery now.
            self.export_state.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_end_of_the_link() {
        let mut terms = Terms::new(&GallerySettings::default());
        let days = |terms: &Terms| {
            let end = terms.expires_at();
            end.map(|end| (end - Utc::now()).num_hours() as f32 / 24.0)
        };
        assert!((29.0..=30.0).contains(&days(&terms).unwrap()));
        terms.end = LinkEnd::Date;
        // Until the end of the day.
        assert!((29.0..=31.1).contains(&days(&terms).unwrap()));
        for wrong in ["2020-01-01", "tomorrow", ""] {
            terms.date = wrong.into();
            assert_eq!(terms.expires_at(), None, "{wrong}");
        }
        terms.date = Local::now().format(DATE).to_string();
        assert!(terms.expires_at().is_some());
    }

    #[test]
    fn test_settings_of_the_last_gallery() {
        let settings = GallerySettings::default();
        assert_eq!(settings.export_to, ExportTo::Files);
        assert_eq!(settings.days, 30);
        assert!(!settings.metadata.location);
        let old: GallerySettings = serde_json::from_str(r#"{"days": 7}"#).unwrap();
        assert_eq!((old.days, old.long_edge), (7, 2560));
    }

    #[test]
    fn test_estimate() {
        assert!(!estimate_text(2).contains("minutes"));
        assert!(estimate_text(100).contains("20 minutes"));
    }
}

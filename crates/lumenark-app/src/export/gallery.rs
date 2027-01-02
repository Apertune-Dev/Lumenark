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
use crate::export::watermark::watermark_label;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::toggle::ToggleUi;

const DATE: &str = "%Y-%m-%d";
/// How long links work, in days. The labels come from [`MessageId::GalleryLinkEnd`].
const DURATIONS: [u32; 4] = [7, 30, 90, 365];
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

/// Stable select key for where the Export module sends photos.
fn export_to_key(export_to: ExportTo) -> &'static str {
    match export_to {
        ExportTo::Files => "files",
        ExportTo::Gallery => "gallery",
        ExportTo::Both => "both",
    }
}

/// The label for a destination in the active catalog.
fn export_to_label(localization: &Localizer, export_to: ExportTo) -> String {
    let args = MessageArgs::new().with("choice", export_to_key(export_to));
    localization.format(MessageId::GalleryExportToChoice, &args)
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

/// Stable select key for the end of a link; other day counts use the date.
fn link_end_key(end: LinkEnd) -> &'static str {
    match end {
        LinkEnd::Days(7) => "week",
        LinkEnd::Days(30) => "month",
        LinkEnd::Days(90) => "three-months",
        LinkEnd::Days(365) => "year",
        LinkEnd::Days(_) | LinkEnd::Date => "date",
    }
}

/// The label for the end of a link in the active catalog.
fn link_end_label(localization: &Localizer, end: LinkEnd) -> String {
    let args = MessageArgs::new().with("end", link_end_key(end));
    localization.format(MessageId::GalleryLinkEnd, &args)
}

/// Stable select key for visitor rights; serialized enum names stay in core.
pub(crate) fn rights_key(rights: VisitorRights) -> &'static str {
    match rights {
        VisitorRights::View => "view",
        VisitorRights::Comment => "comment",
        VisitorRights::CommentAndRate => "comment-and-rate",
    }
}

/// Display visitor rights through the app catalog, not core's English name.
fn rights_label(localization: &Localizer, rights: VisitorRights) -> String {
    let args = MessageArgs::new().with("rights", rights_key(rights));
    localization.format(MessageId::GalleryRights, &args)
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

    pub fn ui(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        let labels = VisitorRights::ALL.map(|rights| rights_label(localization, rights));
        let rights: Vec<_> = VisitorRights::ALL
            .into_iter()
            .zip(labels.iter())
            .map(|(rights, label)| (rights, label.as_str()))
            .collect();
        ui.strong(localization.text(MessageId::GalleryVisitorsMay));
        segmented(ui, &mut self.rights, &rights);
        ui.weak(match self.rights {
            VisitorRights::View => localization.text(MessageId::GalleryRightsViewHint),
            VisitorRights::Comment => localization.text(MessageId::GalleryRightsCommentHint),
            VisitorRights::CommentAndRate => {
                localization.text(MessageId::GalleryRightsCommentAndRateHint)
            }
        });
        ui.add_space(6.0);
        ui.strong(localization.text(MessageId::GalleryBringBack));
        // Shown as they are used. The choices return if visitors may do more again.
        let mut shown = self.brings_back.within(self.rights);
        let before = shown;
        ui.add_enabled_ui(self.rights >= VisitorRights::Comment, |ui| {
            ui.toggle(
                &mut shown.comments,
                localization.text(MessageId::GalleryBringBackComments),
            )
            .on_disabled_hover_text(localization.text(MessageId::GalleryBringBackCommentsDisabled));
        });
        ui.add_enabled_ui(self.rights >= VisitorRights::CommentAndRate, |ui| {
            ui.toggle(
                &mut shown.ratings,
                localization.text(MessageId::GalleryBringBackRatings),
            )
            .on_disabled_hover_text(localization.text(MessageId::GalleryBringBackRatingsDisabled));
        });
        if shown.comments != before.comments {
            self.brings_back.comments = shown.comments;
        }
        if shown.ratings != before.ratings {
            self.brings_back.ratings = shown.ratings;
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.strong(localization.text(MessageId::GalleryLinkEnds));
            egui::ComboBox::from_id_salt("end of the link")
                .selected_text(link_end_label(localization, self.end))
                .show_ui(ui, |ui| {
                    for days in DURATIONS {
                        let end = LinkEnd::Days(days);
                        ui.selectable_value(&mut self.end, end, link_end_label(localization, end));
                    }
                    ui.selectable_value(
                        &mut self.end,
                        LinkEnd::Date,
                        link_end_label(localization, LinkEnd::Date),
                    );
                });
            if self.end == LinkEnd::Date {
                let field = egui::TextEdit::singleline(&mut self.date);
                ui.add(
                    field
                        .desired_width(90.0)
                        .hint_text(localization.text(MessageId::GalleryDateHint)),
                );
            }
        });
        if self.expires_at().is_none() {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, localization.text(MessageId::GalleryDateInvalid));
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

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        watermark: Option<&WatermarkConfig>,
        localization: &Localizer,
        publish_enabled: bool,
    ) -> Option<Answer> {
        let mut answer = None;
        ui.set_width(420.0);
        let args = MessageArgs::new().with("count", self.photos.len());
        ui.heading(localization.format(MessageId::GalleryPublishHeading, &args));
        let height = ui.ctx().content_rect().height() - 180.0;
        egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| {
                ui.add_space(4.0);
                self.ui_gallery(ui, localization);
                ui.add_space(6.0);
                match self
                    .existing
                    .iter()
                    .find(|other| Some(other.id) == self.chosen)
                {
                    Some(gallery) => ui_existing(ui, gallery, localization),
                    None => {
                        self.terms.ui(ui, localization);
                        ui.add_space(6.0);
                        self.ui_metadata(ui, localization);
                    }
                }
                ui.add_space(6.0);
                ui.strong(localization.text(MessageId::ExportWatermark));
                ui.horizontal(|ui| {
                    match watermark {
                        Some(watermark) => {
                            let label = watermark_label(localization, watermark);
                            let args = MessageArgs::new().with("text", label.as_str());
                            ui.label(localization.format(MessageId::GalleryWatermarkValue, &args))
                        }
                        None => ui.label(localization.text(MessageId::GalleryWatermarkNone)),
                    };
                    if ui
                        .link(localization.text(MessageId::ActionChange))
                        .clicked()
                    {
                        answer = Some(Answer::ChangeWatermark);
                    }
                });
                ui.add_space(6.0);
                ui.weak(estimate_text(self.photos.len(), localization));
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let button = egui::Button::new(localization.text(MessageId::GalleryPublish));
            let button = ui.add_enabled(self.is_complete() && publish_enabled, button);
            if button
                .on_disabled_hover_text(localization.text(MessageId::GalleryPublishDisabledHint))
                .clicked()
            {
                answer = Some(Answer::Publish);
            }
            if ui
                .button(localization.text(MessageId::DialogCancel))
                .clicked()
            {
                answer = Some(Answer::Cancel);
            }
        });
        answer
    }

    fn ui_gallery(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.strong(localization.text(MessageId::GallerySection));
        if !self.existing.is_empty() {
            let chosen = (self.existing.iter()).find(|gallery| Some(gallery.id) == self.chosen);
            let new_gallery = localization.text(MessageId::GalleryNewGallery);
            egui::ComboBox::from_id_salt("gallery")
                .selected_text(chosen.map_or(new_gallery.as_str(), |gallery| gallery.name.as_str()))
                .width(FIELD_WIDTH)
                .truncate()
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.chosen, None, new_gallery.as_str());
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
                let name = ui.label(localization.text(MessageId::GalleryName));
                let field = egui::TextEdit::singleline(&mut self.name);
                let field = field.desired_width(FIELD_WIDTH).char_limit(MAX_NAME);
                ui.add(field.hint_text(localization.text(MessageId::GalleryNameHint)))
                    .labelled_by(name.id);
            });
        }
    }

    fn ui_metadata(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.strong(localization.text(MessageId::GallerySendWith));
        ui.weak(localization.text(MessageId::GallerySendWithHint));
        let metadata = &mut self.metadata;
        ui.toggle(
            &mut metadata.title,
            localization.text(MessageId::GalleryMetadataTitle),
        );
        ui.toggle(
            &mut metadata.caption,
            localization.text(MessageId::GalleryMetadataCaption),
        );
        ui.toggle(
            &mut metadata.capture_time,
            localization.text(MessageId::GalleryMetadataCaptureTime),
        );
        ui.toggle(
            &mut metadata.camera,
            localization.text(MessageId::GalleryMetadataCamera),
        );
        ui.toggle(
            &mut metadata.copyright,
            localization.text(MessageId::GalleryMetadataCopyright),
        )
        .on_hover_text(localization.text(MessageId::GalleryMetadataCopyrightHint));
        ui.toggle(
            &mut metadata.location,
            localization.text(MessageId::GalleryMetadataLocation),
        )
        .on_hover_text(localization.text(MessageId::GalleryMetadataLocationHint));
    }
}

fn ui_existing(ui: &mut egui::Ui, gallery: &Gallery, localization: &Localizer) {
    let end = shown_date(gallery.expires_at);
    let args = MessageArgs::new()
        .with("rights", rights_key(gallery.rights))
        .with("end", end.as_str());
    ui.label(localization.format(MessageId::GalleryExistingTerms, &args));
    ui.label(if gallery.metadata.location {
        localization.text(MessageId::GalleryExistingLocationShown)
    } else {
        localization.text(MessageId::GalleryExistingLocationNotShown)
    });
    ui.weak(localization.text(MessageId::GalleryExistingPhotosHint));
}

fn estimate_text(photos: usize, localization: &Localizer) -> String {
    let minutes = publish_estimate(photos).as_secs() / 60;
    if minutes == 0 {
        return localization.text(MessageId::GalleryEstimateNow);
    }
    // The message owns the one/other plural of the minutes.
    let args = MessageArgs::new().with("minutes", minutes);
    localization.format(MessageId::GalleryEstimateMinutes, &args)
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
        let files = export_to_label(&self.localization, ExportTo::Files);
        let gallery = export_to_label(&self.localization, ExportTo::Gallery);
        let both = export_to_label(&self.localization, ExportTo::Both);
        let choices = [
            (ExportTo::Files, files.as_str()),
            (ExportTo::Gallery, gallery.as_str()),
            (ExportTo::Both, both.as_str()),
        ];
        let export_to = &mut self.settings.collaboration.gallery.export_to;
        let label = self.localization.text(MessageId::GalleryExportTo);
        choice_row(ui, &label, export_to, &choices);
        let show_galleries = self.localization.text(MessageId::GalleryShowGalleries);
        ui.horizontal(|ui| {
            if ui.link(show_galleries).clicked() {
                self.open_galleries(ui.ctx());
            }
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
    }

    /// The pictures for galleries, which do not depend on the format of files.
    pub(crate) fn ui_gallery_pictures(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.strong(localization.text(MessageId::GalleryPictures));
        let settings = &mut self.settings.collaboration.gallery;
        let missing = missing_encoder(&localization, ImageFormat::Webp);
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::ExportFormat));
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
            ui.label(localization.text(MessageId::ExportSize));
            let name = |pixels: u32| {
                let args = MessageArgs::new()
                    .with("kind", "long-edge")
                    .with("pixels", pixels as u64)
                    .with("percent", 0_u64);
                localization.format(MessageId::ExportResizeLabel, &args)
            };
            egui::ComboBox::from_id_salt("gallery size")
                .selected_text(name(settings.long_edge))
                .show_ui(ui, |ui| {
                    for pixels in GalleryPictures::LONG_EDGES {
                        ui.selectable_value(&mut settings.long_edge, pixels, name(pixels));
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::ExportQuality));
            ui.add(egui::Slider::new(&mut settings.quality, 1..=100));
        });
        ui.weak(localization.text(MessageId::GalleryColorsHint));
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
        // When files are exported as well, the export starts only once the
        // check for the current queue and format is final, so that the
        // warning was shown. The check runs while the dialog is open; the
        // settings can change the format meanwhile.
        let files_too = self.export_to() == ExportTo::Both;
        if files_too {
            self.ensure_credentials_check(ctx);
        }
        let publish_enabled = !files_too || self.credentials_check_final();
        let modal = egui::Modal::new(egui::Id::unique("publish")).show(ctx, |ui| {
            dialog.ui(ui, watermark.as_ref(), &self.localization, publish_enabled)
        });
        match modal.inner {
            Some(Answer::Publish) => self.publish(ctx, dialog, watermark.as_ref()),
            Some(Answer::ChangeWatermark) => {
                self.show_message(
                    MessageId::GalleryStatusWatermarkLocation,
                    &MessageArgs::new(),
                );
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
            self.show_message_error(MessageId::ErrorGalleryEditsSave, &e);
            return;
        }
        let (Some(server), Some(catalog)) = (self.hub_server(), &self.catalog) else {
            self.show_message(MessageId::GalleryStatusConnectHub, &MessageArgs::new());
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
            self.show_message_error(MessageId::ErrorGalleryPublish, &e);
            return;
        }
        self.save_settings();
        let args = MessageArgs::new()
            .with("count", dialog.photos.len())
            .with("name", gallery.name.as_str());
        self.show_message(MessageId::StatusGalleryAdded, &args);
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
        let localization = Localizer::bootstrap();
        assert!(!estimate_text(2, &localization).contains("minutes"));
        assert!(estimate_text(1000, &localization).contains("3 minutes"));
        assert_eq!(
            estimate_text(2, &localization),
            "You can go on working while the photos are sent."
        );
        assert_eq!(
            estimate_text(400, &localization),
            "This takes about a minute if the Hub has the usual limit of requests. You can go on \
             working, and close Lumenark. It continues at the next start."
        );
        assert_eq!(
            estimate_text(1000, &localization),
            "This takes about 3 minutes if the Hub has the usual limit of requests. You can go on \
             working, and close Lumenark. It continues at the next start."
        );
    }

    #[test]
    fn gallery_labels_use_stable_select_keys() {
        let localization = Localizer::bootstrap();
        for (end, key, label) in [
            (LinkEnd::Days(7), "week", "In 7 days"),
            (LinkEnd::Days(30), "month", "In 30 days"),
            (LinkEnd::Days(90), "three-months", "In 90 days"),
            (LinkEnd::Days(365), "year", "In a year"),
            (LinkEnd::Days(14), "date", "On a date"),
            (LinkEnd::Date, "date", "On a date"),
        ] {
            assert_eq!(link_end_key(end), key);
            assert_eq!(link_end_label(&localization, end), label);
        }
        for (rights, key, label) in [
            (VisitorRights::View, "view", "View"),
            (VisitorRights::Comment, "comment", "Comment"),
            (
                VisitorRights::CommentAndRate,
                "comment-and-rate",
                "Comment and rate",
            ),
        ] {
            assert_eq!(rights_key(rights), key);
            assert_eq!(rights_label(&localization, rights), label);
        }
        for (export_to, key, label) in [
            (ExportTo::Files, "files", "Files"),
            (ExportTo::Gallery, "gallery", "Gallery"),
            (ExportTo::Both, "both", "Both"),
        ] {
            assert_eq!(export_to_key(export_to), key);
            assert_eq!(export_to_label(&localization, export_to), label);
        }
    }
}

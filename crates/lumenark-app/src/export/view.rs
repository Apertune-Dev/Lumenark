//! The Export module: one place for exporting one photo or many.
//!
//! Photos arrive through a queue: an export action in Develop adds the
//! open photo, and one in the Library queues the selection. The module
//! shows the queue, the export settings, and the builtin presets.
//! [`crate::export::run`] runs the export.

use std::path::PathBuf;

use eframe::egui::{self, Align2, Color32, Rect, Sense, pos2, vec2};
use lumenark_core::{
    CodecDetail, ColorSpace, ExportColor, ImageFormat, ImageId, MetadataChoice, Place,
    PrinterProfile, RenderingIntent, ResizeTarget, SharpenPreset,
};
use lumenark_services::{ExportDestination, OutputColor, OverwritePolicy};

use crate::app::{LumenarkApp, Module};
use crate::controls::choice_row;
use crate::export::gallery::ExportTo;
use crate::export::run::{QueueOrigin, QueuedPhoto, describe, export_keeps_credentials};
use crate::export::watermark::WatermarkOwner;
use crate::library::view::{
    FOOTER, GridLayout, paint_badge, paint_missing_codec_export, paint_no_preview_text,
    paint_texture,
};
use crate::localization::{Localizer, MessageArgs, MessageId, codec_detail_text};
use crate::settings::ui_black_point;
use crate::thumbnail_textures::ThumbnailFailure;
use crate::toggle::ToggleUi;

/// File formats offered in the Export module, with their raw names. The names
/// stay the same in every catalog. The DNG copy is offered last; its label is
/// localized in [`format_label`].
const FORMATS: [(ImageFormat, &str); 5] = [
    (ImageFormat::Jpeg, "JPEG"),
    (ImageFormat::Png, "PNG"),
    (ImageFormat::Tiff, "TIFF"),
    (ImageFormat::Webp, "WebP"),
    (ImageFormat::Avif, "AVIF"),
];

/// Common sizes of exported photos.
const RESIZES: [Option<ResizeTarget>; 5] = [
    None,
    Some(ResizeTarget::LongEdge(1024)),
    Some(ResizeTarget::LongEdge(1080)),
    Some(ResizeTarget::LongEdge(2048)),
    Some(ResizeTarget::LongEdge(4096)),
];

/// What the user can choose as the size in pixels, or percent.
const EXPORT_PIXELS: std::ops::RangeInclusive<u32> = 16..=65_535;
const EXPORT_MEGAPIXELS: std::ops::RangeInclusive<f64> = 0.1..=400.0;
const EXPORT_PERCENT: std::ops::RangeInclusive<u16> = 1..=99;
/// The same if photos can be enlarged.
const ENLARGED_PERCENT: std::ops::RangeInclusive<u16> = 1..=400;

/// Sizes for enlarged photos.
const ENLARGED: [ResizeTarget; 2] = [ResizeTarget::Percent(200), ResizeTarget::Percent(400)];

/// What to do when the destination file exists. The labels come from the catalog.
const POLICIES: [OverwritePolicy; 4] = [
    OverwritePolicy::Error,
    OverwritePolicy::Rename,
    OverwritePolicy::Skip,
    OverwritePolicy::Overwrite,
];

/// Width of a queued photo.
const PHOTO_WIDTH: f32 = 150.0;
/// Height of the queue below the preview. Shows one row and the start of the next one.
const QUEUE_HEIGHT: f32 = 210.0;

pub(crate) fn pick_profile(localization: &Localizer) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::FileFilterColorProfiles),
            &["icc", "icm", "ICC", "ICM"],
        )
        .pick_file()
}

/// The colors with another ICC file. Another paper usually needs the same intent.
pub(crate) fn with_profile(color: &ExportColor, path: PathBuf) -> ExportColor {
    ExportColor::Profile(match color {
        ExportColor::Profile(profile) => PrinterProfile {
            path,
            ..profile.clone()
        },
        ExportColor::Standard(_) => PrinterProfile {
            path,
            intent: RenderingIntent::default(),
            black_point_compensation: true,
        },
    })
}

/// How to convert colors to an ICC profile.
pub(crate) fn ui_profile_options(
    ui: &mut egui::Ui,
    profile: &mut PrinterProfile,
    localization: &Localizer,
) {
    ui.horizontal(|ui| {
        ui.label(localization.text(MessageId::ExportIntent));
        egui::ComboBox::from_id_salt("export intent")
            .selected_text(intent_label(localization, profile.intent))
            .show_ui(ui, |ui| {
                for intent in RenderingIntent::ALL {
                    ui.selectable_value(
                        &mut profile.intent,
                        intent,
                        intent_label(localization, intent),
                    );
                }
            })
            .response
            .on_hover_text(localization.text(MessageId::ExportIntentHint));
    });
    ui_black_point(ui, &mut profile.black_point_compensation, localization);
}

impl LumenarkApp {
    /// Queue photos for export and switch to the Export module.
    ///
    /// `preset` names a preset to apply, e.g. the project's default.
    pub(crate) fn queue_export(&mut self, ids: Vec<ImageId>, preset: Option<&str>) {
        let ids = self.library.with_originals(ids);
        if self.export_state.is_running() {
            self.show_message(MessageId::ExportStatusWaitFinished, &MessageArgs::new());
            self.set_module(Module::Export);
            return;
        }
        let is_dropped = |photo: &&QueuedPhoto| !ids.contains(&photo.id);
        let dropped = self.export_state.unfinished().filter(is_dropped).count();
        let queue = ids.iter().map(|id| self.queued_photo(*id)).collect();
        let origin = self.export_origin();
        self.export_state.set_queue(queue, origin);
        if dropped > 0 {
            let args = MessageArgs::new().with("count", dropped);
            self.show_message(MessageId::ExportStatusDropped, &args);
        }
        self.set_module(Module::Export);
        if let Some(name) = preset
            && !self.apply_export_preset(name)
        {
            let args = MessageArgs::new().with("name", name);
            self.show_message(MessageId::ExportStatusPresetMissing, &args);
        }
    }

    fn queued_photo(&self, id: ImageId) -> QueuedPhoto {
        let catalog = self.catalog.as_ref();
        let stored = catalog.and_then(|catalog| catalog.get_image(id).ok());
        let session = self.session.as_ref().map(|session| session.image_ref());
        match (&stored, session) {
            (Some((image, _)), _) => QueuedPhoto::new(image),
            (None, Some(image)) if image.id == id => QueuedPhoto::new(image),
            _ => QueuedPhoto::unknown(id),
        }
    }

    /// The project and the virtual folder that photos are queued from.
    fn export_origin(&self) -> QueueOrigin {
        let library = &self.library;
        let project = library.library.project_for_place(&library.place);
        let place = match library.place {
            Place::Folder(id) => Some(id),
            _ => None,
        };
        let project = project.map(|project| project.id);
        QueueOrigin {
            project,
            place,
            files: project.and_then(|project| self.project_export_files(project)),
        }
    }

    /// Add the photo that is open in Develop to the queue, and stay there.
    pub(crate) fn add_open_photo_to_export(&mut self) {
        let Some(session) = &self.session else {
            return;
        };
        let photo = self.queued_photo(session.image_ref().id);
        let filename = photo.filename.clone();
        let variant = photo.variant;
        let origin = self.export_origin();
        let project = origin.project;
        let copy_kind = if variant == 0 { "zero" } else { "nonzero" };
        if self.export_state.add(photo, origin) {
            let count = self.export_state.unfinished().count();
            let project_kind = if self.export_state.project == project {
                "same"
            } else if self.has_files_of_project() {
                "folder"
            } else {
                "different"
            };
            let args = MessageArgs::new()
                .with("filename", filename.as_str())
                .with("copy-kind", copy_kind)
                .with("copy", variant as u64)
                .with("count", count)
                .with("project-kind", project_kind);
            self.show_message(MessageId::ExportStatusQueued, &args);
        } else {
            let args = MessageArgs::new()
                .with("filename", filename.as_str())
                .with("copy-kind", copy_kind)
                .with("copy", variant as u64);
            self.show_message(MessageId::ExportStatusQueuedAlready, &args);
        }
    }

    /// Whether there is anything to export: queued photos, or those that would be queued.
    pub(crate) fn can_export(&self) -> bool {
        if !self.export_state.queue().is_empty() {
            return true;
        }
        if self.module == Module::Library {
            let selected = self.library.with_originals(self.library.selected());
            return selected.iter().any(|id| !self.library.is_missing(*id));
        }
        self.session.is_some()
    }

    /// Switch to the Export module. If no photo waits in the queue, it gets the photos that are
    /// selected in the Library, or the one that is open in Develop.
    pub(crate) fn open_export(&mut self) {
        if self.module == Module::Export {
            return;
        }
        if self.export_state.is_done() {
            if self.module == Module::Library {
                let mut ids = self.library.with_originals(self.library.selected());
                ids.retain(|id| !self.library.is_missing(*id));
                if !ids.is_empty() {
                    return self.export_from_library(ids);
                }
            } else if let Some(session) = &self.session {
                return self.queue_export(vec![session.image_ref().id], None);
            }
        }
        let left_over = self.export_state.left_over();
        if left_over > 0 {
            // The user may expect the selected photos instead.
            let args = MessageArgs::new().with("count", left_over);
            self.show_message(MessageId::ExportStatusLeftOver, &args);
        }
        self.set_module(Module::Export);
    }

    /// Queue photos with the export preset of the current project.
    pub(crate) fn export_from_library(&mut self, ids: Vec<ImageId>) {
        let settings = self.current_project_settings();
        let preset = settings.and_then(|settings| settings.export_preset.clone());
        self.queue_export(ids, preset.as_deref());
    }

    /// Render the Export module: presets left, photos center, settings right.
    pub(crate) fn ui_export(&mut self, ui: &mut egui::Ui) {
        self.export_state.show();
        // They are about files.
        if self.export_to() != ExportTo::Gallery {
            egui::Panel::left("export_presets")
                .default_size(190.0)
                .show(ui, |ui| self.ui_export_presets(ui));
        }
        egui::Panel::right("export_settings")
            .default_size(300.0)
            .size_range(240.0..=500.0)
            .show(ui, |ui| self.ui_export_settings(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            // Another photo would look like it is exported.
            let open = self.session.as_ref().map(|session| session.image_ref().id);
            let is_queued = |id| self.export_state.queue().iter().any(|photo| photo.id == id);
            if open.is_some_and(is_queued) {
                let height = (ui.available_height() - QUEUE_HEIGHT).max(120.0);
                ui.allocate_ui(egui::vec2(ui.available_width(), height), |ui| {
                    self.ui_canvas(ui);
                });
                ui.separator();
            }
            self.ui_export_queue(ui);
        });
    }

    fn ui_export_queue(&mut self, ui: &mut egui::Ui) {
        let count = self.export_state.queue().len();
        let args = MessageArgs::new().with("count", count);
        let header = self
            .localization
            .format(MessageId::ExportQueueHeader, &args);
        let clear = self.localization.text(MessageId::ExportQueueClear);
        ui.horizontal(|ui| {
            ui.strong(header);
            let button = egui::Button::new(clear);
            let is_running = self.export_state.is_running();
            if count > 0 && ui.add_enabled(!is_running, button).clicked() {
                self.export_state.clear();
            }
        });
        ui.add_space(4.0);
        // The button above may have removed all photos.
        let count = self.export_state.queue().len();
        if count == 0 {
            ui.weak(self.localization.text(MessageId::ExportQueueEmpty));
            return;
        }
        let (mut shown, mut removed) = (Vec::new(), None);
        let layout = GridLayout::new(ui.available_width(), PHOTO_WIDTH, count);
        egui::ScrollArea::vertical()
            .id_salt("export_queue")
            .auto_shrink(false)
            .show_viewport(ui, |ui, viewport| {
                ui.set_height(layout.height());
                ui.set_width(ui.available_width());
                let origin = ui.max_rect().min;
                for index in layout.shown(viewport) {
                    let photo = &self.export_state.queue()[index];
                    shown.push(photo.id);
                    if self.ui_queued_photo(ui, photo, layout.rect(origin, index)) {
                        removed = Some(index);
                    }
                }
            });
        self.request_thumbnails(ui.ctx(), &shown);
        if let Some(index) = removed {
            self.export_state.remove_at(index);
        }
    }

    /// Render the thumbnail and the name of a queued photo. Returns whether to remove it.
    fn ui_queued_photo(&self, ui: &mut egui::Ui, queued: &QueuedPhoto, rect: Rect) -> bool {
        let id = queued.id;
        let visuals = ui.visuals();
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
        let photo = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - FOOTER));
        let photo = photo.shrink(4.0);
        let thumbnails = &self.library.thumbnails;
        if let Some(texture) = thumbnails.get(id) {
            paint_texture(&painter, texture, photo, Color32::WHITE);
        } else if let Some(ThumbnailFailure::MissingCodec(missing)) = thumbnails.failure(id) {
            let hover = ui.scope_id().with((id, "missing_codec"));
            let weak = visuals.weak_text_color();
            // The neutral ThumbnailFailure carries the stable MissingCodecKind;
            // Export's policy preserves its legacy Custom bytes while known
            // kinds use the shared localized mapper and its OS variants.
            paint_missing_codec_export(
                ui,
                &painter,
                photo,
                weak,
                hover,
                missing,
                &self.localization,
            );
        } else if thumbnails.has_failed(id) || self.catalog.is_none() {
            paint_no_preview_text(
                &painter,
                photo,
                visuals.weak_text_color(),
                &self.localization.text(MessageId::LibraryNoPreview),
            );
        }
        let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - FOOTER), rect.max);
        let label = egui::Label::new(
            egui::RichText::new(queued.display_label(&self.localization)).size(12.0),
        );
        // Shows the whole name when hovered if it is too long.
        let mut line = ui.new_child(egui::UiBuilder::new().max_rect(line.shrink2(vec2(8.0, 0.0))));
        line.horizontal_centered(|ui| ui.add(label.truncate()));

        let is_running = self.export_state.is_running();
        if let Some(state) = &queued.state {
            let (text, color, details) = describe(state, is_running, &self.localization);
            let (corner, align) = (photo.left_bottom(), Align2::LEFT_BOTTOM);
            paint_badge(&painter, corner, align, &text, color);
            if let Some(details) = details {
                let response = ui.interact(photo, ui.scope_id().with(id), Sense::hover());
                response.on_hover_text(details);
            }
        }
        if is_running {
            return false;
        }

        let size = vec2(20.0, 20.0);
        let corner = Rect::from_min_size(pos2(photo.right() - size.x, photo.top()), size);
        let button = egui::Button::new(egui::RichText::new("✖").size(11.0).color(Color32::WHITE))
            .fill(Color32::from_black_alpha(190));
        ui.push_id(id, |ui| ui.put(corner, button))
            .inner
            .on_hover_text(self.localization.text(MessageId::ExportQueueRemoveHint))
            .clicked()
    }

    fn ui_export_settings(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(8.0);
            self.ui_export_to(ui);
            let export_to = self.export_to();
            match export_to {
                ExportTo::Files => self.ui_export_choices(ui),
                ExportTo::Gallery => self.ui_gallery_choices(ui),
                ExportTo::Both => {
                    self.ui_export_choices(ui);
                    ui_between_sections(ui);
                    self.ui_gallery_pictures(ui);
                }
            }
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            if self.export_state.is_running() {
                self.ui_running_export(ui);
                return;
            }
            let has_destination =
                export_to == ExportTo::Gallery || self.export_files().is_complete();
            // Otherwise, photos would still have the old logo.
            let has_logo = !self.is_copying_logo(WatermarkOwner::Settings);
            let ready = !self.export_state.queue().is_empty() && has_destination && has_logo;
            self.ui_export_credentials_warning(ui, export_to);
            // An export starts only once the check for the current queue and
            // format is final, so that the warning above was shown. A pure
            // gallery publish writes no files and needs no check.
            let check_final = self.credentials_check_final();
            if export_to != ExportTo::Files {
                let text = match export_to {
                    ExportTo::Gallery => self.localization.text(MessageId::ExportActionPublish),
                    _ => self
                        .localization
                        .text(MessageId::ExportActionExportAndPublish),
                };
                let publish_ready = ready && (export_to == ExportTo::Gallery || check_final);
                let button = ui.add_enabled(publish_ready, export_action_button(ui, &text));
                let button = button
                    .on_hover_text(self.localization.text(MessageId::ExportActionPublishHint))
                    .on_disabled_hover_text(
                        self.localization.text(MessageId::ExportActionNotReadyHint),
                    );
                if button.clicked() {
                    self.open_publish_dialog();
                }
                if export_to == ExportTo::Both {
                    self.ui_export_problems(ui, self.export_files().is_complete() && has_logo);
                }
                return;
            }
            let text = self.localization.text(MessageId::ExportActionExport);
            let files_ready = ready && check_final;
            let button = ui.add_enabled(files_ready, export_action_button(ui, &text));
            let button = if files_ready {
                button.on_hover_text(self.localization.text(MessageId::ExportActionExportHint))
            } else {
                button.on_disabled_hover_text(
                    self.localization.text(MessageId::ExportActionNotReadyHint),
                )
            };
            if button.clicked() {
                self.run_export(ui.ctx(), false);
            }
            self.ui_export_problems(ui, self.export_files().is_complete() && has_logo);
        });
    }

    /// Warns before an export that it would not keep the Content Credentials
    /// of the queued photos. DNG exports are unchanged copies and keep them,
    /// so they get no warning. The check runs in the background and is shown
    /// once it matches the queue and the format.
    fn ui_export_credentials_warning(&mut self, ui: &mut egui::Ui, export_to: ExportTo) {
        // Publishing to a gallery has its own choices; the warning here is
        // about the files of an export.
        if export_to == ExportTo::Gallery {
            return;
        }
        let format = self.settings.export_format;
        if export_keeps_credentials(format) {
            return;
        }
        let ids: Vec<ImageId> = self
            .export_state
            .queue()
            .iter()
            .map(|photo| photo.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        self.ensure_credentials_check(ui.ctx());
        if let Some((checked, checked_format, with)) = &self.export_state.credentials_check
            && *checked == ids
            && *checked_format == format
            && *with > 0
        {
            let args = MessageArgs::new().with("count", *with);
            let text = self
                .localization
                .format(MessageId::ExportCredentialsLost, &args);
            ui.add_space(4.0);
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
    }

    /// Render how photos are exported. The settings have the same choices.
    pub(crate) fn ui_export_choices(&mut self, ui: &mut egui::Ui) {
        let sections = [
            Self::ui_export_file_section,
            Self::ui_export_size_section,
            Self::ui_export_metadata_section,
            Self::ui_export_watermark_section,
            Self::ui_export_save_section,
        ];
        for (index, ui_section) in sections.into_iter().enumerate() {
            if index > 0 {
                ui_between_sections(ui);
            }
            // The settings can be open at the same time.
            ui.push_id(index, |ui| ui_section(self, ui));
        }
    }

    /// Without the choices for files, which are not used.
    fn ui_gallery_choices(&mut self, ui: &mut egui::Ui) {
        self.ui_gallery_pictures(ui);
        ui.toggle(
            &mut self.settings.export_camera_jpeg,
            self.localization.text(MessageId::ExportCameraJpeg),
        )
        .on_hover_text(
            self.localization
                .text(MessageId::ExportCameraJpegPublishHint),
        );
        self.ui_export_sharpening(ui);
        ui_between_sections(ui);
        ui.strong(self.localization.text(MessageId::ExportWatermark));
        self.ui_watermark_choice(ui);
    }

    fn ui_export_file_section(&mut self, ui: &mut egui::Ui) {
        ui.strong(self.localization.text(MessageId::ExportFile));
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::ExportFormat));
            egui::ComboBox::from_id_salt("export format")
                .selected_text(format_label(
                    &self.localization,
                    self.settings.export_format,
                ))
                .show_ui(ui, |ui| {
                    ui_export_format_choices(
                        ui,
                        &mut self.settings.export_format,
                        &self.localization,
                    );
                });
        });
        if matches!(
            self.settings.export_format,
            ImageFormat::Jpeg | ImageFormat::Webp | ImageFormat::Avif
        ) {
            let is_webp = self.settings.export_format == ImageFormat::Webp;
            ui.horizontal(|ui| {
                ui.label(self.localization.text(MessageId::ExportQuality));
                let slider = egui::Slider::new(&mut self.settings.export_quality, 1..=100);
                ui.add_enabled(!is_webp || !self.settings.export_lossless, slider);
            });
            if is_webp {
                ui.toggle(
                    &mut self.settings.export_lossless,
                    self.localization.text(MessageId::ExportLossless),
                )
                .on_hover_text(self.localization.text(MessageId::ExportLosslessHint));
            }
        }
        if matches!(
            self.settings.export_format,
            ImageFormat::Png | ImageFormat::Tiff
        ) {
            let bits_8 = self.localization.format(
                MessageId::ExportBitDepthValue,
                &MessageArgs::new().with("depth", "bits-8"),
            );
            let bits_16 = self.localization.format(
                MessageId::ExportBitDepthValue,
                &MessageArgs::new().with("depth", "bits-16"),
            );
            let choices = [(false, bits_8.as_str()), (true, bits_16.as_str())];
            let name = self.localization.text(MessageId::ExportBitDepth);
            choice_row(ui, &name, &mut self.settings.export_16_bits, &choices);
        }
        let is_encoded = self.settings.export_format != ImageFormat::Dng;
        ui.add_enabled_ui(is_encoded, |ui| {
            ui.toggle(
                &mut self.settings.export_camera_jpeg,
                self.localization.text(MessageId::ExportCameraJpeg),
            )
            .on_hover_text(self.localization.text(MessageId::ExportCameraJpegHint))
            .on_disabled_hover_text(
                self.localization
                    .text(MessageId::ExportCameraJpegDisabledHint),
            );
        });
        self.ui_export_hdr(ui);
        // The files with light instead of colors always have the same.
        let has_choice =
            self.settings.export_format != ImageFormat::Avif || !self.settings.export_hdr;
        if has_choice {
            self.ui_export_color(ui);
        } else {
            ui.weak(self.localization.text(MessageId::ExportHdrColorSpaceHint));
        }
    }

    /// Whether highlights are brighter than white in the files.
    fn ui_export_hdr(&mut self, ui: &mut egui::Ui) {
        let hint = match self.settings.export_format {
            ImageFormat::Jpeg => self.localization.text(MessageId::ExportHdrJpegHint),
            ImageFormat::Avif => self.localization.text(MessageId::ExportHdrAvifHint),
            _ => return,
        };
        let is_possible = self.settings.can_export_hdr();
        ui.add_enabled_ui(is_possible, |ui| {
            let text = self.localization.text(MessageId::ExportHdr);
            ui.toggle(&mut self.settings.export_hdr, text)
                .on_hover_text(hint)
                .on_disabled_hover_text(self.localization.text(MessageId::ExportHdrDisabledHint));
        });
    }

    /// The color space of the files, or the user's own profile.
    fn ui_export_color(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::ExportColorSpace));
            let color = &mut self.settings.export_color_space;
            egui::ComboBox::from_id_salt("export color space")
                .selected_text(color.name())
                .truncate()
                .show_ui(ui, |ui| {
                    for color_space in ColorSpace::ALL {
                        let choice = ExportColor::Standard(color_space);
                        ui.selectable_value(color, choice, color_space.name());
                    }
                });
            if ui
                .button(self.localization.text(MessageId::ExportProfile))
                .on_hover_text(self.localization.text(MessageId::ExportProfileHint))
                .clicked()
            {
                self.choose_export_profile();
            }
        });
        let ExportColor::Profile(profile) = &mut self.settings.export_color_space else {
            return;
        };
        ui_profile_options(ui, profile, &self.localization);
    }

    fn choose_export_profile(&mut self) {
        let Some(path) = pick_profile(&self.localization) else {
            return;
        };
        let color = with_profile(&self.settings.export_color_space, path);
        // Better now than when the export starts.
        match OutputColor::new(&color) {
            Ok(output) => {
                self.settings.export_color_space = color;
                if output.is_cmyk() {
                    self.show_message(MessageId::ExportStatusCmykProfile, &MessageArgs::new());
                }
            }
            Err(e) => self.show_message_error(MessageId::ErrorExportProfile, &e),
        }
    }

    fn ui_export_size_section(&mut self, ui: &mut egui::Ui) {
        ui.strong(self.localization.text(MessageId::ExportSize));
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::ExportResize));
            let enlarges = self.settings.export_enlarges;
            ui_resize(
                ui,
                &mut self.settings.export_resize,
                enlarges,
                &self.localization,
            );
        });
        let toggle = ui.toggle(
            &mut self.settings.export_enlarges,
            self.localization.text(MessageId::PrintEnlarge),
        );
        toggle
            .clone()
            .on_hover_text(self.localization.text(MessageId::ExportEnlargeHint));
        if toggle.changed() {
            change_enlargement(
                &mut self.settings.export_resize,
                self.settings.export_enlarges,
            );
        }
        if self.settings.export_enlarges && self.settings.export_resize.is_none() {
            ui.weak(self.localization.text(MessageId::ExportEnlargeNoSize));
        }
        self.ui_export_sharpening(ui);
    }

    fn ui_export_sharpening(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::ExportSharpenFor));
            egui::ComboBox::from_id_salt("export sharpening")
                .selected_text(sharpen_label(
                    &self.localization,
                    self.settings.export_sharpen_preset,
                ))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.settings.export_sharpen_preset,
                        None,
                        sharpen_label(&self.localization, None),
                    );
                    for preset in [
                        SharpenPreset::Screen,
                        SharpenPreset::PrintGlossy,
                        SharpenPreset::PrintMatte,
                    ] {
                        ui.selectable_value(
                            &mut self.settings.export_sharpen_preset,
                            Some(preset),
                            sharpen_label(&self.localization, Some(preset)),
                        );
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::ExportAmount));
            ui.add_enabled(
                self.settings.export_sharpen_preset.is_some(),
                egui::Slider::new(&mut self.settings.export_sharpen_amount, 0.0..=100.0),
            );
        });
    }

    fn ui_export_metadata_section(&mut self, ui: &mut egui::Ui) {
        ui.strong(self.localization.text(MessageId::ExportMetadata));
        if self.settings.export_format == ImageFormat::Dng {
            ui.weak(self.localization.text(MessageId::ExportMetadataCopyHint));
            return;
        }
        let definitions = match &self.catalog {
            Some(catalog) => match catalog.custom_field_definitions() {
                Ok(definitions) => definitions,
                Err(error) => {
                    self.show_message_error(MessageId::ErrorExportMetadataFields, &error);
                    return;
                }
            },
            None => Vec::new(),
        };
        let metadata = &mut self.settings.export_metadata;
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::ExportMetadataInclude));
            egui::ComboBox::from_id_salt("export metadata")
                .selected_text(metadata_choice_label(&self.localization, metadata.choice))
                .show_ui(ui, |ui| {
                    for choice in MetadataChoice::ALL {
                        ui.selectable_value(
                            &mut metadata.choice,
                            choice,
                            metadata_choice_label(&self.localization, choice),
                        );
                    }
                });
        });
        if metadata.choice != MetadataChoice::Custom {
            return;
        }
        let parts = &mut metadata.custom;
        ui.toggle(
            &mut parts.camera,
            self.localization.text(MessageId::ExportMetadataCamera),
        );
        ui.toggle(
            &mut parts.location,
            self.localization.text(MessageId::ExportMetadataLocation),
        );
        ui.toggle(
            &mut parts.description,
            self.localization.text(MessageId::ExportMetadataDescription),
        );
        ui.toggle(
            &mut parts.comments,
            self.localization.text(MessageId::ExportMetadataComments),
        );
        ui.toggle(
            &mut parts.copyright,
            self.localization.text(MessageId::ExportMetadataCopyright),
        );
        ui.toggle(
            &mut parts.keywords,
            self.localization.text(MessageId::ExportMetadataKeywords),
        );
        ui.toggle(
            &mut parts.rating,
            self.localization.text(MessageId::ExportMetadataRating),
        );
        ui.toggle(
            &mut parts.edits,
            self.localization.text(MessageId::ExportMetadataEdits),
        )
        .on_hover_text(self.localization.text(MessageId::ExportMetadataEditsHint));
        ui.toggle(
            &mut metadata.custom_fields.include,
            self.localization
                .text(MessageId::ExportMetadataCustomFields),
        );
        if !metadata.custom_fields.include {
            return;
        }
        if definitions.is_empty() {
            ui.weak(
                self.localization
                    .text(MessageId::ExportMetadataNoCustomFields),
            );
            return;
        }
        ui.horizontal(|ui| {
            if ui
                .button(self.localization.text(MessageId::ExportMetadataSelectAll))
                .clicked()
            {
                metadata.custom_fields.fields =
                    definitions.iter().map(|definition| definition.id).collect();
            }
            if ui
                .button(self.localization.text(MessageId::ExportMetadataSelectNone))
                .clicked()
            {
                metadata.custom_fields.fields.clear();
            }
        });
        egui::ScrollArea::vertical()
            .max_height(140.0)
            .show(ui, |ui| {
                for definition in &definitions {
                    let id = definition.id;
                    let mut selected = metadata.custom_fields.fields.contains(&id);
                    if ui.toggle(&mut selected, definition.label()).changed() {
                        if selected {
                            metadata.custom_fields.fields.insert(id);
                        } else {
                            metadata.custom_fields.fields.remove(&id);
                        }
                    }
                }
            });
    }

    fn ui_export_watermark_section(&mut self, ui: &mut egui::Ui) {
        ui.strong(self.localization.text(MessageId::ExportWatermark));
        if self.settings.export_format == ImageFormat::Dng {
            ui.weak(self.localization.text(MessageId::ExportWatermarkCopyHint));
        } else {
            self.ui_watermark_choice(ui);
        }
    }

    fn ui_watermark_choice(&mut self, ui: &mut egui::Ui) {
        if self.export_project_watermark().is_some() {
            ui.weak(
                self.localization
                    .text(MessageId::ExportWatermarkProjectHint),
            );
        } else {
            self.ui_global_watermark(ui);
        }
    }

    fn ui_export_save_section(&mut self, ui: &mut egui::Ui) {
        ui.strong(self.localization.text(MessageId::ExportSaveTo));
        let mut files = self.export_files();
        let destination = &mut files.destination;
        egui::ComboBox::from_id_salt("export destination")
            .selected_text(destination_label(&self.localization, *destination))
            .show_ui(ui, |ui| {
                for choice in ExportDestination::ALL {
                    ui.selectable_value(
                        destination,
                        choice,
                        destination_label(&self.localization, choice),
                    );
                }
            });
        let destination = *destination;
        match destination {
            ExportDestination::Folder => {}
            ExportDestination::LibraryFolders => {
                ui.weak(
                    self.localization
                        .text(MessageId::ExportDestinationLibraryFoldersHint),
                );
            }
            ExportDestination::Originals => {
                ui.weak(
                    self.localization
                        .text(MessageId::ExportDestinationOriginalsHint),
                );
            }
        }
        if destination.needs_folder() {
            ui_export_folder(ui, &self.localization, &mut files.folder);
        }
        self.set_export_files(files);
        if self.has_files_of_project() {
            ui.weak(self.localization.text(MessageId::ExportOnlyForProject));
        }
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::ExportIfFileExists));
            let used = destination.policy(self.settings.export_overwrite_policy);
            egui::ComboBox::from_id_salt("export overwrite policy")
                .selected_text(policy_label(&self.localization, used))
                .show_ui(ui, |ui| {
                    for policy in POLICIES {
                        let is_possible = destination.policy(policy) == policy;
                        let label = policy_label(&self.localization, policy);
                        if is_possible && ui.selectable_label(used == policy, label).clicked() {
                            self.settings.export_overwrite_policy = policy;
                        }
                    }
                });
        });
    }
}

fn ui_export_folder(ui: &mut egui::Ui, localization: &Localizer, folder: &mut Option<PathBuf>) {
    ui.horizontal(|ui| {
        ui.label(localization.text(MessageId::ExportFolder));
        if ui
            .button(localization.text(MessageId::ExportChooseFolder))
            .clicked()
            && let Some(chosen) = rfd::FileDialog::new().pick_folder()
        {
            *folder = Some(chosen);
        }
    });
    match folder {
        Some(path) => {
            ui.label(path.display().to_string());
        }
        None => {
            ui.weak(localization.text(MessageId::ExportNoFolderChosen));
        }
    }
}

/// The label of a file format. The raw names of the encoded formats stay the
/// same in every catalog; the DNG copy and formats without a row come from the
/// catalog.
pub(crate) fn format_label(localization: &Localizer, format: ImageFormat) -> String {
    if format == ImageFormat::Dng {
        return localization.text(MessageId::ExportFormatDng);
    }
    match FORMATS.iter().find(|(row, _)| *row == format) {
        Some((_, name)) => (*name).to_string(),
        None => localization.text(MessageId::ExportFormatUnknown),
    }
}

/// The offered file formats. A format whose encoder is missing is disabled and shows the
/// guidance from the codec registry on hover. Execution checks the availability again before
/// writing a file.
fn ui_export_format_choices(ui: &mut egui::Ui, chosen: &mut ImageFormat, localization: &Localizer) {
    let registry = lumenark_image::codec_registry();
    for format in FORMATS
        .map(|(format, _)| format)
        .into_iter()
        .chain([ImageFormat::Dng])
    {
        let label = format_label(localization, format);
        match export_encoder_missing(&registry, format) {
            None => {
                ui.selectable_value(chosen, format, label);
            }
            Some(detail) => {
                let guidance = codec_detail_text(localization, detail);
                ui.add_enabled_ui(false, |ui| {
                    ui.selectable_value(chosen, format, label)
                        .on_disabled_hover_text(guidance);
                });
            }
        }
    }
}

fn ui_between_sections(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
}

/// The main action button of the Export module, made prominent with the accent color.
fn export_action_button(ui: &egui::Ui, text: &str) -> egui::Button<'static> {
    let visuals = ui.visuals();
    let text_color = if visuals.dark_mode {
        egui::Color32::WHITE
    } else {
        visuals.selection.stroke.color
    };
    egui::Button::new(
        egui::RichText::new(text)
            .strong()
            .size(15.0)
            .color(text_color),
    )
    .fill(visuals.selection.bg_fill)
    .min_size(egui::vec2(0.0, 36.0))
}

/// How to install the encoder of a format, formatted at the app boundary. `None` if there is one.
pub(crate) fn missing_encoder(localization: &Localizer, format: ImageFormat) -> Option<String> {
    let registry = lumenark_image::codec_registry();
    export_encoder_missing(&registry, format).map(|detail| codec_detail_text(localization, detail))
}

/// The neutral guidance for a format whose encoder is missing. Formats without a row, and formats
/// whose encoder is built in, installed, or a compatibility fallback, stay chooseable.
fn export_encoder_missing(
    registry: &[lumenark_core::CodecInfo],
    format: ImageFormat,
) -> Option<&CodecDetail> {
    let exporting = &registry.iter().find(|row| row.format == format)?.exporting;
    (!exporting.status.is_usable()).then_some(&exporting.detail)
}

/// The label of a size choice. The numbers and the " px" unit are raw; the
/// wording comes from the catalog.
pub(crate) fn resize_label(localization: &Localizer, target: Option<ResizeTarget>) -> String {
    let (kind, pixels, percent) = match target {
        Some(ResizeTarget::Megapixels { tenths }) => {
            let number = megapixels_text(f64::from(tenths) / 10.0);
            let args = MessageArgs::new().with("megapixels", number.as_str());
            return localization.format(MessageId::ExportResizeMegapixels, &args);
        }
        None => ("full", 0, 0),
        Some(ResizeTarget::LongEdge(pixels)) => ("long-edge", u64::from(pixels), 0),
        Some(ResizeTarget::Width(pixels)) => ("width", u64::from(pixels), 0),
        Some(ResizeTarget::Height(pixels)) => ("height", u64::from(pixels), 0),
        Some(ResizeTarget::Percent(percent)) => ("percent", 0, u64::from(percent)),
    };
    let args = MessageArgs::new()
        .with("kind", kind)
        .with("pixels", pixels)
        .with("percent", percent);
    localization.format(MessageId::ExportResizeLabel, &args)
}

/// Megapixels with one decimal place, or none for whole ones.
fn megapixels_text(megapixels: f64) -> String {
    ((megapixels * 10.0).round() / 10.0).to_string()
}

/// Read megapixels that the user entered, with a decimal point or comma.
fn read_megapixels(text: &str) -> Option<f64> {
    let megapixels: f64 = text.trim().replace(',', ".").parse().ok()?;
    // "nan" and "inf" are numbers for Rust.
    megapixels.is_finite().then_some(megapixels)
}

/// A field for tenths of a megapixel that shows megapixels.
fn megapixels_field(tenths: &mut u32) -> egui::DragValue<'_> {
    egui::DragValue::from_get_set(|changed| {
        if let Some(megapixels) = changed {
            *tenths = (megapixels * 10.0).round() as u32;
        }
        f64::from(*tenths) / 10.0
    })
    .range(EXPORT_MEGAPIXELS)
    .speed(0.1)
    .max_decimals(1)
    .custom_formatter(|value, _| megapixels_text(value))
    .custom_parser(read_megapixels)
    .suffix(" MP")
}

/// The ways to choose an own size, starting with the one that is chosen now.
fn own_sizes(
    localization: &Localizer,
    target: Option<ResizeTarget>,
) -> [(ResizeTarget, String); 5] {
    use ResizeTarget::{Height, LongEdge, Megapixels, Percent, Width};
    let pixels = match target {
        Some(LongEdge(pixels) | Width(pixels) | Height(pixels)) => pixels,
        Some(Percent(_) | Megapixels { .. }) | None => 2048,
    };
    let percent = match target {
        Some(Percent(percent)) => percent,
        _ => 50,
    };
    let tenths = match target {
        Some(Megapixels { tenths }) => tenths,
        _ => 120,
    };
    [
        (
            LongEdge(pixels),
            localization.text(MessageId::ExportOwnSizeLongEdge),
        ),
        (
            Width(pixels),
            localization.text(MessageId::ExportOwnSizeWidth),
        ),
        (
            Height(pixels),
            localization.text(MessageId::ExportOwnSizeHeight),
        ),
        (
            Megapixels { tenths },
            localization.text(MessageId::ExportOwnSizeMegapixels),
        ),
        (
            Percent(percent),
            localization.text(MessageId::ExportOwnSizePercent),
        ),
    ]
}

/// Choose a size that fits after enlarging was turned on or off.
fn change_enlargement(target: &mut Option<ResizeTarget>, enlarges: bool) {
    match target {
        // Otherwise, turning it on would do nothing.
        None if enlarges => *target = Some(ENLARGED[0]),
        Some(ResizeTarget::Percent(percent)) if !enlarges && *percent > *EXPORT_PERCENT.end() => {
            *target = None;
        }
        _ => {}
    }
}

/// Render the choice of the size of exported photos.
fn ui_resize(
    ui: &mut egui::Ui,
    target: &mut Option<ResizeTarget>,
    enlarges: bool,
    localization: &Localizer,
) {
    egui::ComboBox::from_id_salt("export resize")
        .selected_text(resize_label(localization, *target))
        // Show all choices without scrolling.
        .height(320.0)
        .show_ui(ui, |ui| {
            for choice in RESIZES {
                ui.selectable_value(target, choice, resize_label(localization, choice));
            }
            if enlarges {
                for choice in ENLARGED.map(Some) {
                    ui.selectable_value(target, choice, resize_label(localization, choice));
                }
            }
            ui.separator();
            for (choice, name) in own_sizes(localization, *target) {
                let is_common = RESIZES.contains(target)
                    || (enlarges && target.is_some_and(|target| ENLARGED.contains(&target)));
                let is_chosen = *target == Some(choice) && !is_common;
                if ui.selectable_label(is_chosen, name).clicked() {
                    *target = Some(choice);
                }
            }
        });
    let field = match target {
        None => return,
        Some(
            ResizeTarget::LongEdge(pixels)
            | ResizeTarget::Width(pixels)
            | ResizeTarget::Height(pixels),
        ) => egui::DragValue::new(pixels)
            .range(EXPORT_PIXELS)
            .suffix(" px"),
        Some(ResizeTarget::Megapixels { tenths }) => megapixels_field(tenths),
        Some(ResizeTarget::Percent(percent)) => egui::DragValue::new(percent)
            .range(if enlarges {
                ENLARGED_PERCENT
            } else {
                EXPORT_PERCENT
            })
            .suffix("%"),
    };
    let hint = if enlarges {
        localization.text(MessageId::ExportResizeDragHintEnlarged)
    } else {
        localization.text(MessageId::ExportResizeDragHintNotEnlarged)
    };
    ui.add(field).on_hover_text(hint);
}

/// The stable catalog key of a rendering intent.
fn intent_key(intent: RenderingIntent) -> &'static str {
    match intent {
        RenderingIntent::Perceptual => "perceptual",
        RenderingIntent::RelativeColorimetric => "relative-colorimetric",
    }
}

/// The localized label of a rendering intent.
fn intent_label(localization: &Localizer, intent: RenderingIntent) -> String {
    let args = MessageArgs::new().with("intent", intent_key(intent));
    localization.format(MessageId::RenderingIntent, &args)
}

/// The stable catalog key of a sharpening preset choice.
fn sharpen_key(preset: Option<SharpenPreset>) -> &'static str {
    match preset {
        None => "off",
        Some(SharpenPreset::Screen) => "screen",
        Some(SharpenPreset::PrintGlossy) => "print-glossy",
        Some(SharpenPreset::PrintMatte) => "print-matte",
    }
}

/// The localized label of a sharpening preset choice.
fn sharpen_label(localization: &Localizer, preset: Option<SharpenPreset>) -> String {
    let args = MessageArgs::new().with("preset", sharpen_key(preset));
    localization.format(MessageId::ExportSharpenPreset, &args)
}

/// The stable catalog key of a metadata choice.
fn metadata_choice_key(choice: MetadataChoice) -> &'static str {
    match choice {
        MetadataChoice::All => "all",
        MetadataChoice::None => "none",
        MetadataChoice::Custom => "custom",
    }
}

/// The localized label of a metadata choice.
fn metadata_choice_label(localization: &Localizer, choice: MetadataChoice) -> String {
    let args = MessageArgs::new().with("choice", metadata_choice_key(choice));
    localization.format(MessageId::ExportMetadataChoice, &args)
}

/// The stable catalog key of an export destination.
fn destination_key(destination: ExportDestination) -> &'static str {
    match destination {
        ExportDestination::Folder => "folder",
        ExportDestination::LibraryFolders => "library-folders",
        ExportDestination::Originals => "originals",
    }
}

/// The localized label of an export destination.
fn destination_label(localization: &Localizer, destination: ExportDestination) -> String {
    let args = MessageArgs::new().with("destination", destination_key(destination));
    localization.format(MessageId::ExportDestination, &args)
}

/// The stable catalog key of an overwrite policy. `Error` maps to `ask`, the
/// default branch of the catalog message.
fn policy_key(policy: OverwritePolicy) -> &'static str {
    match policy {
        OverwritePolicy::Error => "ask",
        OverwritePolicy::Rename => "rename",
        OverwritePolicy::Skip => "skip",
        OverwritePolicy::Overwrite => "overwrite",
    }
}

/// The localized label of an overwrite policy.
fn policy_label(localization: &Localizer, policy: OverwritePolicy) -> String {
    let args = MessageArgs::new().with("policy", policy_key(policy));
    localization.format(MessageId::ExportOverwritePolicy, &args)
}

#[cfg(test)]
mod tests {
    use lumenark_core::{CodecAvailability, CodecCapability, CodecInfo};

    use super::*;

    fn row(format: ImageFormat, status: CodecAvailability) -> CodecInfo {
        CodecInfo {
            format,
            opening: CodecCapability::built_in("test"),
            exporting: CodecCapability::new(status, "test", "Install the encoder and restart"),
        }
    }

    #[test]
    fn enlarging_has_a_size_that_fits() {
        let changed = |mut target: Option<ResizeTarget>, enlarges| {
            change_enlargement(&mut target, enlarges);
            target
        };
        assert_eq!(changed(None, true), Some(ResizeTarget::Percent(200)));
        assert_eq!(changed(Some(ResizeTarget::Percent(300)), false), None);
        for kept in [ResizeTarget::Percent(50), ResizeTarget::LongEdge(8000)] {
            assert_eq!(changed(Some(kept), true), Some(kept));
            assert_eq!(changed(Some(kept), false), Some(kept));
        }
    }

    #[test]
    fn own_sizes_keep_the_number() {
        let localization = Localizer::bootstrap();
        let names = |target| {
            own_sizes(&localization, target)
                .map(|(size, _)| resize_label(&localization, Some(size)))
        };
        assert_eq!(
            names(Some(ResizeTarget::Width(1920))),
            [
                "Long edge 1920 px",
                "Width 1920 px",
                "Height 1920 px",
                "12 MP",
                "50% of the size"
            ]
        );
        assert_eq!(names(Some(ResizeTarget::Percent(25)))[4], "25% of the size");
        let megapixels = names(Some(ResizeTarget::Megapixels { tenths: 25 }));
        assert_eq!(megapixels[3], "2.5 MP");
        assert_eq!(megapixels[0], "Long edge 2048 px");
        assert_eq!(names(None)[0], "Long edge 2048 px");
    }

    #[test]
    fn megapixels_are_entered_with_a_point_or_a_comma() {
        // Type into the real field, as a user does after a click on it.
        let entered = |text: &str| {
            let context = egui::Context::default();
            let mut tenths = 120;
            let mut show = |events| {
                let input = egui::RawInput {
                    events,
                    ..egui::RawInput::default()
                };
                let mut output = context.run_ui(input, |ui| {
                    let field = ui.add(megapixels_field(&mut tenths));
                    field.request_focus();
                });
                output.textures_delta.clear();
            };
            show(Vec::new());
            show(Vec::new());
            let select_all = egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            };
            show(vec![select_all, egui::Event::Text(text.into())]);
            show(Vec::new());
            tenths
        };
        assert_eq!(entered("2.5"), 25);
        assert_eq!(entered("2,5"), 25);
        assert_eq!(entered("24"), 240);
        assert_eq!(entered("0"), 1, "the smallest size");
        assert_eq!(entered("9000"), 4000, "the largest size");
        assert_eq!(entered("much"), 120);
        assert_eq!(entered("nan"), 120);
    }

    #[test]
    fn format_labels_keep_the_raw_names() {
        let localization = Localizer::bootstrap();
        assert_eq!(format_label(&localization, ImageFormat::Jpeg), "JPEG");
        assert_eq!(format_label(&localization, ImageFormat::Png), "PNG");
        assert_eq!(format_label(&localization, ImageFormat::Tiff), "TIFF");
        assert_eq!(format_label(&localization, ImageFormat::Webp), "WebP");
        assert_eq!(format_label(&localization, ImageFormat::Avif), "AVIF");
        assert_eq!(
            format_label(&localization, ImageFormat::Dng),
            "DNG (copy original)"
        );
        // A format without a row keeps the previous fallback.
        assert_eq!(format_label(&localization, ImageFormat::Heic), "Unknown");
    }

    #[test]
    fn resize_labels_format_through_the_catalog() {
        let localization = Localizer::bootstrap();
        assert_eq!(resize_label(&localization, None), "Full resolution");
        assert_eq!(
            resize_label(&localization, Some(ResizeTarget::LongEdge(1024))),
            "Long edge 1024 px"
        );
        assert_eq!(
            resize_label(&localization, Some(ResizeTarget::Width(1920))),
            "Width 1920 px"
        );
        assert_eq!(
            resize_label(&localization, Some(ResizeTarget::Height(1080))),
            "Height 1080 px"
        );
        assert_eq!(
            resize_label(&localization, Some(ResizeTarget::Percent(50))),
            "50% of the size"
        );
    }

    #[test]
    fn select_labels_come_from_the_catalog() {
        let localization = Localizer::bootstrap();
        assert_eq!(policy_label(&localization, OverwritePolicy::Error), "Ask");
        assert_eq!(
            policy_label(&localization, OverwritePolicy::Rename),
            "Rename"
        );
        assert_eq!(policy_label(&localization, OverwritePolicy::Skip), "Skip");
        assert_eq!(
            policy_label(&localization, OverwritePolicy::Overwrite),
            "Overwrite"
        );
        assert_eq!(
            intent_label(&localization, RenderingIntent::Perceptual),
            "Perceptual"
        );
        assert_eq!(
            intent_label(&localization, RenderingIntent::RelativeColorimetric),
            "Relative colorimetric"
        );
        assert_eq!(sharpen_label(&localization, None), "Off");
        assert_eq!(
            sharpen_label(&localization, Some(SharpenPreset::Screen)),
            "Screen"
        );
        assert_eq!(
            sharpen_label(&localization, Some(SharpenPreset::PrintGlossy)),
            "Print glossy"
        );
        assert_eq!(
            sharpen_label(&localization, Some(SharpenPreset::PrintMatte)),
            "Print matte"
        );
        assert_eq!(
            metadata_choice_label(&localization, MetadataChoice::All),
            "All"
        );
        assert_eq!(
            metadata_choice_label(&localization, MetadataChoice::None),
            "None"
        );
        assert_eq!(
            metadata_choice_label(&localization, MetadataChoice::Custom),
            "Custom"
        );
        assert_eq!(
            destination_label(&localization, ExportDestination::Folder),
            "One folder"
        );
        assert_eq!(
            destination_label(&localization, ExportDestination::LibraryFolders),
            "Folders like in the Library"
        );
        assert_eq!(
            destination_label(&localization, ExportDestination::Originals),
            "Next to the originals"
        );
    }

    #[test]
    fn missing_encoders_are_disabled_with_guidance() {
        let registry = vec![
            row(ImageFormat::Jpeg, CodecAvailability::BuiltIn),
            row(ImageFormat::Png, CodecAvailability::BuiltIn),
            row(ImageFormat::Tiff, CodecAvailability::BuiltIn),
            row(ImageFormat::Dng, CodecAvailability::BuiltIn),
            row(ImageFormat::Webp, CodecAvailability::Missing),
            // The bundled fallback keeps AVIF chooseable.
            row(ImageFormat::Avif, CodecAvailability::Fallback),
        ];
        for format in [
            ImageFormat::Jpeg,
            ImageFormat::Png,
            ImageFormat::Tiff,
            ImageFormat::Dng,
            ImageFormat::Avif,
        ] {
            assert!(
                export_encoder_missing(&registry, format).is_none(),
                "{format}"
            );
        }
        let detail = export_encoder_missing(&registry, ImageFormat::Webp);
        assert_eq!(
            detail,
            Some(&CodecDetail::Custom(
                "Install the encoder and restart".to_string()
            ))
        );
        let localization = Localizer::bootstrap();
        assert_eq!(
            detail.map(|detail| codec_detail_text(&localization, detail)),
            Some("Install the encoder and restart".to_string())
        );
        // A format without a row stays chooseable; execution checks again.
        let empty = Vec::new();
        assert!(export_encoder_missing(&empty, ImageFormat::Webp).is_none());
    }
}

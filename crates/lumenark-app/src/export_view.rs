//! The Export module: one place for exporting one photo or many.
//!
//! Photos arrive through a queue: an export action in Develop queues the
//! open photo, and one in the Library queues the selection. The module
//! shows the queue, the export settings, and the builtin presets, and runs
//! the export as a background task.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, Color32, Rect, pos2, vec2};
use lumenark_catalog::Catalog;
use lumenark_core::{
    ColorSpace, ImageFormat, ImageId, ImageRef, MetadataChoice, ResizeTarget, SharpenPreset,
};
use lumenark_services::{
    BitDepth, ExportJob, ExportRun, OverwritePolicy, ServiceError, builtin_presets,
};

use crate::app::{LumenarkApp, Module};
use crate::library_view::{FOOTER, GridLayout, paint_no_preview, paint_texture};
use crate::tasks::TaskResult;

/// File formats offered in the Export module, with their labels.
const FORMATS: [(ImageFormat, &str); 6] = [
    (ImageFormat::Jpeg, "JPEG"),
    (ImageFormat::Png, "PNG"),
    (ImageFormat::Tiff, "TIFF"),
    (ImageFormat::Webp, "WebP"),
    (ImageFormat::Avif, "AVIF"),
    (ImageFormat::Dng, "DNG (copy original)"),
];

/// Resize choices offered in the Export module, with their labels.
const RESIZES: [(Option<ResizeTarget>, &str); 5] = [
    (None, "Full resolution"),
    (Some(ResizeTarget::LongEdge(1024)), "Long edge 1024 px"),
    (Some(ResizeTarget::LongEdge(1080)), "Long edge 1080 px"),
    (Some(ResizeTarget::LongEdge(2048)), "Long edge 2048 px"),
    (Some(ResizeTarget::LongEdge(4096)), "Long edge 4096 px"),
];

/// What to do when the destination file exists, with labels.
const POLICIES: [(OverwritePolicy, &str); 4] = [
    (OverwritePolicy::Error, "Ask"),
    (OverwritePolicy::Rename, "Rename"),
    (OverwritePolicy::Skip, "Skip"),
    (OverwritePolicy::Overwrite, "Overwrite"),
];

/// Width of a queued photo.
const PHOTO_WIDTH: f32 = 150.0;
/// Height of the queue below the preview. Shows one row and the start of the next one.
const QUEUE_HEIGHT: f32 = 210.0;

/// State of the Export module: what is queued and where it goes.
#[derive(Default)]
pub(crate) struct ExportState {
    /// Photos to export, with file names resolved at handoff.
    queue: Vec<(ImageId, String)>,
    /// Index of the last applied preset in `builtin_presets()`.
    preset_index: Option<usize>,
    /// Destination folder chosen by the user.
    destination: Option<PathBuf>,
}

impl ExportState {
    /// Forget photos that are not in the library any more.
    pub fn remove(&mut self, ids: &[ImageId]) {
        self.queue.retain(|(id, _)| !ids.contains(id));
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.preset_index = None;
    }
}

impl LumenarkApp {
    /// Queue photos for export and switch to the Export module.
    ///
    /// `preset` names a builtin preset to apply, e.g. the project's default.
    pub(crate) fn queue_export(&mut self, ids: Vec<ImageId>, preset: Option<&str>) {
        self.export_state.queue = ids
            .into_iter()
            .map(|id| {
                let name = self
                    .catalog
                    .as_ref()
                    .and_then(|catalog| catalog.get_image(id).ok())
                    .map(|(image, _)| photo_name(&image))
                    .or_else(|| {
                        self.session
                            .as_ref()
                            .filter(|session| session.image_ref().id == id)
                            .map(|session| photo_name(session.image_ref()))
                    })
                    .unwrap_or_else(|| format!("{id}"));
                (id, name)
            })
            .collect();
        self.export_state.preset_index = None;
        if let Some(name) = preset
            && let Some(index) = builtin_presets().iter().position(|p| p.name == name)
        {
            self.apply_export_preset(index);
        }
        self.set_module(Module::Export);
    }

    /// Copy a builtin preset's values into the export settings.
    fn apply_export_preset(&mut self, index: usize) {
        let presets = builtin_presets();
        let Some(preset) = presets.get(index) else {
            return;
        };
        self.settings.export_format = preset.format;
        self.settings.export_quality = preset.jpeg_quality;
        self.settings.export_16_bits = matches!(preset.bit_depth, BitDepth::Sixteen);
        self.settings.export_color_space = preset.color_space;
        self.settings.export_resize = preset.resize;
        self.settings.export_sharpen_preset = preset.output_sharpening.map(|s| s.preset);
        if let Some(sharpening) = preset.output_sharpening {
            self.settings.export_sharpen_amount = sharpening.amount;
        }
        self.settings.export_overwrite_policy = preset.overwrite_policy;
        self.export_state.preset_index = Some(index);
    }

    /// Whether there is anything to export: queued photos, or those that would be queued.
    pub(crate) fn can_export(&self) -> bool {
        if !self.export_state.queue.is_empty() {
            return true;
        }
        if self.module == Module::Library {
            let thumbnails = &self.library.thumbnails;
            let mut selected = self.library.selection.ids.iter();
            return selected.any(|id| !thumbnails.is_missing(*id));
        }
        self.session.is_some()
    }

    /// Switch to the Export module. If the queue is empty, it gets the photos that are selected
    /// in the Library, or the one that is open in Develop.
    pub(crate) fn open_export(&mut self) {
        if self.module == Module::Export {
            return;
        }
        if !self.export_state.queue.is_empty() {
            self.set_module(Module::Export);
        } else if self.module == Module::Library {
            let mut ids = self.library.selected();
            ids.retain(|id| !self.library.thumbnails.is_missing(*id));
            self.export_from_library(ids);
        } else if let Some(session) = &self.session {
            self.queue_export(vec![session.image_ref().id], None);
        }
    }

    /// Queue photos with the export preset of the current project.
    pub(crate) fn export_from_library(&mut self, ids: Vec<ImageId>) {
        let settings = self.current_project_settings();
        let preset = settings.and_then(|settings| settings.export_preset.clone());
        self.queue_export(ids, preset.as_deref());
    }

    /// Render the Export module: presets left, photos center, settings right.
    pub(crate) fn ui_export(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("export_presets")
            .default_size(190.0)
            .show(ui, |ui| self.ui_export_presets(ui));
        egui::Panel::right("export_settings")
            .default_size(300.0)
            .size_range(240.0..=500.0)
            .show(ui, |ui| self.ui_export_settings(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            // Another photo would look like it is exported.
            let open = self.session.as_ref().map(|session| session.image_ref().id);
            let is_queued = |id| {
                self.export_state
                    .queue
                    .iter()
                    .any(|(queued, _)| *queued == id)
            };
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

    fn ui_export_presets(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.strong("Presets");
        ui.add_space(4.0);
        for (index, preset) in builtin_presets().iter().enumerate() {
            let selected = self.export_state.preset_index == Some(index);
            if ui
                .selectable_label(selected, preset.name)
                .on_hover_text(preset.description)
                .clicked()
            {
                self.apply_export_preset(index);
            }
            ui.add_space(2.0);
        }
    }

    fn ui_export_queue(&mut self, ui: &mut egui::Ui) {
        let count = self.export_state.queue.len();
        let header = if count == 1 {
            "1 photo queued".to_string()
        } else {
            format!("{count} photos queued")
        };
        ui.horizontal(|ui| {
            ui.strong(header);
            if count > 0 && ui.button("Clear").clicked() {
                self.export_state.clear();
            }
        });
        ui.add_space(4.0);
        // The button above may have removed all photos.
        let count = self.export_state.queue.len();
        if count == 0 {
            ui.weak("No photos queued. Choose Export in Develop or the Library.");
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
                    let (id, name) = &self.export_state.queue[index];
                    shown.push(*id);
                    if self.ui_queued_photo(ui, *id, name, layout.rect(origin, index)) {
                        removed = Some(index);
                    }
                }
            });
        self.request_thumbnails(ui.ctx(), &shown);
        if let Some(index) = removed {
            self.export_state.queue.remove(index);
        }
    }

    /// Render the thumbnail and the name of a queued photo. Returns whether to remove it.
    fn ui_queued_photo(&self, ui: &mut egui::Ui, id: ImageId, name: &str, rect: Rect) -> bool {
        let visuals = ui.visuals();
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
        let photo = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - FOOTER));
        let photo = photo.shrink(4.0);
        let thumbnails = &self.library.thumbnails;
        if let Some(texture) = thumbnails.get(id) {
            paint_texture(&painter, texture, photo, Color32::WHITE);
        } else if thumbnails.has_failed(id) || self.catalog.is_none() {
            paint_no_preview(&painter, photo, visuals.weak_text_color());
        }
        let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - FOOTER), rect.max);
        let label = egui::Label::new(egui::RichText::new(name).size(12.0));
        // Shows the whole name when hovered if it is too long.
        let mut line = ui.new_child(egui::UiBuilder::new().max_rect(line.shrink2(vec2(8.0, 0.0))));
        line.horizontal_centered(|ui| ui.add(label.truncate()));

        let size = vec2(20.0, 20.0);
        let corner = Rect::from_min_size(pos2(photo.right() - size.x, photo.top()), size);
        let button = egui::Button::new(egui::RichText::new("✖").size(11.0).color(Color32::WHITE))
            .fill(Color32::from_black_alpha(190));
        ui.push_id(id, |ui| ui.put(corner, button))
            .inner
            .on_hover_text("Remove from the queue. The photo stays in the library")
            .clicked()
    }

    fn ui_export_settings(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(8.0);
            self.ui_export_file_section(ui);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            self.ui_export_size_section(ui);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            self.ui_export_metadata_section(ui);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            self.ui_export_save_section(ui);
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);
            let ready =
                !self.export_state.queue.is_empty() && self.export_state.destination.is_some();
            let button = ui.add_enabled(ready, egui::Button::new("Export"));
            let button = if ready {
                button.on_hover_text("Export the queued photos to the chosen folder")
            } else {
                button.on_hover_text("Queue photos and choose a destination folder first")
            };
            if button.clicked() {
                self.run_export(ui.ctx());
            }
        });
    }

    fn ui_export_file_section(&mut self, ui: &mut egui::Ui) {
        ui.strong("File");
        ui.horizontal(|ui| {
            ui.label("Format");
            let before = self.settings.export_format;
            egui::ComboBox::from_id_salt("export format")
                .selected_text(format_label(self.settings.export_format))
                .show_ui(ui, |ui| {
                    for (format, label) in FORMATS {
                        ui.selectable_value(&mut self.settings.export_format, format, label);
                    }
                });
            if self.settings.export_format != before {
                self.export_state.preset_index = None;
            }
        });
        if matches!(
            self.settings.export_format,
            ImageFormat::Jpeg | ImageFormat::Webp | ImageFormat::Avif
        ) {
            ui.horizontal(|ui| {
                ui.label("Quality");
                let before = self.settings.export_quality;
                ui.add(egui::Slider::new(
                    &mut self.settings.export_quality,
                    1..=100,
                ));
                if self.settings.export_quality != before {
                    self.export_state.preset_index = None;
                }
            });
        }
        if matches!(
            self.settings.export_format,
            ImageFormat::Png | ImageFormat::Tiff
        ) {
            ui.horizontal(|ui| {
                ui.label("Bit depth");
                let before = self.settings.export_16_bits;
                ui.radio_value(&mut self.settings.export_16_bits, true, "16 bits");
                ui.radio_value(&mut self.settings.export_16_bits, false, "8 bits");
                if self.settings.export_16_bits != before {
                    self.export_state.preset_index = None;
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Color space");
            let before = self.settings.export_color_space;
            egui::ComboBox::from_id_salt("export color space")
                .selected_text(self.settings.export_color_space.name())
                .show_ui(ui, |ui| {
                    for color_space in ColorSpace::ALL {
                        ui.selectable_value(
                            &mut self.settings.export_color_space,
                            color_space,
                            color_space.name(),
                        );
                    }
                });
            if self.settings.export_color_space != before {
                self.export_state.preset_index = None;
            }
        });
    }

    fn ui_export_size_section(&mut self, ui: &mut egui::Ui) {
        ui.strong("Size");
        ui.horizontal(|ui| {
            ui.label("Resize");
            let before = self.settings.export_resize;
            egui::ComboBox::from_id_salt("export resize")
                .selected_text(resize_label(self.settings.export_resize))
                .show_ui(ui, |ui| {
                    for (target, label) in RESIZES {
                        ui.selectable_value(&mut self.settings.export_resize, target, label);
                    }
                });
            if self.settings.export_resize != before {
                self.export_state.preset_index = None;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Sharpen for");
            let before = self.settings.export_sharpen_preset;
            egui::ComboBox::from_id_salt("export sharpening")
                .selected_text(
                    self.settings
                        .export_sharpen_preset
                        .map_or("Off", SharpenPreset::name),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.settings.export_sharpen_preset, None, "Off");
                    for preset in [
                        SharpenPreset::Screen,
                        SharpenPreset::PrintGlossy,
                        SharpenPreset::PrintMatte,
                    ] {
                        ui.selectable_value(
                            &mut self.settings.export_sharpen_preset,
                            Some(preset),
                            preset.name(),
                        );
                    }
                });
            if self.settings.export_sharpen_preset != before {
                self.export_state.preset_index = None;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Amount");
            let before = self.settings.export_sharpen_amount;
            ui.add_enabled(
                self.settings.export_sharpen_preset.is_some(),
                egui::Slider::new(&mut self.settings.export_sharpen_amount, 0.0..=100.0),
            );
            if self.settings.export_sharpen_amount != before {
                self.export_state.preset_index = None;
            }
        });
    }

    fn ui_export_metadata_section(&mut self, ui: &mut egui::Ui) {
        ui.strong("Metadata");
        if self.settings.export_format == ImageFormat::Dng {
            ui.weak("A copy of the original keeps all of its metadata, including the location.");
            return;
        }
        let metadata = &mut self.settings.export_metadata;
        ui.horizontal(|ui| {
            ui.label("Include");
            egui::ComboBox::from_id_salt("export metadata")
                .selected_text(metadata.choice.name())
                .show_ui(ui, |ui| {
                    for choice in MetadataChoice::ALL {
                        ui.selectable_value(&mut metadata.choice, choice, choice.name());
                    }
                });
        });
        if metadata.choice != MetadataChoice::Custom {
            return;
        }
        let parts = &mut metadata.custom;
        ui.checkbox(&mut parts.camera, "Camera, exposure, and date");
        ui.checkbox(&mut parts.location, "Location (GPS)");
        ui.checkbox(&mut parts.description, "Title and caption");
        ui.checkbox(&mut parts.copyright, "Copyright and creator");
        ui.checkbox(&mut parts.keywords, "Keywords");
        ui.checkbox(&mut parts.rating, "Rating and color label");
        ui.checkbox(&mut parts.edits, "Edits of Lumenark")
            .on_hover_text("Others could see how you edited the photo");
    }

    fn ui_export_save_section(&mut self, ui: &mut egui::Ui) {
        ui.strong("Save to");
        ui.horizontal(|ui| {
            ui.label("Folder");
            if ui.button("Choose…").clicked() {
                self.export_state.destination = rfd::FileDialog::new().pick_folder();
            }
        });
        match &self.export_state.destination {
            Some(path) => {
                ui.label(path.display().to_string());
            }
            None => {
                ui.weak("No folder chosen");
            }
        }
        ui.horizontal(|ui| {
            ui.label("If the file exists");
            let before = self.settings.export_overwrite_policy;
            egui::ComboBox::from_id_salt("export overwrite policy")
                .selected_text(policy_label(self.settings.export_overwrite_policy))
                .show_ui(ui, |ui| {
                    for (policy, label) in POLICIES {
                        ui.selectable_value(
                            &mut self.settings.export_overwrite_policy,
                            policy,
                            label,
                        );
                    }
                });
            if self.settings.export_overwrite_policy != before {
                self.export_state.preset_index = None;
            }
        });
    }

    /// Start the export of the queued photos as a background task.
    fn run_export(&mut self, ctx: &egui::Context) {
        let Some(folder) = self.export_state.destination.clone() else {
            return;
        };
        let ids: Vec<ImageId> = self.export_state.queue.iter().map(|(id, _)| *id).collect();
        let run = ExportRun {
            options: self.settings.encode_options(),
            format: self.settings.export_format,
            resize: self.settings.export_resize,
            output_sharpening: self.settings.output_sharpening(),
            overwrite_policy: self.settings.export_overwrite_policy,
            watermark: self.current_watermark(),
            metadata: self.settings.export_metadata,
        };

        // Exporting the open photo uses the live session, so unsaved edits
        // are included, like the old single export did.
        if ids.len() == 1
            && let Some(session) = &self.session
            && session.image_ref().id == ids[0]
        {
            let stem = std::path::Path::new(&session.image_ref().filename)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("export")
                .to_string();
            let destination = folder.join(format!("{stem}.{}", run.format.as_str()));
            let job = ExportJob::with_resize(
                self.catalog.as_ref(),
                session,
                &destination,
                run.options,
                run.resize,
                run.overwrite_policy,
            )
            .map(|job| {
                job.with_output_sharpening(run.output_sharpening)
                    .with_watermark(run.watermark.clone())
                    .with_metadata(run.metadata)
            });
            match job {
                Ok(job) => {
                    self.show_status(format!("Exporting {}…", destination.display()));
                    let renderer = Arc::clone(&self.renderer);
                    self.tasks
                        .run(ctx, move || job.run(&renderer), TaskResult::Exported);
                }
                Err(e) => self.show_error("Export failed", &e),
            }
            return;
        }

        let Some(catalog_path) = self.catalog.as_ref().map(|c| c.path().to_path_buf()) else {
            self.show_error("Export failed", &ServiceError::Cancelled);
            return;
        };
        let renderer = Arc::clone(&self.renderer);
        self.show_status(format!("Exporting {} photos…", ids.len()));
        self.tasks.run(
            ctx,
            move || {
                let catalog = Catalog::open(&catalog_path)?;
                lumenark_services::export_photos(&catalog, &renderer, &ids, &folder, &run)
            },
            TaskResult::MassExported,
        );
    }
}

/// The file name. Virtual copies have the same one, so they get a number.
fn photo_name(image: &ImageRef) -> String {
    match image.variant {
        0 => image.filename.clone(),
        number => format!("{}, copy {number}", image.filename),
    }
}

fn format_label(format: ImageFormat) -> &'static str {
    FORMATS
        .iter()
        .find(|(f, _)| *f == format)
        .map_or("Unknown", |(_, label)| *label)
}

fn resize_label(target: Option<ResizeTarget>) -> &'static str {
    RESIZES
        .iter()
        .find(|(t, _)| *t == target)
        .map_or("Custom", |(_, label)| *label)
}

fn policy_label(policy: OverwritePolicy) -> &'static str {
    POLICIES
        .iter()
        .find(|(p, _)| *p == policy)
        .map_or("Ask", |(_, label)| *label)
}

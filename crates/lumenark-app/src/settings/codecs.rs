//! The Codecs page: which provider opens and exports each format (ADR-048).
//!
//! Provider state belongs to this computer, not to a settings profile, so nothing here is
//! persisted.

use eframe::egui;
use lumenark_core::{CodecAvailability, CodecCapability, CodecOperation, ImageFormat};

use crate::app::LumenarkApp;
use crate::localization::{
    Localizer, MessageArgs, MessageId, codec_availability_text, codec_detail_text,
    codec_operation_text, codec_provider_text,
};

/// Names as photographers know them, not as file extensions. Technical format
/// names stay raw; only the generic app-owned Video label comes from the catalog.
fn format_name(format: ImageFormat, localization: &Localizer) -> String {
    match format {
        ImageFormat::Jpeg => "JPEG".to_string(),
        ImageFormat::Png => "PNG".to_string(),
        ImageFormat::Tiff => "TIFF".to_string(),
        ImageFormat::Webp => "WebP".to_string(),
        ImageFormat::Jxl => "JPEG XL".to_string(),
        ImageFormat::Avif => "AVIF".to_string(),
        ImageFormat::Heic => "HEIC".to_string(),
        ImageFormat::Cr2 => "Canon CR2".to_string(),
        ImageFormat::Cr3 => "Canon CR3".to_string(),
        ImageFormat::Nef => "Nikon NEF".to_string(),
        ImageFormat::Arw => "Sony ARW".to_string(),
        ImageFormat::Dng => "DNG".to_string(),
        ImageFormat::Raf => "Fujifilm RAF".to_string(),
        ImageFormat::Nrw => "Nikon NRW".to_string(),
        ImageFormat::Srw => "Samsung SRW".to_string(),
        ImageFormat::Orf => "Olympus ORF".to_string(),
        ImageFormat::Rw2 => "Panasonic RW2".to_string(),
        ImageFormat::Pef => "Pentax PEF".to_string(),
        ImageFormat::Video => localization.text(MessageId::CodecFormatVideo),
    }
}

fn status_color(ui: &egui::Ui, status: CodecAvailability) -> egui::Color32 {
    match status {
        CodecAvailability::Missing => ui.visuals().error_fg_color,
        CodecAvailability::Fallback => ui.visuals().warn_fg_color,
        CodecAvailability::NotOffered => ui.visuals().weak_text_color(),
        CodecAvailability::BuiltIn | CodecAvailability::Available => ui.visuals().text_color(),
    }
}

impl LumenarkApp {
    pub(crate) fn ui_codecs_page(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.weak(localization.text(MessageId::CodecSettingsDescription));
        ui.add_space(8.0);
        let hint = localization.text(MessageId::CodecSettingsRescanHint);
        if ui
            .button(localization.text(MessageId::CodecSettingsRescan))
            .on_hover_text(hint)
            .clicked()
        {
            lumenark_image::rescan_codecs();
            self.library.thumbnails.invalidate_all();
            self.show_message(MessageId::CodecSettingsRescanStatus, &MessageArgs::new());
        }
        ui.add_space(8.0);

        egui::Grid::new("codec_providers")
            .num_columns(4)
            .spacing([12.0, 4.0])
            .show(ui, |ui| {
                ui.strong(localization.text(MessageId::CodecSettingsFormatHeader));
                ui.strong(localization.text(MessageId::CodecSettingsOperationHeader));
                ui.strong(localization.text(MessageId::CodecSettingsStatusHeader));
                ui.strong(localization.text(MessageId::CodecSettingsProviderHeader));
                ui.end_row();
                for row in lumenark_image::codec_registry() {
                    for (index, (operation, capability)) in [
                        (CodecOperation::Open, &row.opening),
                        (CodecOperation::Export, &row.exporting),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        // The format name only appears on the first of its two rows.
                        if index == 0 {
                            ui.label(format_name(row.format, &localization));
                        } else {
                            ui.label("");
                        }
                        ui.label(codec_operation_text(&localization, operation));
                        ui.colored_label(
                            status_color(ui, capability.status),
                            codec_availability_text(&localization, capability.status),
                        );
                        Self::ui_provider(ui, capability, &localization);
                        ui.end_row();
                    }
                }
            });
    }

    fn ui_provider(ui: &mut egui::Ui, capability: &CodecCapability, localization: &Localizer) {
        ui.vertical(|ui| {
            // Known app-owned labels use the catalog; library names and versions stay raw.
            ui.label(codec_provider_text(localization, capability));
            if !capability.detail.is_empty() {
                ui.weak(codec_detail_text(localization, &capability.detail));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_has_a_photographer_friendly_name() {
        let localization = Localizer::bootstrap();
        // Names as photographers know them, not as file extensions.
        assert_eq!(format_name(ImageFormat::Jpeg, &localization), "JPEG");
        assert_eq!(format_name(ImageFormat::Png, &localization), "PNG");
        assert_eq!(format_name(ImageFormat::Tiff, &localization), "TIFF");
        assert_eq!(format_name(ImageFormat::Webp, &localization), "WebP");
        assert_eq!(format_name(ImageFormat::Jxl, &localization), "JPEG XL");
        assert_eq!(format_name(ImageFormat::Avif, &localization), "AVIF");
        assert_eq!(format_name(ImageFormat::Heic, &localization), "HEIC");
        assert_eq!(format_name(ImageFormat::Cr2, &localization), "Canon CR2");
        assert_eq!(format_name(ImageFormat::Cr3, &localization), "Canon CR3");
        assert_eq!(format_name(ImageFormat::Nef, &localization), "Nikon NEF");
        assert_eq!(format_name(ImageFormat::Arw, &localization), "Sony ARW");
        assert_eq!(format_name(ImageFormat::Dng, &localization), "DNG");
        assert_eq!(format_name(ImageFormat::Raf, &localization), "Fujifilm RAF");
        assert_eq!(format_name(ImageFormat::Nrw, &localization), "Nikon NRW");
        assert_eq!(format_name(ImageFormat::Srw, &localization), "Samsung SRW");
        assert_eq!(format_name(ImageFormat::Orf, &localization), "Olympus ORF");
        assert_eq!(
            format_name(ImageFormat::Rw2, &localization),
            "Panasonic RW2"
        );
        assert_eq!(format_name(ImageFormat::Pef, &localization), "Pentax PEF");
        assert_eq!(format_name(ImageFormat::Video, &localization), "Video");
    }

    #[test]
    fn page_text_preserves_the_exact_legacy_english() {
        let localization = Localizer::bootstrap();
        let description = "JPEG, PNG, TIFF, and RAW photos are built in. HEIC, AVIF, WebP, and JPEG XL use \\nthe codec libraries installed on this computer, so what opens depends on what is \\ninstalled. Apple ProRAW has its own JPEG XL decoder inside Lumenark and does not \\nneed libjxl. After installing a codec, press Rescan.";
        assert_eq!(
            localization.text(MessageId::CodecSettingsDescription),
            description
        );
        assert_eq!(localization.text(MessageId::CodecSettingsRescan), "Rescan");
        assert_eq!(
            localization.text(MessageId::CodecSettingsRescanHint),
            "Load the codec libraries again, for example after installing one"
        );
        assert_eq!(
            localization.text(MessageId::CodecSettingsRescanStatus),
            "The codec libraries were scanned again"
        );
        assert_eq!(
            localization.text(MessageId::CodecSettingsFormatHeader),
            "Format"
        );
        assert_eq!(
            localization.text(MessageId::CodecSettingsOperationHeader),
            "Operation"
        );
        assert_eq!(
            localization.text(MessageId::CodecSettingsStatusHeader),
            "Status"
        );
        assert_eq!(
            localization.text(MessageId::CodecSettingsProviderHeader),
            "Provider and guidance"
        );
    }

    #[test]
    fn no_format_name_is_an_extension_or_empty() {
        let localization = Localizer::bootstrap();
        for format in [
            ImageFormat::Jpeg,
            ImageFormat::Png,
            ImageFormat::Tiff,
            ImageFormat::Webp,
            ImageFormat::Jxl,
            ImageFormat::Avif,
            ImageFormat::Heic,
            ImageFormat::Cr2,
            ImageFormat::Cr3,
            ImageFormat::Nef,
            ImageFormat::Arw,
            ImageFormat::Dng,
            ImageFormat::Raf,
            ImageFormat::Nrw,
            ImageFormat::Srw,
            ImageFormat::Orf,
            ImageFormat::Rw2,
            ImageFormat::Pef,
            ImageFormat::Video,
        ] {
            let name = format_name(format, &localization);
            assert!(!name.is_empty(), "{format:?} has an empty name");
            assert!(
                !name.starts_with('.'),
                "{format:?} name starts with a dot: {name}"
            );
            // Names should not look like bare file extensions.
            assert!(
                !name.eq_ignore_ascii_case(format!(".{}", format.as_str()).as_str()),
                "{format:?} name is just the extension"
            );
        }
    }
}

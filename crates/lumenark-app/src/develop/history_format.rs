//! Formats Develop history step descriptors in the active catalog.
//! Format history step descriptors in the active catalog.
//!
//! Services deliver presentation-neutral [`HistoryStepDescriptor`] values from
//! `lumenark-services`, never formatted text. This module maps them to the
//! registered `develop-history-*` messages and the shared
//! `develop-adjustment-name` and `develop-light-slider-name` selects, so the
//! visible history re-renders when the active catalog changes, without
//! recomputing the history and without changing stored data. Snapshot names,
//! author names, look names, and layer names are raw values and stay verbatim
//! in their named arguments. Every summary is a complete message that takes
//! each part as a complete message in a named argument, so translations
//! reorder arguments instead of assembling fragments.

use lumenark_core::AdjustmentKind;
use lumenark_services::{
    HistoryChangeDescriptor, HistoryPartDescriptor, HistoryStepDescriptor, LayerChangeDescriptor,
    MAX_PARTS,
};

use crate::localization::{Localizer, MessageArgs, MessageId};

/// Format one history step descriptor in the active catalog.
pub(crate) fn format_step_descriptor(
    localization: &Localizer,
    descriptor: &HistoryStepDescriptor,
) -> String {
    let step = format_change(localization, &descriptor.change);
    match &descriptor.author {
        // The author is a raw name and stays verbatim.
        Some(author) => {
            let args = MessageArgs::new()
                .with("author", author.as_str())
                .with("step", step.as_str());
            localization.format(MessageId::DevelopHistoryAuthor, &args)
        }
        None => step,
    }
}

fn format_change(localization: &Localizer, change: &HistoryChangeDescriptor) -> String {
    match change {
        HistoryChangeDescriptor::Unedited => localization.text(MessageId::DevelopHistoryUnedited),
        HistoryChangeDescriptor::FirstEdits => {
            localization.text(MessageId::DevelopHistoryFirstEdits)
        }
        HistoryChangeDescriptor::Parts(parts) => format_parts(localization, parts),
    }
}

/// Format the changed parts. None means a return to an earlier step; more
/// than [`MAX_PARTS`] are counted instead of listed.
fn format_parts(localization: &Localizer, parts: &[HistoryPartDescriptor]) -> String {
    match parts {
        [] => localization.text(MessageId::DevelopHistoryBack),
        [part] => {
            let part = format_part(localization, part);
            let args = MessageArgs::new().with("part", part.as_str());
            localization.format(MessageId::DevelopHistoryOnePart, &args)
        }
        [first, second] => {
            let first = format_part(localization, first);
            let second = format_part(localization, second);
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("second", second.as_str());
            localization.format(MessageId::DevelopHistoryTwoParts, &args)
        }
        many => {
            debug_assert!(many.len() > MAX_PARTS);
            let args = MessageArgs::new().with("count", many.len());
            localization.format(MessageId::DevelopHistoryCount, &args)
        }
    }
}

fn format_part(localization: &Localizer, part: &HistoryPartDescriptor) -> String {
    match part {
        HistoryPartDescriptor::CameraProfile => {
            localization.text(MessageId::DevelopHistoryPartCameraProfile)
        }
        HistoryPartDescriptor::AiNoiseRemoval => {
            localization.text(MessageId::DevelopHistoryPartAiNoiseRemoval)
        }
        HistoryPartDescriptor::Repair => localization.text(MessageId::DevelopHistoryPartRepair),
        HistoryPartDescriptor::LensCorrection => {
            localization.text(MessageId::DevelopHistoryPartLensCorrection)
        }
        HistoryPartDescriptor::Crop => localization.text(MessageId::DevelopHistoryPartCrop),
        HistoryPartDescriptor::Adjustment(kind) => {
            let args = MessageArgs::new().with("kind", adjustment_key(*kind));
            localization.format(MessageId::DevelopAdjustmentName, &args)
        }
        HistoryPartDescriptor::LightSlider(slider) => {
            let args = MessageArgs::new().with("slider", slider.key());
            localization.format(MessageId::DevelopLightSliderName, &args)
        }
        HistoryPartDescriptor::Look(Some(name)) => {
            // The look name is a raw value and stays verbatim.
            let args = MessageArgs::new().with("name", name.as_str());
            localization.format(MessageId::DevelopHistoryPartLook, &args)
        }
        HistoryPartDescriptor::Look(None) => localization.text(MessageId::DevelopHistoryPartNoLook),
        HistoryPartDescriptor::LayerChange(change) => format_layer_change(localization, change),
        // These are called like their controls.
        HistoryPartDescriptor::Mask => localization.text(MessageId::DevelopTabMask),
        HistoryPartDescriptor::Opacity => localization.text(MessageId::DevelopLayersOpacity),
        HistoryPartDescriptor::BlendMode => localization.text(MessageId::DevelopLayersBlendMode),
        HistoryPartDescriptor::Shown => localization.text(MessageId::DevelopHistoryPartLayerShown),
        HistoryPartDescriptor::Hidden => {
            localization.text(MessageId::DevelopHistoryPartLayerHidden)
        }
        HistoryPartDescriptor::LayerName => {
            localization.text(MessageId::DevelopHistoryPartLayerName)
        }
        HistoryPartDescriptor::ColorTag => {
            localization.text(MessageId::DevelopHistoryPartLayerColorTag)
        }
        HistoryPartDescriptor::Effect => {
            localization.text(MessageId::DevelopHistoryPartLayerEffect)
        }
    }
}

fn format_layer_change(localization: &Localizer, change: &LayerChangeDescriptor) -> String {
    match change {
        LayerChangeDescriptor::Added(names) => match names.as_slice() {
            [name] => {
                let args = MessageArgs::new().with("name", name.as_str());
                localization.format(MessageId::DevelopHistoryPartLayerAddedOne, &args)
            }
            many => {
                let args = MessageArgs::new().with("count", many.len());
                localization.format(MessageId::DevelopHistoryPartLayerAddedCount, &args)
            }
        },
        LayerChangeDescriptor::Removed(names) => match names.as_slice() {
            [name] => {
                let args = MessageArgs::new().with("name", name.as_str());
                localization.format(MessageId::DevelopHistoryPartLayerRemovedOne, &args)
            }
            many => {
                let args = MessageArgs::new().with("count", many.len());
                localization.format(MessageId::DevelopHistoryPartLayerRemovedCount, &args)
            }
        },
        LayerChangeDescriptor::Changed => {
            localization.text(MessageId::DevelopHistoryPartLayersChanged)
        }
        LayerChangeDescriptor::One { name, parts } if parts.is_empty() => {
            let args = MessageArgs::new().with("name", name.as_str());
            localization.format(MessageId::DevelopHistoryPartLayerOne, &args)
        }
        LayerChangeDescriptor::One { name, parts } => {
            let change = format_parts(localization, parts);
            let args = MessageArgs::new()
                .with("name", name.as_str())
                .with("change", change.as_str());
            localization.format(MessageId::DevelopHistoryPartLayerChanged, &args)
        }
        LayerChangeDescriptor::Order => localization.text(MessageId::DevelopHistoryPartLayerOrder),
    }
}

/// The stable select key of an adjustment group for the app messages, shared
/// with the adjustments panels. This is a stable identifier, not display text.
pub(crate) fn adjustment_key(kind: AdjustmentKind) -> &'static str {
    match kind {
        AdjustmentKind::NoiseReduction => "noise-reduction",
        AdjustmentKind::Skin => "skin",
        AdjustmentKind::WhiteBalance => "white-balance",
        AdjustmentKind::Light => "light",
        AdjustmentKind::Curves => "curves",
        AdjustmentKind::Mixer => "mixer",
        AdjustmentKind::BlackWhite => "black-white",
        AdjustmentKind::Color => "color",
        AdjustmentKind::Grading => "grading",
        AdjustmentKind::Sharpening => "sharpening",
        AdjustmentKind::Vignette => "vignette",
        AdjustmentKind::Grain => "grain",
    }
}

#[cfg(test)]
mod tests {
    use lumenark_services::LightSliderKind;

    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;

    fn step(change: HistoryChangeDescriptor) -> HistoryStepDescriptor {
        HistoryStepDescriptor {
            author: None,
            change,
        }
    }

    fn parts(descriptors: Vec<HistoryPartDescriptor>) -> HistoryChangeDescriptor {
        HistoryChangeDescriptor::Parts(descriptors)
    }

    fn format(localization: &Localizer, change: HistoryChangeDescriptor) -> String {
        format_step_descriptor(localization, &step(change))
    }

    #[test]
    fn exact_english_for_the_step_kinds() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            format(&localization, HistoryChangeDescriptor::Unedited),
            "Unedited"
        );
        assert_eq!(
            format(&localization, HistoryChangeDescriptor::FirstEdits),
            "First edits"
        );
        assert_eq!(
            format(&localization, parts(vec![])),
            "Back to an earlier step"
        );
        // More than MAX_PARTS parts are counted, not listed.
        let many = parts(vec![
            HistoryPartDescriptor::CameraProfile,
            HistoryPartDescriptor::Repair,
            HistoryPartDescriptor::Crop,
        ]);
        assert_eq!(format(&localization, many), "3 changes");
    }

    #[test]
    fn exact_english_for_every_part_variant() {
        let localization = Localizer::bootstrap();
        let one = |part: HistoryPartDescriptor| format(&localization, parts(vec![part]));
        assert_eq!(one(HistoryPartDescriptor::CameraProfile), "Camera profile");
        assert_eq!(
            one(HistoryPartDescriptor::AiNoiseRemoval),
            "AI noise removal"
        );
        assert_eq!(one(HistoryPartDescriptor::Repair), "Repair");
        assert_eq!(
            one(HistoryPartDescriptor::LensCorrection),
            "Lens correction"
        );
        assert_eq!(one(HistoryPartDescriptor::Crop), "Crop");
        // The adjustment names are byte-identical to the previous literals.
        for kind in AdjustmentKind::ALL {
            assert_eq!(
                one(HistoryPartDescriptor::Adjustment(kind)),
                kind.name(),
                "{kind:?}"
            );
        }
        for (slider, expected) in [
            (LightSliderKind::Exposure, "Exposure"),
            (LightSliderKind::Brightness, "Brightness"),
            (LightSliderKind::Contrast, "Contrast"),
            (LightSliderKind::Highlights, "Highlights"),
            (LightSliderKind::Shadows, "Shadows"),
            (LightSliderKind::Whites, "Whites"),
            (LightSliderKind::Blacks, "Blacks"),
        ] {
            assert_eq!(one(HistoryPartDescriptor::LightSlider(slider)), expected);
        }
        assert_eq!(
            one(HistoryPartDescriptor::Look(Some("Film".to_string()))),
            "Look “Film”"
        );
        assert_eq!(one(HistoryPartDescriptor::Look(None)), "No look");
        assert_eq!(
            one(HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Added(vec!["Sky".to_string()])
            )),
            "Add “Sky”"
        );
        assert_eq!(
            one(HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Added(vec!["Sky".to_string(), "Face".to_string()])
            )),
            "Add 2 layers"
        );
        assert_eq!(
            one(HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Removed(vec!["Sky".to_string()])
            )),
            "Delete “Sky”"
        );
        assert_eq!(
            one(HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Removed(vec!["Sky".to_string(), "Face".to_string()])
            )),
            "Delete 2 layers"
        );
        assert_eq!(
            one(HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Changed
            )),
            "Layers"
        );
        assert_eq!(
            one(HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::One {
                    name: "Face".to_string(),
                    parts: vec![],
                }
            )),
            "Layer “Face”"
        );
        assert_eq!(
            one(HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Order
            )),
            "Order of layers"
        );
    }

    #[test]
    fn exact_english_for_the_changes_of_one_layer() {
        let localization = Localizer::bootstrap();
        let sky = |changes: &[HistoryPartDescriptor]| {
            let change = LayerChangeDescriptor::One {
                name: "Sky".to_string(),
                parts: changes.to_vec(),
            };
            format(
                &localization,
                parts(vec![HistoryPartDescriptor::LayerChange(change)]),
            )
        };
        let color = HistoryPartDescriptor::Adjustment(AdjustmentKind::Color);
        for (part, expected) in [
            (color.clone(), "“Sky”: Color"),
            (
                HistoryPartDescriptor::LightSlider(LightSliderKind::Exposure),
                "“Sky”: Exposure",
            ),
            (HistoryPartDescriptor::Mask, "“Sky”: Mask"),
            (HistoryPartDescriptor::Opacity, "“Sky”: Opacity"),
            (HistoryPartDescriptor::BlendMode, "“Sky”: Blend mode"),
            (HistoryPartDescriptor::Shown, "“Sky”: Shown"),
            (HistoryPartDescriptor::Hidden, "“Sky”: Hidden"),
            (HistoryPartDescriptor::LayerName, "“Sky”: Name"),
            (HistoryPartDescriptor::ColorTag, "“Sky”: Color tag"),
            (HistoryPartDescriptor::Effect, "“Sky”: Effect"),
        ] {
            assert_eq!(sky(&[part]), expected);
        }
        let mask = HistoryPartDescriptor::Mask;
        assert_eq!(sky(&[color.clone(), mask.clone()]), "“Sky”: Color, Mask");
        let opacity = HistoryPartDescriptor::Opacity;
        assert_eq!(sky(&[color, mask, opacity]), "“Sky”: 3 changes");
    }

    #[test]
    fn exact_english_for_summaries_and_the_author_wrapper() {
        let localization = Localizer::bootstrap();
        let two = parts(vec![
            HistoryPartDescriptor::Adjustment(AdjustmentKind::Light),
            HistoryPartDescriptor::Adjustment(AdjustmentKind::Color),
        ]);
        assert_eq!(format(&localization, two), "Light, Color");
        let authored = HistoryStepDescriptor {
            author: Some("Alice".to_string()),
            change: parts(vec![HistoryPartDescriptor::LightSlider(
                LightSliderKind::Exposure,
            )]),
        };
        assert_eq!(
            format_step_descriptor(&localization, &authored),
            "Alice: Exposure"
        );
        let authored_unedited = HistoryStepDescriptor {
            author: Some("Alice".to_string()),
            change: HistoryChangeDescriptor::Unedited,
        };
        assert_eq!(
            format_step_descriptor(&localization, &authored_unedited),
            "Alice: Unedited"
        );
    }

    #[test]
    fn a_non_english_catalog_reorders_the_named_arguments() {
        // The shared synthetic fixture is token-only formatting data, not a
        // translation; its history entries were independently validated as
        // formatting tokens on 2026-12-28.
        let localization = synthetic_localizer();
        assert_eq!(localization.active_tag(), "de");
        // The author wrapper puts the step before the author.
        let authored = HistoryStepDescriptor {
            author: Some("Alice".to_string()),
            change: parts(vec![HistoryPartDescriptor::LightSlider(
                LightSliderKind::Exposure,
            )]),
        };
        assert_eq!(
            format_step_descriptor(&localization, &authored),
            "H:HS-exposure@Alice"
        );
        // The two-part summary swaps the parts, and the stable select keys
        // choose the token branches.
        let two = parts(vec![
            HistoryPartDescriptor::Adjustment(AdjustmentKind::Light),
            HistoryPartDescriptor::Adjustment(AdjustmentKind::Color),
        ]);
        assert_eq!(format(&localization, two), "H2:HA-color+HA-light");
        // The count keeps its numeric argument and the one/other plurals.
        let many = parts(vec![
            HistoryPartDescriptor::CameraProfile,
            HistoryPartDescriptor::Repair,
            HistoryPartDescriptor::Crop,
        ]);
        assert_eq!(format(&localization, many), "H=3");
        let one = MessageArgs::new().with("count", 1usize);
        assert_eq!(
            localization.format(MessageId::DevelopHistoryCount, &one),
            "H1=1"
        );
        // Raw values stay verbatim, and missing messages fall back to English.
        assert_eq!(
            format(
                &localization,
                parts(vec![HistoryPartDescriptor::Look(Some("Film".to_string()))])
            ),
            "Look “Film”"
        );
        assert_eq!(
            format(&localization, HistoryChangeDescriptor::Unedited),
            "H-unedited"
        );
    }

    #[test]
    fn the_same_descriptor_rerenders_when_the_catalog_changes() {
        // No history is recomputed here: one descriptor, two catalogs.
        let descriptor = step(parts(vec![HistoryPartDescriptor::LightSlider(
            LightSliderKind::Exposure,
        )]));
        let english = Localizer::bootstrap();
        assert_eq!(format_step_descriptor(&english, &descriptor), "Exposure");
        let synthetic = synthetic_localizer();
        assert_eq!(
            format_step_descriptor(&synthetic, &descriptor),
            "HS-exposure"
        );
        // And back again, which is what a language change in the app does.
        assert_eq!(format_step_descriptor(&english, &descriptor), "Exposure");
    }
}

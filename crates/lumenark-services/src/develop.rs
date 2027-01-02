//! Editing photos: everything that changes the edit graph.
//!
//! [`session`] is the photo that is open in a window, with its [`history`]. [`layers`], [`repairs`],
//! and [`upright`] change it, and [`preset`], [`layer_template`], and [`edit_copy`] use edits for
//! other photos. [`photo_merge`] makes a new photo from several. [`commands`] does the same without a window, for the MCP server. New RAW photos
//! begin with [`starting_detail`] and [`starting_lens`]. Pixels are calculated in `lumenark-image`.

mod ai_denoise;
mod ai_sharpen;
mod color_brush;
mod color_chart;
mod commands;
mod dodge_burn;
mod edge_brush;
mod edit_copy;
mod enlarge_view;
pub(crate) mod history;
mod layer_template;
mod layers;
mod mask_moves;
mod mask_search;
pub(crate) mod network;
mod pen_pressure;
mod people;
mod photo_merge;
pub(crate) mod preset;
mod repair_search;
mod repairs;
pub(crate) mod session;
mod sky;
pub(crate) mod starting_detail;
pub(crate) mod starting_lens;
mod step_name;
mod upright;
mod validation;

pub use ai_denoise::{DenoiseJob, DenoisedPhoto};
pub use ai_sharpen::{PhotoNetworks, SharpenJob, SharpenedPhoto};
pub use color_brush::{SimilaritySettings, start_color_stroke};
pub use color_chart::{ChartSearch, ChartUse};
pub use commands::{
    DevelopCommand, DevelopCommandOutcome, LayerParameter, NewLayer, apply_develop_command,
    apply_develop_command_detailed,
};
pub use dodge_burn::{DodgeBurn, LightChange, Tones};
pub use edge_brush::{EdgeArea, EdgeSearch, EdgeSettings, set_edge_settings, start_edge_stroke};
pub use edit_copy::{
    CopiedEdits, DevelopPresetOutcome, EditChange, apply_develop_preset,
    apply_develop_preset_detailed, change_edit_graph, change_edits, copy_edits,
};
pub use enlarge_view::{EnlargeViewJob, EnlargedView};
pub use history::{History, read_edits};
pub use layer_template::{
    LAYER_TEMPLATE_EXTENSION, LayerTemplate, MaskDoubt, MaskImageProblem, PlacedLayers,
    TemplateFileKind, TemplateImportReport, TemplateJob, TemplateReport, TemplateSearch,
    add_placed_layers, export_templates, finish_template, import_templates,
};
pub use layers::{
    add_brush_stroke, add_layer, add_mask_component, clear_brush_strokes, duplicate_layer,
    extend_brush_stroke, group_layers, move_layer_to, move_mask, remove_layer,
    remove_mask_component, rename_layer, reorder_layer, set_effect_value, set_layer_adjustments,
    set_layer_blend_mode, set_layer_color_tag, set_layer_enabled, set_layer_opacity,
    set_mask_component_combine, set_mask_component_shape, set_mask_density,
    set_mask_edge_smoothness, set_mask_feather, set_mask_inverted, ungroup_layers,
};
pub use mask_search::{FoundMask, MaskSearch, WantedMask, add_found_mask};
pub use network::NetworkProgress;
pub use pen_pressure::{PenFactors, PenSettings, PressureUse};
pub use people::{FoundPeople, PeopleSearch, Retouch};
pub use photo_merge::{MergeProgress, MergedPhoto, merge_photos_to_hdr, merge_photos_to_panorama};
pub use preset::{CopiedAdjustments, DevelopPreset, rename_develop_preset};
pub use repair_search::{
    CopiedRepairs, FoundRepairs, RepairCopy, RepairCopyJob, RepairCopyReport, RepairSearch,
    add_found_repairs, finish_repair_copy,
};
pub use repairs::{
    RepairPlace, RepairSettings, add_repair, clear_repairs, find_other_source, middle_of,
    move_repair, move_repair_source, remove_repair, set_repair_settings,
};
pub use session::{ImageSession, LensChoice, Shown, SubjectSearch};
pub use sky::SkySearch;
pub use starting_detail::use_starting_detail;
pub use starting_lens::use_starting_lens;
pub use step_name::{
    HistoryChangeDescriptor, HistoryPartDescriptor, HistoryStepDescriptor, LayerChangeDescriptor,
    LightSliderKind, MAX_PARTS, step_descriptors,
};
pub use upright::UprightSearch;
pub use validation::validate_develop_preset;

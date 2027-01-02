//! The Develop module: editing the open photo.
//!
//! [`editor`] arranges it. [`canvas`] shows the photo, and [`preview`] keeps it up to date. Tools that work directly on it are
//! [`mask_tools`] (with [`hue_wheel`] in the panel), [`crop_tool`], [`repair_tool`], [`grey_picker`], and [`people_tool`], which are chosen in the
//! [`tool_bar`]. [`edge_brush_tool`] finds the edges for the brush. The panels beside it are in [`tabs`]: [`adjustments_panel`], [`layers_panel`],
//! [`lens_panel`], and [`look_panel`] (with [`color_chart`]). [`history_format`] formats the
//! presentation-neutral history step descriptors in the active catalog. Below it is the [`filmstrip`].

pub mod adjustments_panel;
pub mod area_tools;
pub mod camera_jpeg;
pub mod canvas;
pub mod color_chart;
pub mod color_tools;
pub mod credentials;
pub mod crop_tool;
pub mod denoise_tool;
pub mod dodge_burn_tool;
pub mod edge_brush_tool;
pub mod edit_presets;
pub mod editor;
pub(crate) mod enlarge_tool;
pub mod filmstrip;
pub mod focus_mode;
pub mod focus_points;
pub mod grey_picker;
pub mod histogram;
pub mod history_format;
pub mod hue_wheel;
pub mod layer_templates;
pub mod layer_thumbnails;
pub mod layers_panel;
pub mod lens_panel;
pub mod look_panel;
pub mod loupe;
pub mod map_panel;
pub mod mask_tools;
pub mod node_view;
pub mod people_tool;
pub mod preset_dialog;
pub mod preview;
pub mod profile_text;
pub mod ready_photos;
pub mod repair_search;
pub mod repair_tool;
pub mod sharpen_tool;
pub mod tabs;
pub mod tool_bar;

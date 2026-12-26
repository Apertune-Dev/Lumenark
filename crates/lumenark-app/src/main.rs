//! Lumenark desktop application (egui frontend).

// Otherwise, Windows opens a console next to the window. Debug builds keep it for the log.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adjustments_panel;
mod ai_settings;
mod ai_tasks;
mod app;
mod area_tools;
mod background;
mod backup_window;
mod canvas;
mod capture_time_dialog;
mod color_tools;
mod credits;
mod crop_tool;
mod description_editor;
mod develop_tabs;
mod edit_presets;
mod export_presets;
mod export_run;
mod export_view;
mod filmstrip;
mod fingers;
mod focus_mode;
mod focus_points;
mod histogram;
mod icon;
mod import;
mod import_duplicates;
mod import_history;
mod import_presets;
mod import_similar;
mod import_view;
mod layer_templates;
mod layer_thumbnails;
mod layers_panel;
mod lens_panel;
mod library_details;
mod library_filter;
mod library_pairs;
mod library_sidebar;
mod library_undo;
mod library_view;
mod look_panel;
mod loupe;
mod mask_tools;
mod missing_files;
mod node_view;
mod pen;
mod pen_settings;
mod people_tool;
mod plugin_window;
mod preset_dialog;
mod preview;
mod ready_photos;
mod repair_search;
mod repair_tool;
mod screen_colors;
mod screen_hdr;
mod screen_map;
mod screen_settings;
mod second_screen;
mod second_window;
mod settings;
mod settings_profiles;
mod settings_window;
mod shortcut_settings;
mod shortcuts;
mod sidecar_writer;
mod similar_photos;
mod similar_review;
mod tablet_bar;
mod tablet_keys;
mod tasks;
// Tethering is not available on Windows (ADR-030).
#[cfg_attr(windows, path = "no_tether.rs")]
mod tether;
mod theme;
mod theme_settings;
mod thumbnail_textures;
mod tool_bar;
mod watch;

use std::sync::Arc;

use eframe::egui_wgpu;
use tracing_subscriber::EnvFilter;

fn graphics_setup() -> egui_wgpu::WgpuConfiguration {
    // Let textures be as large as the graphics card allows, instead of 8192 pixels.
    let wgpu_setup = egui_wgpu::WgpuSetupCreateNew {
        device_descriptor: Arc::new(|adapter| wgpu::DeviceDescriptor {
            label: Some("lumenark"),
            required_limits: adapter.limits(),
            ..Default::default()
        }),
        // eframe adds the display handle.
        ..egui_wgpu::WgpuSetupCreateNew::without_display_handle()
    };
    egui_wgpu::WgpuConfiguration {
        surface: egui_wgpu::SurfaceConfig {
            present_mode: present_mode(),
            ..egui_wgpu::SurfaceConfig::HIGH_THROUGHPUT
        },
        wgpu_setup: wgpu_setup.into(),
        ..Default::default()
    }
}

/// How finished frames are passed to the screen.
///
/// With vsync on Linux, resizing the window queues frames much faster than the
/// screen shows them. The window then lags behind and freezes for half a second or
/// longer. Without vsync, outdated frames are skipped. Desktops that compose
/// windows, as all Wayland ones do, still show only complete frames.
fn present_mode() -> wgpu::PresentMode {
    if cfg!(target_os = "linux") {
        wgpu::PresentMode::AutoNoVsync
    } else {
        wgpu::PresentMode::AutoVsync
    }
}

fn main() -> eframe::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,wgpu_core=warn,wgpu_hal=warn")),
        )
        .init();

    tracing::info!("Starting Lumenark v{}", env!("CARGO_PKG_VERSION"));

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu, // ADR-004
        wgpu_options: graphics_setup(),
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Lumenark")
            .with_app_id(icon::APP_ID)
            .with_icon(icon::load()),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Lumenark",
        options,
        Box::new(|cc| Ok(Box::new(app::LumenarkApp::new(cc)?))),
    );
    if let Err(e) = &result {
        show_start_error(&e.to_string());
    }
    result
}

/// Apps have no visible log on Windows and macOS, so nothing would seem to happen.
fn show_start_error(error: &str) {
    if cfg!(any(windows, target_os = "macos")) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Lumenark")
            .set_description(format!("Lumenark had to close: {error}"))
            .show();
    }
}

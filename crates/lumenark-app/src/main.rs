//! Lumenark desktop application (egui frontend).

// Otherwise, Windows opens a console next to the window. Debug builds keep it for the log.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai_tasks;
mod app;
mod assistants;
mod background;
mod backup_window;
mod controls;
mod credits;
mod develop;
mod export;
mod icon;
mod import;
mod labeled_progress;
mod library;
mod localization;
mod pen;
mod plugin_window;
mod print;
mod screens;
mod settings;
mod shortcuts;
mod tasks;
// Tethering is not available on Windows (ADR-030).
#[cfg_attr(windows, path = "no_tether.rs")]
mod tether;
mod theme;
mod thumbnail_textures;
mod toggle;

use std::process::ExitCode;
use std::sync::Arc;

use eframe::egui_wgpu;
use tracing_subscriber::EnvFilter;

use localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};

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

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    if arguments.next().as_deref() == Some("mcp") {
        // Without a window. The app can be open at the same time (ADR-055).
        return lumenark_mcp::run("lumenark mcp", arguments, Some(app::default_catalog()));
    }

    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,wgpu_core=warn,wgpu_hal=warn")),
        )
        .init();

    // Load local settings and apply a default profile once before creating the
    // native title. The app shares this localizer and these exact settings.
    let startup = app::Startup::load();
    let localization = startup.localization.clone();

    tracing::info!("Starting Lumenark v{}", env!("CARGO_PKG_VERSION"));
    tracing::debug!(catalog = %localization.active_tag(), "Active UI catalog");

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu, // ADR-004
        system_font_fallback: false,      // The app does this for the chosen language
        wgpu_options: graphics_setup(),
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(screens::start_size::START_SIZE)
            .with_min_inner_size([800.0, 600.0])
            .with_title(app::window_title(&localization))
            .with_app_id(icon::APP_ID)
            .with_icon(icon::load()),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Lumenark",
        options,
        Box::new(move |cc| Ok(Box::new(app::LumenarkApp::new(cc, startup)?))),
    );
    if let Err(e) = &result {
        tracing::error!(error = %e, "Failed to start");
        show_start_error(&localization, &e.to_string());
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// Apps have no visible log on Windows and macOS, so nothing would seem to happen.
///
/// The title and the message wrapper are app-owned and localized; the raw
/// diagnostic is passed as technical details and is not claimed as translated.
/// Native buttons and window chrome keep following the operating system.
fn show_start_error(localization: &Localizer, error: &str) {
    if cfg!(any(windows, target_os = "macos")) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(localization.format(MessageId::StartupErrorTitle, &MessageArgs::new()))
            .set_description(localization.format(
                MessageId::StartupErrorDescription,
                &MessageArgs::new().with(TECHNICAL_DETAILS, error),
            ))
            .show();
    }
}

//! Apertune desktop application (egui frontend).

mod app;
mod canvas;
mod histogram;
mod preview;
mod icon;
mod theme;

use std::sync::Arc;

use eframe::egui_wgpu;
use tracing_subscriber::EnvFilter;

/// Let textures be as large as the graphics card allows, instead of 8192 pixels.
fn graphics_setup() -> egui_wgpu::WgpuConfiguration {
    let setup = egui_wgpu::WgpuSetupCreateNew {
        device_descriptor: Arc::new(|adapter| wgpu::DeviceDescriptor {
            label: Some("apertune"),
            required_limits: adapter.limits(),
            ..Default::default()
        }),
        ..Default::default()
    };
    egui_wgpu::WgpuConfiguration {
        wgpu_setup: egui_wgpu::WgpuSetup::CreateNew(setup),
        ..Default::default()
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

    tracing::info!("Starting Apertune v{}", env!("CARGO_PKG_VERSION"));

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu, // ADR-004
        wgpu_options: graphics_setup(),
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Apertune")
            .with_app_id(icon::APP_ID)
            .with_icon(icon::load()),
        ..Default::default()
    };

    eframe::run_native(
        "Apertune",
        options,
        Box::new(|cc| Ok(Box::new(app::ApertuneApp::new(cc)))),
    )
}

//! The map in the Info tab, showing where a photo was taken.
//!
//! Tiles come from OpenStreetMap and are cached on disk, so previously
//! viewed areas work offline. The map state is per-panel UI state and is
//! not saved between runs. Nothing is requested before the map is shown, so it
//! stays offline if the user turned it off in the settings.

use eframe::egui::{self, Color32, Context, Pos2, Response, Stroke, Ui, Vec2};
use lumenark_core::Position;
use walkers::{
    HeaderValue, HttpOptions, HttpTiles, Map, MapMemory, Plugin, Projector, lat_lon,
    sources::OpenStreetMap,
};

/// Height of the embedded map, in points.
const MAP_HEIGHT: f32 = 200.0;
/// Zoom level when the map opens on a photo.
const INITIAL_ZOOM: f64 = 12.0;
/// User agent sent to the tile server, as the OSM policy requires.
const USER_AGENT: &str = concat!("Lumenark/", env!("CARGO_PKG_VERSION"));

/// State of the map in the Info tab.
pub(crate) struct MapPanel {
    /// The tile source, created on first use. Must persist between frames.
    tiles: Option<HttpTiles>,
    /// Pan and zoom state. Must persist between frames.
    memory: MapMemory,
    /// The position the map was last centered on, to detect photo changes.
    centered_on: Option<Position>,
}

impl MapPanel {
    pub(crate) fn new() -> Self {
        Self {
            tiles: None,
            memory: MapMemory::default(),
            centered_on: None,
        }
    }

    /// Forget the map, and stop asking for its tiles.
    pub(crate) fn stop(&mut self) {
        *self = Self::new();
    }

    /// Render the map centered on `position`, with a marker and the
    /// OpenStreetMap attribution.
    pub(crate) fn ui(&mut self, ui: &mut Ui, position: Position, ctx: &Context) {
        if self.tiles.is_none() {
            let options = HttpOptions {
                cache: Some(crate::app::paths::map_tile_cache_path()),
                user_agent: HeaderValue::from_str(USER_AGENT).ok(),
                ..HttpOptions::default()
            };
            self.tiles = Some(HttpTiles::with_options(OpenStreetMap, options, ctx.clone()));
        }

        // Recenter when a different photo is shown.
        if self.centered_on != Some(position) {
            self.memory
                .center_at(lat_lon(position.latitude, position.longitude));
            let _ = self.memory.set_zoom(INITIAL_ZOOM);
            self.centered_on = Some(position);
        }

        let Some(tiles) = self.tiles.as_mut() else {
            return;
        };
        let map_position = lat_lon(position.latitude, position.longitude);
        let marker = MarkerPlugin {
            position: map_position,
        };

        let size = Vec2::new(ui.available_width(), MAP_HEIGHT);
        ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
            Map::new(Some(tiles), &mut self.memory, map_position)
                .with_plugin(marker)
                .show(ui, |_, _, _, _| ());
        });

        // Required by the OSM tile usage policy: visible without interaction.
        ui.horizontal(|ui| {
            ui.small("© ");
            ui.hyperlink_to(
                "OpenStreetMap contributors",
                "https://www.openstreetmap.org/copyright",
            );
        });
    }
}

/// Draws a marker at the photo's position.
struct MarkerPlugin {
    position: walkers::Position,
}

impl Plugin for MarkerPlugin {
    fn run(
        self: Box<Self>,
        ui: &mut Ui,
        _response: &Response,
        projector: &Projector,
        _memory: &MapMemory,
    ) {
        let screen = projector.project(self.position);
        let center = Pos2::new(screen.x, screen.y);
        let painter = ui.painter();
        painter.circle_filled(center, 6.0, Color32::from_rgb(220, 40, 40));
        painter.circle_stroke(center, 6.0, Stroke::new(2.0, Color32::WHITE));
    }
}

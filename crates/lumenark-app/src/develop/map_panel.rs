//! The map in the photo info of the History tab, showing where a photo was taken.
//!
//! Tiles come from OpenStreetMap and are cached on disk, so previously
//! viewed areas work offline. The map state is per-panel UI state and is
//! not saved between runs. Nothing is requested before the map is shown, so it
//! stays offline if the user turned it off in the settings.

use std::path::PathBuf;

use eframe::egui::{self, Color32, Context, Pos2, Rect, Response, Stroke, Ui, Vec2};
use lumenark_core::Position;
use walkers::{
    HeaderValue, HttpOptions, HttpTiles, Map, MapMemory, Plugin, Projector, lat_lon,
    sources::OpenStreetMap,
};

use crate::controls::text_width;

/// Height of the embedded map, in points.
const MAP_HEIGHT: f32 = 200.0;
/// Zoom level when the map opens on a photo.
const INITIAL_ZOOM: f64 = 12.0;
const CREDIT: &str = "© OpenStreetMap contributors";
const CREDIT_URL: &str = "https://www.openstreetmap.org/copyright";
/// User agent sent to the tile server, as the OSM policy requires.
const USER_AGENT: &str = concat!("Lumenark/", env!("CARGO_PKG_VERSION"));

/// State of the map in the photo info.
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
        let size = Vec2::new(ui.available_width(), MAP_HEIGHT);
        let place = Rect::from_min_size(ui.cursor().min, size);
        let is_known = self.centered_on == Some(position);
        if !may_show(place, ui.clip_rect(), is_known) {
            ui.allocate_space(size);
            return;
        }
        if self.tiles.is_none() {
            let options = http_options(crate::app::paths::map_tile_cache_path());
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

        // The map would move with the wheel, and keep the history above it from scrolling.
        let scrolled = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta));
        ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
            Map::new(Some(tiles), &mut self.memory, map_position)
                .with_plugin(marker)
                .show(ui, |_, _, _, _| ());
        });
        ui.input_mut(|i| i.smooth_scroll_delta = scrolled);

        // Required by the OSM tile usage policy: visible without interaction, and therefore in a
        // corner of the part that is in sight.
        let mut corner = place.intersect(ui.clip_rect()).right_bottom() - Vec2::splat(4.0);
        let font = egui::TextStyle::Small.resolve(ui.style());
        let size = Vec2::new(text_width(ui, CREDIT, font.clone()), font.size + 2.0);
        // Not over the text above the map, if only an edge is in sight.
        corner.y = corner.y.max(place.top() + size.y + 4.0);
        let credit = Rect::from_min_size(corner - size, size);
        let background = ui.visuals().panel_fill;
        ui.painter()
            .rect_filled(credit.expand(3.0), 2.0, background);
        let text = egui::RichText::new(CREDIT).small();
        let link = egui::Hyperlink::from_label_and_url(text, CREDIT_URL);
        ui.new_child(egui::UiBuilder::new().max_rect(credit))
            .add(link);
    }
}

/// How to ask for tiles, which are kept in the folder `cache`. If the server cannot be reached,
/// tiles from there are also shown after they expired.
fn http_options(cache: PathBuf) -> HttpOptions {
    HttpOptions {
        cache: Some(cache),
        user_agent: HeaderValue::from_str(USER_AGENT).ok(),
        ..HttpOptions::default()
    }
}

/// Whether to show the map, which asks the server for the area. It is below the history, so users
/// who only look at that, and see just its edge, do not ask. Once shown for a photo, it stays.
fn may_show(place: Rect, visible: Rect, is_known: bool) -> bool {
    let seen = place.intersect(visible).height();
    let needed = (MAP_HEIGHT * 0.75).min(visible.height());
    seen > 0.0 && (is_known || seen >= needed)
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

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    use walkers::sources::{Attribution, TileUrls};
    use walkers::{HttpSource, TileData, TileId, TiledSource};

    use super::*;

    /// A tile server on this computer.
    struct LocalTiles(u16);

    impl TileUrls for LocalTiles {
        fn tile_url(&self, tile: TileId) -> String {
            let port = self.0;
            format!(
                "http://127.0.0.1:{port}/{}/{}/{}.png",
                tile.zoom, tile.x, tile.y
            )
        }

        fn attribution(&self) -> Attribution {
            OpenStreetMap.attribution()
        }
    }

    /// Whether the tile `x` arrives, as after a start of the app with the folder `cache`.
    fn gets_tile(port: u16, cache: &std::path::Path, x: u32) -> bool {
        let options = http_options(cache.to_path_buf());
        let mut source = HttpSource::new(LocalTiles(port), options, Context::default());
        let tile = TileId { x, y: 1, zoom: 2 };
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(20) {
            match source.data(tile) {
                TileData::Ready(_) => return true,
                TileData::Missing => return false,
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        panic!("no answer about the tile");
    }

    #[test]
    fn tiles_that_were_seen_stay_without_a_network() {
        let folder = tempfile::tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        // Answers once, with a tile that expires at once, and is gone then.
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut part = [0; 1024];
            while !request.windows(4).any(|end| end == b"\r\n\r\n") {
                let length = stream.read(&mut part).unwrap();
                assert!(length > 0, "the request ended early");
                request.extend_from_slice(&part[..length]);
            }
            let answer = "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 4\r\n\
                 Cache-Control: max-age=0\r\nETag: \"1\"\r\nConnection: close\r\n\r\ntile";
            stream.write_all(answer.as_bytes()).unwrap();
            String::from_utf8(request).unwrap()
        });

        assert!(gets_tile(port, folder.path(), 1));
        let request = server.join().unwrap().to_lowercase();
        // The rules of OpenStreetMap want to know who asks.
        assert!(request.contains("user-agent: lumenark/"), "{request}");

        assert!(gets_tile(port, folder.path(), 1));
        // Another area was never seen, so this proves that the server is gone.
        assert!(!gets_tile(port, folder.path(), 2));
    }

    #[test]
    fn an_edge_of_the_map_is_not_enough_to_ask_for_it() {
        let panel = Rect::from_min_size(Pos2::ZERO, Vec2::new(280.0, 500.0));
        let map = |top: f32| Rect::from_min_size(Pos2::new(0.0, top), Vec2::new(280.0, MAP_HEIGHT));
        assert!(may_show(map(300.0), panel, false));
        assert!(!may_show(map(400.0), panel, false));
        assert!(may_show(map(400.0), panel, true));
        assert!(!may_show(map(600.0), panel, true));
        // A low window never shows all of it.
        let low = panel.with_max_y(100.0);
        assert!(may_show(map(0.0), low, false));
    }

    #[test]
    fn nothing_is_requested_while_the_map_is_out_of_sight() {
        let mut panel = MapPanel::new();
        let position = Position {
            latitude: 60.1699,
            longitude: 24.9384,
        };
        egui::__run_test_ui(|ui| {
            // A long history above it.
            ui.add_space(100_000.0);
            let top = ui.cursor().min.y;
            let ctx = ui.ctx().clone();
            panel.ui(ui, position, &ctx);
            // It still takes its place, so that the user can scroll to it.
            assert!(ui.cursor().min.y >= top + MAP_HEIGHT);
        });
        assert!(panel.tiles.is_none());
    }
}

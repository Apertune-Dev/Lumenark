//! The names of screens on Wayland. The window library only knows their connectors.

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_output::{self, WlOutput};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum};

use crate::{NamedScreen, ScreenError};

/// The first version with the names of connectors.
const VERSION: u32 = 4;

#[derive(Default)]
struct Names(Vec<NamedScreen>);

/// All screens. Empty if the desktop is too old to name their connectors.
pub fn named_screens() -> Result<Vec<NamedScreen>, ScreenError> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Names>(&connection)?;
    let handle = queue.handle();
    let mut names = Names::default();
    let list = globals.contents().clone_list();
    let is_output = |interface: &str| interface == WlOutput::interface().name;
    let outputs = list.iter().filter(|global| is_output(&global.interface));
    for (index, global) in outputs
        .filter(|global| global.version >= VERSION)
        .enumerate()
    {
        names.0.push(NamedScreen::default());
        globals
            .registry()
            .bind::<WlOutput, _, _>(global.name, VERSION, &handle, index);
    }
    queue.roundtrip(&mut names)?;
    names.0.retain(|screen| !screen.connector.is_empty());
    Ok(names.0)
}

/// Manufacturer and model, without what desktops say if they do not know them.
fn full_name(make: &str, model: &str) -> String {
    let is_known = |part: &&str| !part.is_empty() && !part.eq_ignore_ascii_case("unknown");
    let parts = [make.trim(), model.trim()];
    parts
        .into_iter()
        .filter(is_known)
        .collect::<Vec<_>>()
        .join(" ")
}

impl Dispatch<WlOutput, usize> for Names {
    fn event(
        names: &mut Self,
        _: &WlOutput,
        event: wl_output::Event,
        index: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(screen) = names.0.get_mut(*index) else {
            return;
        };
        match event {
            wl_output::Event::Geometry { make, model, .. } => {
                screen.name = full_name(&make, &model)
            }
            wl_output::Event::Mode {
                flags: WEnum::Value(flags),
                width,
                height,
                ..
            } if flags.contains(wl_output::Mode::Current) => {
                screen.size = [width, height].map(|side| side.max(0) as u32);
            }
            wl_output::Event::Name { name } => screen.connector = name,
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Names {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unknown_parts_are_left_out() {
        assert_eq!(full_name("XPP", " Artist Ultra 16 "), "XPP Artist Ultra 16");
        assert_eq!(full_name("Unknown", "0x00"), "0x00");
        assert_eq!(full_name("unknown", ""), "");
    }
}

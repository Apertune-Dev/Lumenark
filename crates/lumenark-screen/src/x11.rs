//! Desktops store the profile of each screen in a property of the root window.
//!
//! <https://www.freedesktop.org/wiki/OpenIcc/ICC_Profiles_in_X_Specification_0.4/>

use std::error::Error;

use x11rb::connection::Connection;
use x11rb::protocol::randr::{ConnectionExt as _, MonitorInfo};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};

use crate::{Colors, Screen};

/// Larger ones are damaged. In units of 4 bytes.
const MAX_LENGTH: u32 = (64 << 20) / 4;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn screen_at(middle: Option<[i32; 2]>) -> Result<Screen> {
    let (connection, number) = x11rb::connect(None)?;
    let roots = &connection.setup().roots;
    let root = roots.get(number).ok_or("there is no screen")?.root;
    let monitors = connection.randr_get_monitors(root, true)?.reply()?.monitors;
    // The numbers in the names of properties follow the same order.
    let index = index_at(&monitors, middle);
    let name = match monitors.get(index) {
        Some(monitor) => {
            let name = connection.get_atom_name(monitor.name)?.reply()?.name;
            String::from_utf8_lossy(&name).into_owned()
        }
        None => String::new(),
    };
    Ok(Screen {
        id: format!("x11:{name}"),
        name,
        colors: Colors::Unchanged(profile(&connection, root, index)?),
    })
}

/// The monitor that contains a point, or else the main one.
fn index_at(monitors: &[MonitorInfo], middle: Option<[i32; 2]>) -> usize {
    let contains = |monitor: &MonitorInfo| {
        let is_within = |position: i32, start: i16, size: u16| {
            (i32::from(start)..i32::from(start) + i32::from(size)).contains(&position)
        };
        middle.is_some_and(|[x, y]| {
            is_within(x, monitor.x, monitor.width) && is_within(y, monitor.y, monitor.height)
        })
    };
    monitors
        .iter()
        .position(contains)
        .or_else(|| monitors.iter().position(|monitor| monitor.primary))
        .unwrap_or(0)
}

fn profile(connection: &impl Connection, root: Window, index: usize) -> Result<Option<Vec<u8>>> {
    let name = match index {
        0 => "_ICC_PROFILE".to_string(),
        _ => format!("_ICC_PROFILE_{index}"),
    };
    let atom = connection.intern_atom(true, name.as_bytes())?.reply()?.atom;
    if atom == x11rb::NONE {
        return Ok(None);
    }
    let property = connection.get_property(false, root, atom, AtomEnum::ANY, 0, MAX_LENGTH)?;
    let content = property.reply()?.value;
    // Desktops leave an empty property if a profile is removed.
    Ok((!content.is_empty()).then_some(content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_of_a_window() {
        let monitor = |x, width, primary| MonitorInfo {
            x,
            width,
            height: 1080,
            primary,
            ..MonitorInfo::default()
        };
        let monitors = [monitor(1920, 2560, true), monitor(0, 1920, false)];
        assert_eq!(index_at(&monitors, Some([2000, 500])), 0);
        assert_eq!(index_at(&monitors, Some([1919, 500])), 1);
        // Unknown, or outside of all of them.
        assert_eq!(index_at(&monitors, None), 0);
        assert_eq!(index_at(&monitors, Some([100, 5000])), 0);
        let monitors = [monitor(0, 1920, false), monitor(1920, 2560, true)];
        assert_eq!(index_at(&monitors, None), 1);
        assert_eq!(index_at(&[], None), 0);
    }
}

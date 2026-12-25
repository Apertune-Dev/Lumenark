//! Whether screens have a high dynamic range on Wayland, with the protocol for color management.
//!
//! This has its own connection to the desktop, so it does not get in the way of the windows.
//!
//! <https://wayland.app/protocols/color-management-v1>

use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_output::{self, WlOutput};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::color_management::v1::client::wp_color_management_output_v1::WpColorManagementOutputV1;
use wayland_protocols::wp::color_management::v1::client::wp_color_manager_v1::{
    TransferFunction, WpColorManagerV1,
};
use wayland_protocols::wp::color_management::v1::client::wp_image_description_info_v1::{
    self, WpImageDescriptionInfoV1,
};
use wayland_protocols::wp::color_management::v1::client::wp_image_description_v1::{
    self, WpImageDescriptionV1,
};

use crate::{HdrScreen, ScreenError};

/// What desktops say if they do not know how bright a screen gets. It is the limit of the format.
const UNKNOWN_PEAK: u32 = 10_000;
/// White in files with a high dynamic range, in candela per square metre.
const USUAL_WHITE: u32 = 203;

#[derive(Default)]
struct Outputs(Vec<Output>);

struct Output {
    id: ObjectId,
    size: [u32; 2],
    is_ready: bool,
    has_hdr: bool,
    white: Option<u32>,
    peak: Option<u32>,
}

impl Outputs {
    fn get(&mut self, id: &ObjectId) -> Option<&mut Output> {
        self.0.iter_mut().find(|output| output.id == *id)
    }
}

/// All screens. Empty if the desktop does not support color management.
pub fn hdr_screens() -> Result<Vec<HdrScreen>, ScreenError> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Outputs>(&connection)?;
    let handle = queue.handle();
    let Ok(manager) = globals.bind::<WpColorManagerV1, _, _>(&handle, 1..=1, ()) else {
        return Ok(Vec::new());
    };
    let mut outputs = Outputs::default();
    let list = globals.contents().clone_list();
    let is_output = |interface: &str| interface == WlOutput::interface().name;
    for global in list.iter().filter(|global| is_output(&global.interface)) {
        let version = global.version.min(2);
        let output: WlOutput = globals.registry().bind(global.name, version, &handle, ());
        let id = output.id();
        let description = manager
            .get_output(&output, &handle, ())
            .get_image_description(&handle, id.clone());
        outputs.0.push(Output {
            id: id.clone(),
            size: [0; 2],
            is_ready: false,
            has_hdr: false,
            white: None,
            peak: None,
        });
        // The answer has to be there before the next question.
        queue.roundtrip(&mut outputs)?;
        if outputs.get(&id).is_some_and(|output| output.is_ready) {
            description.get_information(&handle, id);
            queue.roundtrip(&mut outputs)?;
        }
    }
    Ok(outputs.0.into_iter().map(HdrScreen::from).collect())
}

impl From<Output> for HdrScreen {
    fn from(output: Output) -> Self {
        let white = output.white.filter(|white| *white > 0);
        let white = white.unwrap_or(USUAL_WHITE);
        let is_known = |peak: &u32| (white..UNKNOWN_PEAK).contains(peak);
        Self {
            size: output.size,
            is_on: output.has_hdr,
            white,
            peak: output.peak.filter(is_known),
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Outputs {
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

impl Dispatch<WlOutput, ()> for Outputs {
    fn event(
        outputs: &mut Self,
        output: &WlOutput,
        event: wl_output::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Mode {
            flags: WEnum::Value(flags),
            width,
            height,
            ..
        } = event
            && flags.contains(wl_output::Mode::Current)
            && let Some(output) = outputs.get(&output.id())
        {
            output.size = [width, height].map(|side| side.max(0) as u32);
        }
    }
}

impl Dispatch<WpImageDescriptionV1, ObjectId> for Outputs {
    fn event(
        outputs: &mut Self,
        _: &WpImageDescriptionV1,
        event: wp_image_description_v1::Event,
        id: &ObjectId,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Some(output) = outputs.get(id) {
            // Otherwise the screen was disconnected.
            output.is_ready = matches!(event, wp_image_description_v1::Event::Ready { .. });
        }
    }
}

impl Dispatch<WpImageDescriptionInfoV1, ObjectId> for Outputs {
    fn event(
        outputs: &mut Self,
        _: &WpImageDescriptionInfoV1,
        event: wp_image_description_info_v1::Event,
        id: &ObjectId,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use wp_image_description_info_v1::Event;

        let Some(output) = outputs.get(id) else {
            return;
        };
        match event {
            Event::TfNamed { tf } => {
                let hdr = [TransferFunction::St2084Pq, TransferFunction::Hlg];
                output.has_hdr = hdr.iter().any(|hdr| tf == WEnum::Value(*hdr));
            }
            Event::Luminances { reference_lum, .. } => output.white = Some(reference_lum),
            Event::TargetLuminance { max_lum, .. } => output.peak = Some(max_lum),
            _ => {}
        }
    }
}

delegate_noop!(Outputs: ignore WpColorManagerV1);
delegate_noop!(Outputs: ignore WpColorManagementOutputV1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unknown_peaks_are_not_used() {
        let screen = |white, peak| {
            HdrScreen::from(Output {
                id: ObjectId::null(),
                size: [1, 1],
                is_ready: true,
                has_hdr: true,
                white,
                peak,
            })
        };
        // As GNOME says it.
        let gnome = screen(Some(203), Some(10_000));
        assert_eq!((gnome.white, gnome.peak), (203, None));
        let known = screen(Some(300), Some(900));
        assert_eq!((known.white, known.peak), (300, Some(900)));
        assert_eq!(screen(None, Some(100)).peak, None);
    }
}

//! The keys, dials, rings, and strips of tablets.

use std::collections::BTreeSet;

use wayland_client::backend::ObjectId;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum, event_created_child};
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_pad_dial_v2::{
    self, ZwpTabletPadDialV2,
};
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_pad_group_v2::{
    self, ZwpTabletPadGroupV2,
};
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_pad_ring_v2::{
    self, ZwpTabletPadRingV2,
};
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_pad_strip_v2::{
    self, ZwpTabletPadStripV2,
};
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_pad_v2::{
    self, ButtonState, ZwpTabletPadV2,
};

use super::{State, lock};
use crate::pad::Turning;
use crate::{DialKind, Pad, PadAction, PadEvent, PenWindow};

/// A turn by one step.
const DIAL_STEP: f32 = 120.0;
const STRIP_LENGTH: f32 = 65535.0;

/// The keys and dials of a tablet, as the desktop describes them.
#[derive(Default)]
pub(super) struct PadState {
    /// Only known after a window got the keyboard.
    tablet: Option<String>,
    window: Option<PenWindow>,
    groups: Vec<Group>,
    dials: Vec<Dial>,
    held: BTreeSet<u32>,
}

struct Group {
    proxy: ZwpTabletPadGroupV2,
    keys: Vec<u32>,
}

struct Dial {
    proxy: DialProxy,
    turning: Turning,
}

enum DialProxy {
    Dial(ZwpTabletPadDialV2),
    Ring(ZwpTabletPadRingV2),
    Strip(ZwpTabletPadStripV2),
}

impl DialProxy {
    fn id(&self) -> ObjectId {
        match self {
            Self::Dial(proxy) => proxy.id(),
            Self::Ring(proxy) => proxy.id(),
            Self::Strip(proxy) => proxy.id(),
        }
    }

    fn kind(&self) -> DialKind {
        match self {
            Self::Dial(_) => DialKind::Dial,
            Self::Ring(_) => DialKind::Ring,
            Self::Strip(_) => DialKind::Strip,
        }
    }

    fn destroy(&self) {
        match self {
            Self::Dial(proxy) => proxy.destroy(),
            Self::Ring(proxy) => proxy.destroy(),
            Self::Strip(proxy) => proxy.destroy(),
        }
    }
}

impl PadState {
    fn event(&self, action: PadAction) -> Option<PadEvent> {
        Some(PadEvent {
            window: self.window?,
            tablet: self.tablet.clone()?,
            action,
        })
    }

    /// The window lost the tablet. Nothing is held any more.
    fn leave(&mut self) -> Vec<PadEvent> {
        let held = std::mem::take(&mut self.held);
        let release = |key| self.event(PadAction::Released(key));
        let events = held.into_iter().filter_map(release).collect();
        self.window = None;
        events
    }

    fn destroy(&self) {
        for dial in &self.dials {
            dial.proxy.destroy();
        }
        for group in &self.groups {
            group.proxy.destroy();
        }
    }

    fn describe(&self) -> Option<Pad> {
        let keys: BTreeSet<u32> = self.groups.iter().flat_map(|g| g.keys.clone()).collect();
        let pad = Pad {
            tablet: self.tablet.clone()?,
            keys: keys.into_iter().collect(),
            dials: self.dials.iter().map(|dial| dial.proxy.kind()).collect(),
        };
        (!pad.keys.is_empty() || !pad.dials.is_empty()).then_some(pad)
    }
}

impl State {
    /// Tell the app which keys and dials there are.
    fn share_pads(&self) {
        let mut pads: Vec<Pad> = self.pads.values().filter_map(PadState::describe).collect();
        pads.sort_by(|a, b| a.tablet.cmp(&b.tablet));
        let mut shared = lock(&self.shared);
        if shared.pads != pads {
            shared.pads = pads;
            drop(shared);
            (self.wake)(PenWindow::Main);
        }
    }

    fn send_pad_events(&self, events: impl IntoIterator<Item = PadEvent>) {
        for event in events {
            let window = event.window;
            lock(&self.shared).pad_events.push(event);
            (self.wake)(window);
        }
    }

    fn focus_pad(&mut self, id: &ObjectId, tablet: &ObjectId, surface: &WlSurface) {
        let window = self.window(surface);
        let name = self.tablets.get(tablet).cloned().unwrap_or_default();
        let Some(pad) = self.pads.get_mut(id) else {
            return;
        };
        let events = pad.leave();
        pad.window = window;
        pad.tablet = Some(name);
        self.send_pad_events(events);
        self.share_pads();
    }

    fn add_dial(&mut self, group: &ObjectId, proxy: DialProxy) {
        let has_group = |pad: &&mut PadState| pad.groups.iter().any(|g| g.proxy.id() == *group);
        if let Some(pad) = self.pads.values_mut().find(has_group) {
            pad.dials.push(Dial {
                proxy,
                turning: Turning::default(),
            });
        }
    }

    fn turning(&mut self, id: &ObjectId) -> Option<&mut Turning> {
        let mut dials = self.pads.values_mut().flat_map(|pad| &mut pad.dials);
        let dial = dials.find(|dial| dial.proxy.id() == *id)?;
        Some(&mut dial.turning)
    }

    /// Pass on how far a dial was turned.
    fn finish_turning(&mut self, id: &ObjectId) {
        let mut event = None;
        for pad in self.pads.values_mut() {
            let Some(index) = pad.dials.iter().position(|dial| dial.proxy.id() == *id) else {
                continue;
            };
            let dial = &mut pad.dials[index];
            let steps = dial.turning.finish(dial.proxy.kind());
            if steps != 0.0 {
                let dial = index as u32;
                event = pad.event(PadAction::Turned { dial, steps });
            }
        }
        self.send_pad_events(event);
    }
}

impl Dispatch<ZwpTabletPadV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &ZwpTabletPadV2,
        event: zwp_tablet_pad_v2::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_tablet_pad_v2::Event;
        let id = proxy.id();
        let pad = state.pads.entry(id.clone()).or_default();
        match event {
            Event::Group { pad_group } => pad.groups.push(Group {
                proxy: pad_group,
                keys: Vec::new(),
            }),
            Event::Done => {
                let keys: usize = pad.groups.iter().map(|group| group.keys.len()).sum();
                tracing::info!(keys, dials = pad.dials.len(), "Found the keys of a tablet");
            }
            Event::Enter {
                tablet, surface, ..
            } => state.focus_pad(&id, &tablet.id(), &surface),
            Event::Leave { .. } => {
                let events = pad.leave();
                state.send_pad_events(events);
            }
            Event::Button {
                button,
                state: key_state,
                ..
            } => {
                let action = if key_state == WEnum::Value(ButtonState::Pressed) {
                    pad.held
                        .insert(button)
                        .then_some(PadAction::Pressed(button))
                } else {
                    pad.held
                        .remove(&button)
                        .then_some(PadAction::Released(button))
                };
                let event = action.and_then(|action| pad.event(action));
                state.send_pad_events(event);
            }
            Event::Removed => {
                let events = pad.leave();
                pad.destroy();
                state.pads.remove(&id);
                proxy.destroy();
                state.send_pad_events(events);
                state.share_pads();
            }
            _ => {}
        }
    }

    event_created_child!(State, ZwpTabletPadV2, [
        zwp_tablet_pad_v2::EVT_GROUP_OPCODE => (ZwpTabletPadGroupV2, ()),
    ]);
}

impl Dispatch<ZwpTabletPadGroupV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &ZwpTabletPadGroupV2,
        event: zwp_tablet_pad_group_v2::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_tablet_pad_group_v2::Event;
        let id = proxy.id();
        match event {
            Event::Buttons { buttons } => {
                let mut groups = state.pads.values_mut().flat_map(|pad| &mut pad.groups);
                if let Some(group) = groups.find(|group| group.proxy.id() == id) {
                    let (numbers, _) = buttons.as_chunks::<4>();
                    group.keys = numbers.iter().copied().map(u32::from_ne_bytes).collect();
                    // Changes if the desktop starts to use a key itself.
                    state.share_pads();
                }
            }
            Event::Ring { ring } => state.add_dial(&id, DialProxy::Ring(ring)),
            Event::Strip { strip } => state.add_dial(&id, DialProxy::Strip(strip)),
            Event::Dial { dial } => state.add_dial(&id, DialProxy::Dial(dial)),
            // Actions are the same in all modes.
            _ => {}
        }
    }

    event_created_child!(State, ZwpTabletPadGroupV2, [
        zwp_tablet_pad_group_v2::EVT_RING_OPCODE => (ZwpTabletPadRingV2, ()),
        zwp_tablet_pad_group_v2::EVT_STRIP_OPCODE => (ZwpTabletPadStripV2, ()),
        zwp_tablet_pad_group_v2::EVT_DIAL_OPCODE => (ZwpTabletPadDialV2, ()),
    ]);
}

impl Dispatch<ZwpTabletPadDialV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &ZwpTabletPadDialV2,
        event: zwp_tablet_pad_dial_v2::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_tablet_pad_dial_v2::Event;
        match event {
            Event::Delta { value120 } => {
                if let Some(turning) = state.turning(&proxy.id()) {
                    turning.turned += value120 as f32 / DIAL_STEP;
                }
            }
            Event::Frame { .. } => state.finish_turning(&proxy.id()),
            _ => {}
        }
    }
}

impl Dispatch<ZwpTabletPadRingV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &ZwpTabletPadRingV2,
        event: zwp_tablet_pad_ring_v2::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_tablet_pad_ring_v2::Event;
        let id = proxy.id();
        let Some(turning) = state.turning(&id) else {
            return;
        };
        match event {
            Event::Angle { degrees } => turning.next = Some(degrees as f32),
            Event::Stop => turning.is_released = true,
            Event::Frame { .. } => state.finish_turning(&id),
            _ => {}
        }
    }
}

impl Dispatch<ZwpTabletPadStripV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &ZwpTabletPadStripV2,
        event: zwp_tablet_pad_strip_v2::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_tablet_pad_strip_v2::Event;
        let id = proxy.id();
        let Some(turning) = state.turning(&id) else {
            return;
        };
        match event {
            Event::Position { position } => turning.next = Some(position as f32 / STRIP_LENGTH),
            Event::Stop => turning.is_released = true,
            Event::Frame { .. } => state.finish_turning(&id),
            _ => {}
        }
    }
}

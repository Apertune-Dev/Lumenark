//! Tells fingers on a touch screen from pens, and ignores the palm while a pen is used.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use eframe::egui::{
    Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase, ViewportId,
};

use crate::pen::NO_PRESSURE;

/// Touches are still ignored for this time after the pen left.
const TIME_AFTER_PEN: Duration = Duration::from_millis(300);

type FingerId = (ViewportId, TouchDeviceId, TouchId);

/// Follows all touches from frame to frame.
#[derive(Default)]
pub(crate) struct Fingers {
    down: BTreeMap<FingerId, Finger>,
    /// When a pen was noticed last.
    pen_at: Option<Instant>,
}

struct Finger {
    position: Pos2,
    /// Whether it also moves the pointer, like a mouse with a pressed button.
    is_pointer: bool,
    is_ignored: bool,
    is_lifted: bool,
}

impl Fingers {
    /// Whether a pen is used, or was a moment ago.
    fn is_pen_near(&self, now: Instant) -> bool {
        self.pen_at
            .is_some_and(|at| now.saturating_duration_since(at) < TIME_AFTER_PEN)
    }

    /// Remove what the palm did from the input of a window. Returns whether fingers are used there,
    /// also if the last one was lifted just now.
    ///
    /// `is_pen_near` tells about pens that are no touches. On Windows, pens are touches with a force.
    pub fn filter(
        &mut self,
        window: ViewportId,
        is_pen_near: bool,
        now: Instant,
        events: &mut Vec<Event>,
    ) -> bool {
        if is_pen_near {
            self.pen_at = Some(now);
        }
        let mut is_used = self.is_any_down(window);
        let mut kept = Vec::with_capacity(events.len());
        // The same as a mouse follows the touch that it belongs to.
        let mut previous: Option<FingerId> = None;
        for event in events.drain(..) {
            if let Event::Touch {
                device_id,
                id,
                phase,
                pos,
                force,
            } = &event
            {
                let key = (window, *device_id, *id);
                let is_pen = force.is_some_and(|force| force != NO_PRESSURE);
                if is_pen {
                    self.pen_at = Some(now);
                }
                if *phase == TouchPhase::Start && !is_pen {
                    let finger = Finger {
                        position: *pos,
                        is_pointer: false,
                        is_ignored: self.is_pen_near(now),
                        is_lifted: false,
                    };
                    self.down.insert(key, finger);
                }
                previous = None;
                if let Some(finger) = self.down.get_mut(&key) {
                    finger.position = *pos;
                    finger.is_lifted = matches!(phase, TouchPhase::End | TouchPhase::Cancel);
                    previous = Some(key);
                    if finger.is_ignored {
                        continue;
                    }
                    is_used = true;
                }
                kept.push(event);
                continue;
            }
            if let Some(finger) = previous.and_then(|key| self.down.get_mut(&key)) {
                let is_same = match &event {
                    Event::PointerMoved(pos) => *pos == finger.position,
                    Event::PointerButton { pressed, .. } => {
                        finger.is_pointer = *pressed;
                        true
                    }
                    Event::PointerGone => finger.is_lifted,
                    _ => false,
                };
                if is_same && finger.is_ignored {
                    continue;
                }
            }
            kept.push(event);
        }
        self.down.retain(|_, finger| !finger.is_lifted);
        *events = kept;
        let is_pen_near = self.is_pen_near(now);
        if is_pen_near {
            self.let_go(window, events);
        }
        is_used && !is_pen_near
    }

    fn is_any_down(&self, window: ViewportId) -> bool {
        let mut fingers = self.down.iter();
        fingers.any(|((at, ..), finger)| *at == window && !finger.is_ignored)
    }

    /// The pen came while fingers were down. End what they do.
    fn let_go(&mut self, window: ViewportId, events: &mut Vec<Event>) {
        for ((at, device_id, id), finger) in &mut self.down {
            if *at != window || std::mem::replace(&mut finger.is_ignored, true) {
                continue;
            }
            let pos = finger.position;
            events.push(Event::Touch {
                device_id: *device_id,
                id: *id,
                phase: TouchPhase::Cancel,
                pos,
                force: None,
            });
            if finger.is_pointer {
                events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    const WINDOW: ViewportId = ViewportId::ROOT;

    /// What `egui` gets for the first touch: the touch, and the same as a mouse.
    fn touch(phase: TouchPhase, x: f32, force: Option<f32>) -> Vec<Event> {
        let pos = pos2(x, 0.0);
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut events = vec![Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force,
        }];
        events.extend(match phase {
            TouchPhase::Start => vec![Event::PointerMoved(pos), button(true)],
            TouchPhase::Move => vec![Event::PointerMoved(pos)],
            TouchPhase::End => vec![button(false), Event::PointerGone],
            TouchPhase::Cancel => vec![Event::PointerGone],
        });
        events
    }

    #[test]
    fn test_fingers_are_noticed_until_they_are_lifted() {
        let mut fingers = Fingers::default();
        let now = Instant::now();
        for phase in [TouchPhase::Start, TouchPhase::Move, TouchPhase::End] {
            let mut events = touch(phase, 5.0, None);
            assert!(fingers.filter(WINDOW, false, now, &mut events));
            assert_eq!(events, touch(phase, 5.0, None));
            assert!(!fingers.filter(ViewportId::from_hash_of("b"), false, now, &mut vec![]));
        }
        assert!(!fingers.filter(WINDOW, false, now, &mut vec![]));
        // A pen on Windows, and a mouse.
        let mut events = touch(TouchPhase::Start, 5.0, Some(0.2));
        events.push(Event::PointerMoved(pos2(9.0, 0.0)));
        let expected = events.clone();
        assert!(!fingers.filter(WINDOW, false, now, &mut events));
        assert_eq!(events, expected);
    }

    #[test]
    fn test_the_palm_does_nothing() {
        let mut fingers = Fingers::default();
        let start = Instant::now();
        fingers.filter(WINDOW, true, start, &mut vec![]);
        let soon = start + Duration::from_millis(200);
        let later = start + Duration::from_secs(1);
        let mut events = touch(TouchPhase::Start, 5.0, None);
        let mouse = Event::PointerMoved(pos2(9.0, 0.0));
        events.push(mouse.clone());
        assert!(!fingers.filter(WINDOW, false, soon, &mut events));
        assert_eq!(events, [mouse]);
        // It stays the palm, however long it is there.
        for phase in [TouchPhase::Move, TouchPhase::End] {
            let mut events = touch(phase, 6.0, None);
            assert!(!fingers.filter(WINDOW, false, later, &mut events));
            assert_eq!(events, []);
        }
        let mut events = touch(TouchPhase::Start, 5.0, None);
        assert!(fingers.filter(WINDOW, false, later, &mut events));
        assert_eq!(events.len(), 3);
    }

    #[test]
    fn test_a_pen_ends_what_fingers_do() {
        let mut fingers = Fingers::default();
        let now = Instant::now();
        fingers.filter(WINDOW, false, now, &mut touch(TouchPhase::Start, 5.0, None));
        let mut events = Vec::new();
        assert!(!fingers.filter(WINDOW, true, now, &mut events));
        let is_release =
            |event: &Event| matches!(event, Event::PointerButton { pressed: false, .. });
        assert!(events.len() == 2 && is_release(&events[1]), "{events:?}");
        // Only once.
        let mut events = touch(TouchPhase::Move, 6.0, None);
        fingers.filter(WINDOW, true, now, &mut events);
        assert_eq!(events, []);
    }
}

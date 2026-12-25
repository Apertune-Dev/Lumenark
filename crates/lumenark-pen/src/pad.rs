//! What the keys and dials of tablets do, apart from the system that reports them.

use crate::PenWindow;

/// Something that turns or slides, next to the keys of a tablet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialKind {
    /// A wheel with steps.
    Dial,
    /// A ring for a finger.
    Ring,
    /// A straight strip for a finger.
    Strip,
}

/// The keys and dials of a tablet, or of a remote that belongs to one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pad {
    /// The name of the tablet.
    pub tablet: String,
    /// The numbers of the keys that the desktop does not use itself, starting at 0.
    pub keys: Vec<u32>,
    pub dials: Vec<DialKind>,
}

/// Something that the user did with a key or a dial.
#[derive(Debug, Clone, PartialEq)]
pub struct PadEvent {
    /// The window that has the keyboard.
    pub window: PenWindow,
    /// The name of the tablet.
    pub tablet: String,
    pub action: PadAction,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PadAction {
    /// The number of a key.
    Pressed(u32),
    /// Also sent if the window lost the tablet.
    Released(u32),
    /// Clockwise or up is positive. Rings and strips can turn by a part of a step.
    Turned {
        /// The index in [`Pad::dials`].
        dial: u32,
        steps: f32,
    },
}

/// How far a finger has to go on a ring for one step, in degrees.
#[cfg(target_os = "linux")]
const RING_STEP: f32 = 15.0;
/// How many steps a strip has.
#[cfg(target_os = "linux")]
const STRIP_STEPS: f32 = 16.0;

/// Collects changes of a dial until the desktop says that they are complete.
#[cfg(target_os = "linux")]
#[derive(Debug, Default)]
pub(crate) struct Turning {
    /// Where the finger was: in degrees on a ring, and as a part of a strip.
    last: Option<f32>,
    pub next: Option<f32>,
    /// The finger was lifted.
    pub is_released: bool,
    /// Steps of a wheel.
    pub turned: f32,
}

#[cfg(target_os = "linux")]
impl Turning {
    /// The changes are complete. Returns the number of steps.
    pub fn finish(&mut self, kind: DialKind) -> f32 {
        let next = self.next.take();
        let moved = self.last.zip(next).map_or(0.0, |(last, next)| next - last);
        self.last = next.or(self.last);
        if std::mem::take(&mut self.is_released) {
            // The next finger can start anywhere.
            self.last = None;
        }
        match kind {
            DialKind::Dial => std::mem::take(&mut self.turned),
            // The short way over the top.
            DialKind::Ring => ((moved + 180.0).rem_euclid(360.0) - 180.0) / RING_STEP,
            // The top is 0.
            DialKind::Strip => -moved * STRIP_STEPS,
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn slide(turning: &mut Turning, kind: DialKind, to: f32) -> f32 {
        turning.next = Some(to);
        turning.finish(kind)
    }

    #[test]
    fn test_rings_turn_over_the_top() {
        let mut ring = Turning::default();
        let kind = DialKind::Ring;
        assert_eq!(slide(&mut ring, kind, 345.0), 0.0, "only touched");
        assert_eq!(slide(&mut ring, kind, 15.0), 2.0);
        assert_eq!(slide(&mut ring, kind, 352.5), -1.5);
        ring.is_released = true;
        assert_eq!(ring.finish(kind), 0.0);
        assert_eq!(slide(&mut ring, kind, 90.0), 0.0, "another finger");
    }

    #[test]
    fn test_up_is_more() {
        let mut strip = Turning::default();
        slide(&mut strip, DialKind::Strip, 0.5);
        assert_eq!(slide(&mut strip, DialKind::Strip, 0.25), 4.0);
        let mut dial = Turning {
            turned: -2.0,
            ..Turning::default()
        };
        assert_eq!(dial.finish(DialKind::Dial), -2.0);
        assert_eq!(dial.finish(DialKind::Dial), 0.0);
    }
}

# Design: Switches Instead of Check Boxes

- `toggle.rs` has the widget. `ui.toggle(&mut value, text)` replaces `ui.checkbox` with the same arguments, so nothing
  else changes
- The height is the same as before, so layouts stay as they are, also with the compact density
- Colors come from the theme: the accent with its text color if it is on, and an outline if it is off. The place of the knob
  differs too, so nobody has to rely on colors
- The knob is in the middle if several photos have different values
- The knob moves for a moment, with the animation time of `egui`
- Screen readers still announce a check box, because `egui` has no role for switches
- Clippy refuses `egui::Ui::checkbox`, so that new code uses switches as well

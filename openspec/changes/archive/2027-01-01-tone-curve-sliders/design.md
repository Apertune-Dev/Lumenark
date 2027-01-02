# Design: Sliders for the Tone Curve

- **Every curve has its own regions.** The spec asks for points and regions in the RGB and in the channel modes. So they are saved in
  `ToneCurve`, and the sliders belong to the channel that is chosen above the curve. Lightroom Classic only has them for RGB
- **After the points.** The sliders bend the curve that the points make. A point can then be shown on the final curve,
  directly above its place on the axis, and follow the pointer. The other way round, points would lie beside the curve
  or move to the side when a slider moves. Without points, there is no difference
- **One region after the other, from dark to bright.** Each one is a smooth bump that changes the middle of its range by up to 10% of the
  whole range, and rises everywhere. Applied one after the other, they can never make a dark tone brighter than a bright one, in any
  combination. Adding them up would need much weaker sliders for the same guarantee
- **The ranges overlap,** so that there are no steps between them: shadows 0–50% (strongest at 20%), darks 10–75% (40%), lights 25–90%
  (60%), highlights 50–100% (80%)
- **Black, white, and light above white stay.** The bumps are flat at both ends, so the direction of the curve at white does not change
  (ADR-019). The sliders under Light are there for the brightest light
- **Nothing new in the renderers.** All tones are one table (ADR-014), which both renderers look up
- **Version 26 of saved edits.** The regions have a default, so older edits, presets, and templates are read as before
- **Names.** "Highlights" and "Shadows" are also names of sliders under Light. They are under the heading "Curves", as in other
  applications. They are a text of their own, because "Lights" and "Darks" are not in the existing list

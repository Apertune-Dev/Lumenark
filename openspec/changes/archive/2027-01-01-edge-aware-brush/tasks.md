# Tasks: Edge-Aware Brush

- [x] ADR-068 and edit graph version 24, with a test that existing masks stay as they are
- [x] Find the region in the unedited photo: from the start of the stroke, not over stronger changes than the setting, and not beyond the round brush
- [x] New mask shape with strokes, settings, and the region. CPU and GPU render it, compared by a test
- [x] Settings for edge strength and softness, which compute the region of finished strokes again
- [x] Choice of the brush, settings, and Alt to erase in the app, in English and German
- [x] Layer templates compute the region again in the other photo. Lens corrections move it. Copies keep it
- [x] The scenarios tried in the running app on Linux

## Notes

- "Strongly" is a setting. Its default of 0.35 stopped at all main edges in four test photos: a pagoda in front of the sky, a person,
  a table, and a rocket.
- The similarity brush stays in [additional-brushes](../2027-01-01-additional-brushes/tasks.md).

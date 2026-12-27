# Design: Camera Profiles from a Color Chart

- `color_chart.rs` in `lumenark-image` measures the patches. `find.rs` looks for the grid, first with a low tolerance for noise and
  then with higher ones. `fit.rs` makes the profile
- The matrix is fitted with the Levenberg-Marquardt method, with differences as they are visible. The table has 36 hues and
  9 saturations
- Finding runs in the background. Measuring and fitting take less than a second, and run after a corner was moved
- The user can start at any corner, because the colors show how the chart is turned
- `LookLibrary::add_made_profile` stores the file. It does not become the default for new photos
- The other targets of the Passport Photo 2 need no new code: "Pick gray" works on the white balance target, the 18% gray target, and
  the patches for warmer or cooler colors

## Not Included

- Profiles for two kinds of light from two photos
- Correcting light that is not even over the chart
- Finding the other targets automatically

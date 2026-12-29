# Design: Color Hints on Sliders

- **The whole bar has colors**, instead of a dot at each end. It needs no additional space in a narrow panel, and also shows what is in between, such as all hues of color grading.
- **A mark at zero** replaces the part that is filled from zero, because that would hide the colors. The number next to the slider still says how far it is from there.
- **Colors are fixed.** They show directions, and do not follow the photo. Those of the color mixer and of color grading follow the color that is chosen there.
- **Same control:** the plain sliders and these share their code, so that keyboard, double-click, and exact values work alike.
- **Other places:** layers use the same controls, so they get the hints too.

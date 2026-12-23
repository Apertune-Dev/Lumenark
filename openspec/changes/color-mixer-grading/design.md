# Design: Color Mixer and Color Grading

See ADR-023 for the decisions.

## Order

Light and curves, color mixer, vibrance and saturation, color grading. So the mixer decides the
brightness of colors in black and white photos, and grading can color them.

## Color Mixer

1. Convert to Oklab, and read the hue
2. Fade between the changes of the two nearest colors. Every hue belongs to one or two colors
3. Turn the hue, by at most 60% of the distance to the next color
4. Multiply saturation and light. The light of nearly grey pixels changes less, because their
   hue is random
5. Reduce the saturation of colors that cannot be stored. Cutting off negative values changed
   hues by up to 40 degrees

## Color Grading

1. The encoded brightness, moved by the balance, decides how much each range counts. The three
   parts always add up to 1
2. Each range adds a color that does not change the brightness. Black stays black
3. Luminance multiplies the encoded color. It is limited, so that tones do not swap

The hues of the wheels are those of Oklab, so the wheel shows the color that is added.

## Controls

The three wheels are small, to see all of them at once. Sliders below change the selected one
exactly.

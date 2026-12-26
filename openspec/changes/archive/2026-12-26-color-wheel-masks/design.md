# Design: Masks From the Color Wheel

## Which colors are selected

- The wheel is the one of color grading: the direction is the hue, and the distance from the middle the saturation. The hue comes
  from Oklab, so that blue does not turn purple in the shadow
- Saturation is relative to the lightness, as for the color range. The scale is chosen so that a color in the photo that looks
  like a place in the wheel is at this place. More saturated colors count as the edge of the wheel, so a range up to the edge has no
  upper limit
- Brightness does not matter. A brightness range with "Intersect" can limit it
- Grey is in the middle and has no reliable hue. It belongs to every range that starts in the middle, and the strength
  changes gradually around it. New ranges start at 15% saturation
- Smoothness makes the ends softer: up to 60 degrees and half of the saturation. "Feather" and "Edge smoothness" work as for the
  other ranges
- The colors are those of the unedited photo, as for the other ranges

## In the wheel

- Dragging a side keeps the other side where it is. Dragging the curves changes the saturation, and anything else turns the
  range. The middle of a narrow range stays free for turning it
- A click outside moves the range there, with the same width
- A click on a color in the photo moves the range there, and only extends the saturation if the color would not be included.
  Grey is refused with a note
- Sliders below show the same values. They round what they show, which must not change the mask

## Not in this change

- Several ranges in one wheel. Users can add another area instead
- Showing in the wheel which colors the photo has

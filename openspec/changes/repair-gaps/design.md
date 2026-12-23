# Design: Close the Gaps of Repairs

## Small Views without a Second Photo

A full copy of the photo with repairs would double the memory. Small views read only one of the
smaller sizes of the photo. So only that one is copied, and the blocks below repairs are calculated
again from the full-size photo. The result is the same as with a full copy.

## Finding Dust

- The photo is searched at about 2000 pixels, which takes about a second
- Dust takes a part of the light away. So its strength is compared with the brightness around it,
  and it has to darken all colors similarly. Colored spots and hot pixels are left out
- This replaces the first detector of the Detail tab, which compared pixels with a median at 512
  pixels. It found hundreds of spots in photos without dust. The button stays there
- It has to be about round, and its surroundings have to be calm
- What it finds are normal repairs, added as one step that can be undone. The user can delete
  single ones

## Copying

- Positions are copied as positions on the sensor. EXIF data tells how the camera was held
- Sources are chosen again, because the photos have different content. Repairs without a fitting
  source are left out, and the user is told how many
- Pasting twice changes nothing
- For photos that are not open, the result is a step in their history

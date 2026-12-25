# Design: Opening Photos Faster

## Measurements

Release build, four cores, without a graphics card. Milliseconds for decoding one photo:

| Photo | Before | After |
|---|---|---|
| Canon, 21 MP | 780 to 850 | 630 to 670 |
| Nikon, 16 MP | 640 to 760 | 550 to 600 |
| Nikon, 12 MP | 440 to 500 | 370 |

The pixels before and after are identical. The rest of opening (metadata, hash) takes 20 ms.

## Decoding

A RAW file is read three times: for hot pixels, with a white balance, and without one to recover
highlights (ADR-018, ADR-033). The last one was skipped if no pixel was nearly white, but almost
every photo has some. All three now run at the same time. A photo without highlights costs more
work than before, but not more time.

Half floats are converted in whole rows, for which processors have instructions.

## Reading in Advance

`ReadyPhotos` in `lumenark-services` decides what to read and what to forget:

- One photo at a time, only while the open photo has its preview. The one in the direction that
  the user goes comes first
- The open photo stays as well, so going back is as fast. It shares its pixels with the editor
- Photos next to the open one may need 1 GB together, which is enough for two with 60 megapixels.
  One that does not fit is not read
- They are not on the graphics card, because its memory can be small, and an error there would
  make the whole app use the CPU. Copying a photo there when it is opened is fast
- Size and modification time of the file tell whether it changed since it was read
- Edits are read from the catalog when the photo is opened, so they are never outdated

If the user opens the photo that is being read, the app waits for it instead of starting again.

## Thumbnails While Loading

They are shown after 120 ms. Photos that are ready open faster, and would flicker otherwise.
Shortcuts for editing do nothing meanwhile, since they would change a photo that is not visible.
Shortcuts for the next and previous photo work.

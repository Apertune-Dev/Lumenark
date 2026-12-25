# Design: Camera Profiles of Many Photos

## What Is Copied

`CopiedEdits` contains the adjustments and the look, which presets have as well, and the camera
profile. Copying only takes what was edited. So the standard profile is not copied, like a neutral
slider. To go back to it for many photos, choose it in the menu.

## Which Photos Fit

Exporting a photo fails if its profile does not work, so photos must never get such a profile.
`ProfileCheck` finds those that can use it:

| Profile | Photos |
|---------|--------|
| Standard, Neutral, Flat, Linear | All RAW photos |
| From the photo | RAW photos that contain a profile |
| Imported | RAW photos from the camera that the profile is for, if its file is readable |

The catalog does not know the camera of a photo. For the last two, the files are read on another
thread, without developing them. A file that cannot be read counts as one that does not fit.
Everything else that was copied is pasted into all photos.

An imported profile that the user removed from the list still fits, because photos keep using it.

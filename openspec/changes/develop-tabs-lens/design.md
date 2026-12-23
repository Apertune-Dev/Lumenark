# Design: Develop Tabs and Lens Correction

See ADR-021 for the decisions.

## Tabs

Light, Color, and Mask change the selected layer, so the layer stack stays visible above
them. Lens and Crop always change the whole photo, and hide it. The Crop tab and the crop
tool are the same state: `develop_tab()` returns `Crop` while the tool is active. Only the other
tabs are stored in the settings. Tools for masks switch to a tab for layers.

## Finding the Lens

Cameras write names differently than the database: `EF-M18-55mm f/3.5-5.6 IS STM` instead of
`Canon EF-M 18-55mm f/3.5-5.6 IS STM`. `name.rs` splits names into focal lengths, apertures, and
words. The numbers and the version (II, III, …) must be equal, and most words. If two lenses match
equally well, none is used. A wrong profile is worse than none.

Older cameras of Canon and Nikon store the lens only in their private data. Canon has the name
there, Nikon only focal lengths and apertures.

Lenses measured with a smaller sensor than that of the camera are left out, since nothing is
known about the area outside.

## Formulas

The database has formulas of Hugin (`ptlens`, `poly3`, `poly5`) and Adobe (`pa`), in units of the
sensor that was used for measuring. `Lens::add` converts them to polynomials of the
distance from the center, with 1 at the corner, and `profile` scales them to the
sensor of the photo. Values between measured focal lengths and apertures are interpolated.

A test compares the results with those of the Lensfun library for the same data.

## Rendering

The lens is corrected while sampling, in the same step as crop and rotation. `Warp::source`
gives the positions of red, green, and blue in the file, and the gain. `sample.wgsl` does the
same on the GPU. If the correction moves pixels, 4 x 4 pixels are read for each one (Catmull-Rom)
instead of 2 x 2, at full size.

The photo is resized so that no empty border is visible and as little as possible is lost.
The size in pixels stays the same.

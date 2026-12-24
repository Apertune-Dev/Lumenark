# Design: Metadata Editing

## Unknown and removed values

Every value of a photo is known, unknown, or removed. An unknown value is filled in from the photo,
from its sidecar, or from the template. A removed one must not come back from there, so the catalog
stores an empty text, and a flag for locations. Sidecars name removed values in `lumenark:Removed`,
because the photo itself, which is never changed, can still contain them.

Exports leave out EXIF values that were changed or removed, including the title that Windows
stores. The current values are written as XMP.

## Sidecars

Most photos have a description from their camera, which is no reason to create a sidecar. The
catalog marks photos that the user described (`has_own_description`), including those that got
texts from the template. They get a sidecar if writing is on.

## Photos of older versions

Versions before the XMP support did not store descriptions. The catalog marks photos whose
description was read (`is_described`). A background task reads the others once after the start, and
tries missing files again after the next start. It only fills in what is unknown, and does not
use sidecars, because the user decides when to read them again (ADR-027). It stops while the
catalog may be replaced with a backup.

## Editing

The fields are in the details of the Library. A change is stored when the user leaves the field,
for the photos that were selected while typing. Esc cancels it. If the photos have different
values, the field is empty and says so. Since there is no undo, replacing or removing the texts of
several photos needs a confirmation.

Locations are typed or pasted as maps show them, in degrees with decimals or with minutes and
seconds.

## Template

The settings contain a creator and a copyright, where `{year}` is the year in which a photo was
taken. They are added to photos without these values when importing, and on request for selected
photos.

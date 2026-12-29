# Design

## Imports

`import_folder` records a job in the same store as the app and runs it on a thread of the server, one at a time. The answer
has the ID, and `import_status` shows the progress and the IDs of the photos. When the client disconnects, the import is
interrupted and stored, and the app can continue it. If the server is killed, the lock of the job is gone and it counts as
interrupted.

The start and the end have a record each in the audit log. One record that stays open would be missed by the app, which
only looks for records after the last one that it saw. The app ignores the records of a start, because nothing changed.

## Settings of the app

`AssistantSettings` in `lumenark-services` reads a part of `settings.json`: the providers, the folder for imports, and
the texts for new photos. It is read for each call, so changes count at once. The server never writes it. A damaged file is an
error, because it could contain a choice. `AiSettings` moved from the app to the services, so both decide in the same way.

## Masks

`MaskSearch` works like `PreviewJob`: it owns a copy of the photo and its edits, checks the hash of the file, and needs no
catalog. The layer is added afterwards only if the lens correction, repairs, and rotation are still the same. Masks and
renders share one permit, because both need much memory. The box for a subject is in fractions of the photo as
`develop_export_render` shows it, because that is what an assistant sees.

## Keywords

The call is recorded before the first photo is sent. Photos are sent one after the other. It stops after three failures in a
row, or at once if the others would fail as well. A canceled call sends no more photos.

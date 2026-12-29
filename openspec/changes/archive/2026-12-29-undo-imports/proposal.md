# Proposal: Undo Imports

## Why
Undo in the Library covers everything except imports. Somebody who imports the wrong folder has to find and remove its photos by hand. An import of many photos takes long, so it must not be lost by a mistake either.

## What Changes
- Undo in the Library takes back an import, and Redo brings it back, until the application closes
- Lumenark asks before it undoes an import
- Lumenark asks before it stops an import that is running

Files are never changed or deleted. Not included: photos from watched folders and tethering, photos that got another file or a JPEG by the import, and undo after the application was closed.

# Proposal: Looks and Plugins in Backups

## Why

- Photos need imported looks, camera profiles, and plugins to look the same. Backups did not
  contain them, so photos looked different after restoring on another computer
- Nothing told the user. The files could be gone by the time somebody noticed

## What Changes

- Backups contain all imported looks, camera profiles, and plugins, and which plugins are off
- Restoring adds those that are missing. Nothing that is installed is replaced or removed
- After restoring, a window lists what photos use but is not on the computer, also for backups of
  older versions
- Importing a look or installing a plugin counts as a change, so the app asks for a backup

## Not Included

- AI models. They are large, and can be downloaded again
- Choosing between two versions of a plugin

## Impact

- Backups become larger. A color table with 33 steps needs about 1 MB as text, and less in a
  backup
- Older versions of the app can restore the new backups, but without looks and plugins
- `lumenark-services` uses `flate2`, which `lumenark-image` uses already

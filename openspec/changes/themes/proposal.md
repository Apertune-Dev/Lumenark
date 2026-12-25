# Proposal: Themes

## Why

- The spec asks for themes that users can change, but there were only two fixed ones
- Small text is hard to read for some users and on some screens
- The gray around a photo changes how bright the photo looks. For prints, a light surround is
  closer to paper

## What Changes

- The settings have a page "Appearance" with accent color, the gray around the photo, spacing, and
  text size. Everything applies at once
- Five themes come with the app. Changed ones can be saved, updated, renamed, deleted, and
  exchanged as files
- The page shows the contrast of text, and warns before a theme with faint text is saved
- Backups contain the saved themes

## Not Included

- Choosing the colors of panels one by one. The five palettes are known to be readable
- Other fonts

## Impact

- The setting `theme` contains all values instead of a name. The old values are still read: "Dark"
  becomes "Lumenark Dark", and "Light" becomes "Nordic Light"
- Settings from this version cannot be read by older versions
- A new file `themes.json`. No change to saved edits, and no new dependencies

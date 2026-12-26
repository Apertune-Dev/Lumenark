# Proposal: Import Videos

## Why

Cameras and phones store videos next to photos. The import left them out, so users had to copy them
with another program before they could clear a memory card.

## What Changes

- Videos on cameras, phones, and memory cards, and in folders, are imported together with photos. This
  includes the folder that cameras of Sony and Panasonic have for videos
- **Include videos** in the import and in the settings turns this off
- Videos are in the library like photos, with ratings, labels, keywords, folders, and sidecars
- A double-click, **Open** in the context menu or the details, or the key for opening plays a video in the
  default program for its format

## Not Included

- Pictures of videos, playing them in the app, and editing or exporting them
- Videos from watched folders and tethered sessions

## Impact

- New dependency `open` (ADR-041)
- Older versions cannot read a catalog that contains videos

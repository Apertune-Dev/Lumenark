# ADR-032: Camera Profiles before and Looks after All Edits

**Status:** Accepted
**Date:** 2026-12

## Context
Photographers want to start with the colors of their camera, and to give photos a style, such as film or black
and white. Both exist as files that other applications can read: camera profiles of the DNG format (`.dcp`) and
color tables (`.cube`).

## Decision
A camera profile consists of two parts, as the DNG specification describes. Its matrix and hue table come before
all edits, and its look table and curve come after them, where the curve of the decoder (ADR-018) was. The
renderer applies them, not the decoder: the colors of the decoder depend on those of the camera only by a matrix,
which is reversed first.

A look comes after everything else, also after that curve, so that it changes RAW photos and JPEGs in the same
way. Built-in looks are ordinary adjustments, whose values are saved with the photo. Color tables work on
encoded sRGB, which most of them are made for.

Imported files are copied to a folder of the user. Photos refer to them by the hash of their content.

## Alternatives Considered
- **Let `flashraw` apply profiles:** Much less code, but it cuts off highlights above white before, and the photo
  would have to be decoded again for every change
- **Turn profiles into color tables:** Only one kind of table to render, but it would lose light above white and
  precision in the shadows
- **Looks as layers:** Would allow masks and several looks, but layers are below the curve of RAW photos, so the
  same look would be too strong there
- **Save color tables with the photo:** Nothing could be missing, but every photo would need up to 3 MB
- **Names of film brands:** They are trademarks, and the looks are not measured from real films

## Consequences
- A test compares profiles with the results of `flashraw`
- If a file is missing, previews leave it out with a warning, and exports fail, as with plugins (ADR-031)
- Light above white is lost where a color table is used
- The edit graph has version 13. Older versions of the app cannot read it

# Proposal: Tethering

## Summary

Control cameras that are connected by USB: take photos, change settings, and see what the camera
sees. The photos of a session are saved in a folder of their own, imported at once, and shown large.

## Why

A watched folder needs the software of the camera manufacturer next to the app. Changing a setting
or taking a photo without leaving the app is what makes studio work fast.

## What stays

"Watch a folder…" stays next to it. It works with every camera whose software can save to a folder,
without another library, and on Windows.

## Not on Windows

There is no official libgphoto2 for Windows (ADR-030). Tethering is not part of the build for Windows,
so its button and its shortcut are missing there.

## Out of scope

- Wireless cameras
- Moving the focus, and videos
- Connecting to a camera again without asking after the cable was unplugged

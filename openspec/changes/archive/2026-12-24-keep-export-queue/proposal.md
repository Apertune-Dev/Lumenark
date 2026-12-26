# Proposal: Keep the Export Queue

## Summary

Keep photos that are not exported yet when the application closes, and ask what to do when it is
closed during an export.

## Why

The export spec requires that the queue survives a restart. So far it was lost, and closing the
application during an export hid the window while the export went on until its end.

## Out of scope

- Several exports with different settings at the same time
- Continuing an export without being asked

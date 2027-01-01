# Proposal: Eject Memory Card After Import

## Why

After importing from a memory card, users must eject it before they take it out, and had to switch to their file manager
for it. The project owner asked for this part of
[camera-card-eject-erase](https://github.com/Apertune-Dev/Lumenark/blob/c34d5ebce215199036bc8d0aaa3b4cc6b134aa305fbfee6ce1480af57d94d93a/openspec/changes/camera-card-eject-erase/proposal.md)
first.
Erasing cards stays there for later, because it cannot be undone.

## What Changes

- The import view offers to eject the memory card after the import. The choice is off at first, and is remembered
- The summary of the import says when the card can be removed, and the import report says why it was not ejected

## Out of Scope

- Erasing cards
- Ejecting cameras and phones that are connected via USB (MTP/PTP). They do not appear as a drive
- Assistants (MCP), watched folders, and tethering

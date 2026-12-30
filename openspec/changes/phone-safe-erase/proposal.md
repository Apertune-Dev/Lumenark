# Proposal: Phone-Safe Erase After Import

**Status:** requirements only. Nothing is implemented. Work starts after the proposal and the deltas are reviewed.

## Why

The merged [camera-card-eject-erase](../camera-card-eject-erase/proposal.md) proposal adds
"Erase the whole card" after import, which deletes everything on the source storage. For
cameras and memory cards this is correct — the card holds only photos. But phones connected
via USB (MTP/PTP) contain much more than photos: apps, documents, downloads, messages, and
system files. Applying the same erase-all behavior to a phone would destroy unrelated user
data.

This change amends the erase behavior for phones specifically: only the photos and videos
imported during the current job are deleted, by their object handles. Nothing else on the
phone is ever touched.

## What Changes

1. **Erase on a phone deletes only imported photos:** when the source is a phone connected
   via USB (MTP/PTP), the erase option deletes only the object handles of files imported
   during this job. The system SHALL NOT issue a delete-all or format command to a phone.
   The confirmation dialog states explicitly that only imported photos will be erased.
2. **Erase is always offered on phones:** because only imported files are deleted, there is
   no risk to other data. The "every photo was imported" guard that applies to cards and
   cameras does not restrict the phone case.
3. **Eject is not offered for phones:** like USB cameras, phones do not appear as a drive
   and have no volume to eject. The scenario is extended to name phones explicitly.
4. **Phone vs camera distinction:** the system must distinguish a phone from a camera on
   MTP/PTP (by manufacturer, device class, or storage layout) to apply the correct erase
   behavior. This decision is recorded as an open question in tasks.md.

## Out of Scope

- Everything in the merged camera-card-eject-erase proposal (eject for drive sources,
  erase-all for cards and cameras, confirmation dialogs, error reporting).
- Ejecting cameras or phones connected via USB (MTP/PTP). They do not appear as a drive.
- Formatting the card in the camera or phone itself.
- Commands for assistants (MCP). Destructive actions are not exposed through MCP (ADR-036).

## Impact

- **ADR-036** (explicit OS trash is the only post-import file move) covers files on the
  user's disk. Deleting imported files from a phone is the source side of an import and is
  already allowed by the spec ("Remove photos from the camera"). No ADR changes.
- **ADR-017** (`mtp-rs` for USB import) already supports deleting individual files by object
  handle. The phone-safe erase uses the same delete command, limited to imported handles.
- Modifies the delta specs of the merged camera-card-eject-erase change. Once both are
  archived, the specs in `openspec/specs/image-import/spec.md` reflect the combined behavior.
- New localization strings in `en.ftl` and `de.ftl` for the phone-specific confirmation
  dialog text.

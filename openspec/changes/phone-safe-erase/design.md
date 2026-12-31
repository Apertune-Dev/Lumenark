# Design: Phone-Safe Erase After Import

This design extends the merged [camera-card-eject-erase](../camera-card-eject-erase/design.md)
with phone-specific safety. Only the additions and differences are described here.

## Source Types

| Source | Appears as drive | Erase behavior | Eject offered |
|---|---|---|---|
| Memory card (drive) | Yes | Delete all files in `DCIM` (and `PRIVATE`) | Yes |
| Camera via USB (MTP/PTP) | No | Delete every object on every storage | No |
| Phone via USB (MTP/PTP) | No | Delete **only imported object handles** | No |
| Folder on disk | — | Erase not offered | — |

## Phones: Only Imported Photos Are Erased

Phones (Android, iPhone) connected via MTP/PTP contain much more than photos: apps, documents,
downloads, messages, and system files. **The erase SHALL never delete anything on a phone that
was not imported as a photo or video.** Only the files that were transferred during this import
are deleted. All other data on the phone stays untouched.

This is enforced by deleting only the specific object handles that were imported, never by
erasing a whole storage. The system SHALL NOT issue a "delete all" or "format" command to a
phone.

## Distinguishing a Phone from a Camera on MTP/PTP

The system must tell phones and cameras apart to apply the correct erase behavior. The
distinction can use:

- **Manufacturer:** Apple, Samsung, Google, etc. are phones; Canon, Nikon, Sony (cameras) are not.
- **Device class:** MTP device class or PTP device class reported by the device.
- **Storage layout:** phones typically expose storage named "Internal shared storage" or "SD card"
  without a `DCIM` root; cameras expose `DCIM`.

**Open question:** which signal (or combination) is reliable enough? Recorded in tasks.md.
Until decided, the safe default is to treat an unknown MTP/PTP device as a phone (imported-only
erase) rather than a camera (erase-all).

## Erase Availability

- **Memory cards and cameras:** erase is only offered when every photo on the card was imported
  (no skipped, failed, or left-out files). If anything was not imported, the option is disabled
  with a hint explaining why.
- **Phones:** always available, because only imported photos are deleted. The confirmation
  dialog makes clear that only the imported photos will be erased and nothing else on the phone
  will be touched.

## Confirmation Dialog

The confirmation dialog names the source, states how many files will be erased, and warns that
this cannot be undone. For phones, the dialog explicitly states that only the imported photos
will be erased and nothing else on the phone will be touched. The import does not start until
the user confirms.

## Erase Execution

The erase runs as the last step of the import job, after all files are transferred and
verified:

- **Memory card as drive:** deletes all files in `DCIM` (and `PRIVATE` for cameras that store
  videos there).
- **USB camera (MTP/PTP):** deletes every object on every storage.
- **Phone (MTP/PTP):** deletes only the object handles of the files that were imported during
  this job. No other object on the phone is touched.

## What Is Not Changed

- Eject behavior (drive sources only, not offered for MTP/PTP devices).
- Erase-all behavior for memory cards and USB cameras.
- The "every photo imported" guard for cards and cameras.
- Error reporting and import report format.
- MCP exclusion (ADR-036).

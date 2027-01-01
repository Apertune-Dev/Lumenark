# Tasks: Phone-Safe Erase After Import

Extends the merged [camera-card-eject-erase](../camera-card-eject-erase/tasks.md). Only the
phone-specific additions are listed here.

## Decisions to Make First

- [ ] Decide how the system distinguishes a phone from a camera on MTP/PTP (manufacturer,
  device class, or storage layout). Note the decision here.
- [ ] Until the distinction is decided, treat unknown MTP/PTP devices as phones (imported-only
  erase) as the safe default.

## Spec Deltas

- [ ] Add "Erase on a phone deletes only imported photos" scenario to `image-import`
- [x] "Eject not offered" names phones explicitly (done with
  [eject-memory-card](../archive/2027-01-01-eject-memory-card/proposal.md))
- [ ] Extend "Erase card not offered when photos were not imported" with the phone case
  (always available)

## Implementation

- [ ] Detect phone vs camera on MTP/PTP using the decided signal
- [ ] For phones: collect the object handles of files imported during the job
- [ ] For phones: delete only those object handles via `mtp-rs`; never issue delete-all or format
- [ ] For phones: always offer the erase choice; the confirmation dialog states that only
  imported photos will be erased and nothing else on the phone will be touched
- [ ] For cards and cameras: keep the existing "every photo imported" guard and erase-all
  behavior unchanged
- [ ] Add localization strings in `en.ftl` and `de.ftl` for the phone-specific confirmation
  dialog text

## Tests

- [ ] Erase on a phone deletes only imported photos and leaves all other data
- [ ] Erase on a phone never issues a delete-all or format command
- [ ] Erase is always offered on phones regardless of skipped or failed imports
- [ ] Erase on cards and cameras still requires every photo to be imported
- [ ] Phone vs camera detection works for the decided signal
- [ ] Unknown MTP/PTP devices default to phone-safe behavior

## Manual Checks (move to `docs/release-checklist.md` on archive)

- [ ] Test the erase with a real Android phone and a real iPhone via USB: only imported
  photos are deleted, all other data (apps, documents, photos not imported) survives
- [ ] Test with a real USB camera: erase-all still works as specified in the merged proposal

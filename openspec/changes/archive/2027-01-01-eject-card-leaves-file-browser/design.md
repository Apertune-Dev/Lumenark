# Design: An Ejected Card Leaves the File Browser

- **`Drive.Eject` of UDisks by D-Bus**, which file browsers use as well. `udisksctl` has no command for it, and the tool `eject`
  needs rights for the device. `Drive.PowerOff` would take the whole card reader away
- **Unmounting stays as it was,** with `umount` for systems without UDisks. It writes everything to the card, so the card can
  be taken out from then on, even if its reader cannot eject it. That is only in the log
- **The card is reported as not ejected if another volume of it is in use,** because removing it could damage that one. If the
  photos are on two volumes of one card, the first is therefore reported, although the card is ejected with the second. Cameras
  do not write such cards
- **Everything together takes about two minutes at most.** Ejecting runs in a thread of its own, because `zbus` only limits
  single calls
- **Two kinds of readers stay a known gap.** For card slots built into a computer, UDisks says that it can eject the card, but
  fails, also with `gio mount -e`, which ejects like GNOME Files. For some USB readers it says that it cannot, and GNOME Files
  turns off the whole reader instead. The card is unmounted and can be taken out, but stays in the file browser
- **The report names windows of the file browser.** GNOME Files keeps a card in use while it shows it. Only its own button leaves
  the card first, and other programs cannot ask for that
- **macOS and Windows stay as they are:** Finder does not list unmounted volumes, and Windows already ejects the medium

Reproduced in a virtual machine with a removable USB drive, with the volume monitor that GNOME Files uses. Disk images with loop
devices, which the first version was tried with, cannot show this, because they have no medium to eject.

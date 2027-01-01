# Design: An Ejected Card Leaves the File Browser

- **`Drive.Eject` of UDisks by D-Bus**, which file browsers use as well. `udisksctl` has no command for it, and the tool `eject`
  needs rights for the device. `Drive.PowerOff` would take the whole card reader away
- **Unmounting stays as it was,** with `umount` for systems without UDisks. It writes everything to the card, so the card can
  be taken out from then on. If ejecting fails after it, for example because the reader cannot do it or another volume of the same
  card is in use, the log says so and the import does not report a problem
- **Both together take two minutes at most,** as before
- **macOS and Windows stay as they are:** Finder does not list unmounted volumes, and Windows already ejects the medium

Reproduced in a virtual machine with a removable USB drive, with the volume monitor that GNOME Files uses. Disk images with loop
devices, which the first version was tried with, cannot show this, because they have no medium to eject.

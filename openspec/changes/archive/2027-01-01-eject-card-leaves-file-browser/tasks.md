# Tasks

- [x] 1. Reproduce it: after unmounting, `gio mount -l` still lists the volume of the card
- [x] 2. Eject the medium after unmounting, with tests that simulate UDisks
- [x] 3. Try it in the virtual machine: the card is gone, the next card in the same reader is listed and can be ejected, a card in
  use is reported and stays mounted, and without UDisks the card is still unmounted
- [x] 4. Spec, dependencies, and roadmap

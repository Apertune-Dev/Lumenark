# Proposal: An Ejected Card Leaves the File Browser

## Why
The project owner tried ejecting on Fedora with GNOME, and the card was still in the file browser after the import. Lumenark
only unmounted it. File browsers list a card until it is ejected too, as with their own button for it.

## What Changes
- On Linux, the card is also ejected after it was unmounted, so that it is gone from the file browser
- The card reader stays ready for the next card, as before
- New direct dependency: `zbus`, which was already in every build for the keychain

# Design

ADR-067 explains how files are received on Wayland.

- **Which device:** Every window has its own clipboard. GNOME tells one of them about files, others tell all.
  The first one that accepts a drag keeps it, and the others ignore it
- **Where files are dropped:** The sidebar notes the places of its rows in each frame, and a drop is compared
  with them. On Wayland, the position comes with the files. Other systems do not report it, but the pointer
  usually moves right after the drop. The app waits up to 0.2 seconds for that, and otherwise suggests the
  selected folder as before
- **Folders that accept nothing** (smart folders, and shared projects without the right to change them) are not a
  place of their own, so the selected folder is suggested. The import view shows it before anything starts

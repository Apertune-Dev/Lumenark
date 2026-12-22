# Design: Rename to Lumenark

- **Copy instead of move.** The old catalog stays as a backup, and going back to
  an older version keeps working.
- **`VACUUM INTO` instead of a file copy.** It gives a complete database even if
  SQLite left a journal behind. The copy gets its final name only when complete.
- **Logo.** An L that curves like the hull of an ark around a light. White and
  grey parts stand for layers, orange is the accent color of the default theme.

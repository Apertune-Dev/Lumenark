# ADR-059: Read the Catalog While Something Is Written

**Status:** Accepted
**Date:** 2026-12

## Context
The window reads the catalog with its own connection, and an import, a sync, or an assistant writes with another one. By default,
nobody can read an SQLite database while a change is written to the disk. Each photo of an import is several changes, so the
window waited again and again, and an import of 11,000 photos on a slow disk ended with "database is locked".

## Decision
1. **Catalogs use the write-ahead log of SQLite** (`journal_mode=WAL`). Opening a catalog turns it on, and the catalog keeps it
2. **A catalog works without it**, as before, if its drive does not support it
3. **Every change still reaches the disk before it counts as done** (`synchronous=FULL`), because an import may delete the photo on the
   card after it
4. **Backups are single files without a log.** A damaged catalog is moved together with its log

## Rationale
Reading never waits for writing. During an import, the longest wait to read was 0.6 seconds before and 0.2 milliseconds after, and the
import took half as long, because each change is written once instead of twice.

## Alternatives Considered
- **Wait longer:** The window freezes for longer instead of showing an error
- **Import many photos in one change:** Fewer waits, but a crash loses more, and photos on a card could only be deleted much later
- **Read everything on other threads:** Still slow, and a large change of the app. Only the whole library is read this way
  during an import, because this takes long by itself

## Consequences
- While the app is open, there are two more files next to the catalog, with `-wal` and `-shm` at the end of the name. Whoever copies an
  open catalog by hand needs both the catalog and the `-wal` file. The backups of the app are complete
- The date of the catalog file says little about the last change. `last_change` in `lumenark-catalog` also looks at the log
- Two changes at the same time still wait for each other
- Older versions of the app can open such a catalog

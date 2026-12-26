# ADR-011: Application Layer in `lumenark-services`

**Status:** Accepted
**Date:** 2026-12
**Amends:** ADR-001

## Context
The architecture shows an application layer shared by all frontends, but no crate
was assigned to it. `lumenark-core` cannot hold it because core must have no I/O.
In M1 the import, edit, and export logic therefore ended up in `lumenark-app`,
where the CLI and MCP server could not reuse it.

## Decision
Add `lumenark-services`. It combines the catalog, image, and later capability
crates into complete workflows. Frontends call it and contain only presentation.
`lumenark-import` and `lumenark-export` remain planned as capability crates that
services build on.

## Rationale
- **One behavior:** Safety checks such as protecting originals apply everywhere
- **Testability:** Whole workflows are tested without a window
- **Core stays pure:** No I/O dependencies move into `lumenark-core`

## Alternatives Considered
- **Put it in `lumenark-core`:** Rejected, violates the no-I/O rule of ADR-001
- **Keep it in `lumenark-app`:** Rejected, each frontend would reimplement it
- **One crate per service:** Rejected for now, too much overhead at this size

## Consequences
- Adding a workflow touches services and a frontend
- `lumenark-services` must never depend on a UI crate
- Operations are synchronous until background jobs are introduced (ADR-006)

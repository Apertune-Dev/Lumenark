# ADR-002: SQLite via rusqlite for Catalog

**Status:** Accepted
**Date:** 2025-01 (spec phase)

## Context
Need a local database for image metadata, edit graphs, collections, and
settings. Must be cross-platform, zero-configuration, and handle millions
of rows.

## Decision
Use SQLite via `rusqlite` with the `bundled` feature (compiles SQLite from
source, no system dependency).

## Rationale
- **Single file:** Catalog is one `.lumcat` file — easy backup, move, share
- **Zero config:** No database server to install or configure
- **Battle-tested:** Lightroom, Photoshop, and countless apps use SQLite
- **SQL queries:** Smart collections are saved SQL queries
- **ACID:** Edit data is safe even on crash
- **Bundled:** No system SQLite version conflicts

## Alternatives Considered
- **PostgreSQL/MySQL:** Rejected — requires server, overkill for local app
- **Redb/sled (Rust-native):** Rejected — less mature, no SQL, smaller ecosystem
- **sqlx:** Considered — async-friendly but adds complexity; rusqlite is simpler
  for M1. May revisit for async-heavy workloads.

## Consequences
- Catalog access is synchronous (acceptable — SQLite is fast for local files)
- Need to manage schema migrations manually (use `schema_version` table)
- Large BLOBs (thumbnails) should be stored as files, not in DB

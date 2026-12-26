# ADR-005: Non-Destructive Edit Graph

**Status:** Accepted, amended by ADR-027 (conflict rule for catalog vs XMP)
**Date:** 2025-01 (spec phase)

## Context
Original image files must never be modified. All edits must be reversible,
layerable, and portable.

## Decision
Store all edits as a serialized edit graph (JSON in SQLite, optional XMP
sidecar). The graph is a list of layers, each with an operation type,
parameters, optional mask, opacity, and blend mode. Rendering evaluates
the graph on-demand.

## Rationale:
- **Non-destructive guarantee:** Originals are byte-identical forever
- **Reversibility:** Any edit can be undone by removing a layer
- **Layerability:** Capture One-style layer stack as core paradigm
- **Portability:** Edit graph can be exported to XMP sidecar
- **Small storage:** Edit parameters are tiny compared to pixel data

## Alternatives Considered
- **Destructive editing:** Rejected — violates core principle
- **Pixel-level history states:** Rejected — too much storage
- **XMP-only (no database):** Rejected — too limited for catalog features

## Consequences:
- Rendering must re-evaluate the graph on every preview update
- Need efficient graph evaluation (GPU pipeline essential)
- Edit graph format must be versioned for forward compatibility
- XMP export/import needs careful mapping of Lumenark-specific operations

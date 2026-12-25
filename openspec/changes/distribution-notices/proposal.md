# Proposal: Distribution Notices

## Status

Approved by the user for both agent guidance and release remediation. Implementation is
tracked in `tasks.md`.

## Summary

Maintain a generated root `NOTICE` containing third-party license and attribution
texts, and ship it with the project `LICENSE` in every release format. Preserve
upstream NOTICE files, document redistribution obligations, and make CI verify both
notice freshness and packaged contents.

## Why

Apache-2.0 does not require every project to create a NOTICE file. Section 4(d)
applies when a distributed work includes one, while other sections separately
require license copies and retention of copyright and attribution notices.

The repository audit found no specific missing Apache-2.0 NOTICE file in the current
dependency graph. It did find that:

- `AGENTS.md` had no NOTICE or redistribution instructions.
- cargo-dist archives included only the root `LICENSE` and `README.md`, not
  third-party license or attribution texts.
- The custom macOS and RPM packages included no license texts, including the
  project's own `LICENSE`.

This change closes those guidance and packaging gaps without changing the project's
license policy or claiming that automation can replace legal review.

## What changes

- Add an OpenSpec-backed redistribution-notice workflow.
- Generate a deterministic root `NOTICE` from locked runtime dependencies for all
  supported release targets, bundled assets, standard crate files, and reviewed
  patent/font/attribution files.
- Pin the generator tooling and fail on unknown licenses, missing information,
  unsafe paths, or unreviewed canonical fallbacks instead of silently omitting them.
- Document agent and maintainer responsibilities in `AGENTS.md` and
  `docs/dependencies.md`.
- Include `LICENSE` and `NOTICE` in cargo-dist, source, SRPM source, and npm
  archives, macOS application resources, the RPM license directory, and every
  enabled installer's documented install location.
- Add generator and installer unit tests, CI freshness checks, independent
  byte-for-byte archive checks, and pinned global-installer verification.

## Out of scope

- Replacing dependencies or changing the accepted-license policy.
- Automatic downloads, model weights, or new in-app credits UI.
- A claim that generated notices alone guarantee legal compliance for every
  distribution model. Unusual license obligations and build-time code embedding
  still require human review.

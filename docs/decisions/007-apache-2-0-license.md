# ADR-007: Apache-2.0 License

**Status:** Accepted (confirmed by project owner)
**Date:** 2025-01 (spec phase)

## Context
Need an open-source license that is permissive, well-understood, and
compatible with the dependency ecosystem.

## Decision
Release under Apache License 2.0.

## Rationale:
- **Permissive:** Allows commercial use, modification, distribution
- **Patent grant:** Explicit patent protection for contributors and users
- **Compatible:** All planned dependencies are Apache-2.0 compatible
- **Enterprise-friendly:** Many companies require Apache-2.0 or MIT
- **Clear:** Well-understood, standard license text

## Alternatives Considered:
- **MIT:** Also viable, but no explicit patent grant
- **MIT OR Apache-2.0:** Dual licensing adds complexity without clear benefit
- **GPLv3:** Copyleft — would restrict dependency choices (e.g. Slint)

## Consequences:
- LGPL dependencies (LibRaw, libgphoto2) must be dynamically linked
- GPL dependencies (Slint) are excluded
- Need to include license text and attribution in distributions

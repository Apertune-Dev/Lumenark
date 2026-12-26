# Proposal: Commercial Use of User Works

## Summary

Add an explicit project-wide requirement that photographers and other users
must be able to use and sell the works they create, edit, or export with
Lumenark. Components bundled or automatically downloaded by Lumenark must not
restrict commercial use of those resulting works.

## Why

The platform spec currently governs software license compatibility and
distribution, but it does not explicitly protect the commercial usability of a
photographer's output. This is particularly important for AI model weights and
other content whose licenses can differ from the inference software.

This requirement is **not** about whether Lumenark or a third-party component
itself may be sold or redistributed commercially. Those software distribution
rights remain a separate check under the existing project policy.

## What changes

- Add a **Commercial Use of User Works** requirement to the platform spec
  through this OpenSpec change.
- Document the output-use policy and license-review expectations in
  `docs/dependencies.md`.
- Add the same rule to `AGENTS.md` so coding agents enforce it.

## Scope

The requirement covers works produced using Rust crates, C/C++ and other native
libraries, AI model weights, fonts, data assets, and other third-party
components that Lumenark bundles or automatically downloads.

It does not itself grant or require commercial redistribution rights for
Lumenark or those components. The existing Apache-2.0 compatibility, copyleft,
privacy, and hosted-provider requirements remain unchanged. Components or
hosted services that a user independently obtains and configures are outside
this distribution policy; their terms remain the user's responsibility.

No application code or new dependencies are introduced by this change.

# Design: Stabilize the Foundation

## Dependency direction

```
apertune-app ──► apertune-services ──► apertune-catalog ──► apertune-core
                         └───────────► apertune-image ────► apertune-core
```

`ImageSession` groups an image's reference, edit graph and pixels. Opening an
image returns a complete session or an error, so state from two images can never
be mixed.

## Export protection

The destination is rejected if it resolves to the session's source file or to a
path tracked in the catalog. Paths are canonicalized, which covers symlinks and
relative paths. Hard links are
not detected, nor is another cataloged original imported through a different symlink.

## Schema migrations

`schema.rs` holds an ordered list of SQL steps; step N upgrades version N to N+1.
Pending steps and the version update run in one transaction. To change the
schema, append a step and never edit an existing one.

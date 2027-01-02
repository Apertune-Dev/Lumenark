# Proposal: Generative Erase

**Status: draft.** Nobody has decided about the network yet, see [Open decision](design.md#open-decision).

## Why

Users want to remove a person, a sign, or a power line from a photo. Healing and cloning copy another part of the photo.
That works for dust and small spots, but not for an object in front of a background with a structure, because no other
part of the photo fits there. Lightroom has a tool for this.

## What Changes

1. **Erase objects:** the repair tool gets the mode **Erase**. The user paints over an object, with one or several strokes,
   and a neural network paints what it expects behind it.
2. **Non-destructive:** the result is a repair in the edits of the photo. It can be undone and deleted, and the original
   file never changes.
3. **On this computer:** no photo is sent anywhere, and no provider has to be set up.
4. **For assistants:** the MCP server gets a tool for the same.

The network should be a ready-made one whose license fits to Apache-2.0.

## Out of Scope

- Painting something new from a text description
- Extending a photo beyond its borders
- Finding objects or distracting people automatically
- Hosted providers for this feature

## Impact

- **Specs:** adds "Erasing Objects" and "Erased Objects Are Saved with the Edits" to `develop`, "Network for Erasing" to
  `ai-integration`, and "Erasing in the Repair Tool" to `ui-framework`. Changes "Copying Repairs" in `develop`, which leaves
  out erased objects, and "Repair Tool" in `ui-framework`, because they cannot be moved.
  Changes "AI Operations as Layers" in `ai-integration`, because an erased object belongs to the repairs, below all layers.
  Changes "AI Tools" in `mcp-server`.
- **Code:** a new kind of repair in `lumenark-core`, which needs a new version of the edit format. Patches in
  `lumenark-image`, a job in `lumenark-services`, the repair tool in `lumenark-app`, and a tool in `lumenark-mcp`.
- **Decision:** a new one in `docs/decisions/` for the network and for what is saved.
- **Size:** about 50 MB more for the app, if the network is part of it.
- **Dependencies:** the network, with entries in `docs/dependencies.md` and `NOTICE`. No new crate was needed so far.

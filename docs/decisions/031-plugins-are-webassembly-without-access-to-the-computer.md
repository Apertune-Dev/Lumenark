# ADR-031: Plugins Are WebAssembly without Access to the Computer

**Status:** Accepted
**Date:** 2026-12

## Context
Others should be able to add effects. Users install plugins from people they do not know, and photos are often
private. A plugin must work on all systems, and must not take the app down with it.

## Decision
A plugin is one WebAssembly file, with its description in a custom section. `wasmtime` runs it, and only the
crate `lumenark-plugin` knows it. Plugins get no functions from the app: a file with any import is refused. Memory
and time are limited, and every call starts from the beginning.

`lumenark-image` has a list of effects for the whole process, and does not know where they come from. Photos with
effects are rendered on the CPU.

## Alternatives Considered
- **Native libraries:** Faster, but they can do everything the user can, can crash the app, and need a file for
  each system
- **A scripting language (Lua, Rhai):** Easier to write, but far too slow for millions of pixels
- **Shaders (WGSL):** Fast, but a mistake can stop the graphics card for the whole system, and there would be no
  way to run them where Lumenark works without one
- **The WebAssembly component model (WIT):** Describes interfaces better, but needs more tools for authors, and
  much more code here. The interface has two functions
- **`wasmi`:** A smaller interpreter, but many times slower
- **A ZIP file with the manifest next to the code:** More to unpack and to check, without an advantage

## Consequences
- Plugins need no permissions, because there is nothing to permit. Export formats and AI providers will need
  some, in a later version of the interface (`api`)
- Photos with effects are slower to render than others, especially with a good graphics card
- `wasmtime` compiles plugins to machine code while the app runs. If the app for macOS is ever signed with the
  hardened runtime, it needs the entitlement for that (`com.apple.security.cs.allow-jit`)
- The edit graph has version 12. Older versions of the app cannot read it

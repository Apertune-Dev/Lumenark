# Unbounded Compilation of Untrusted WebAssembly Plugins

## Why
A malicious plugin can block the app or exhaust memory while it is compiled, before any runtime
limit exists. `compile()` in `crates/lumenark-plugin/src/runtime.rs` calls `Module::new` on the
calling thread when a plugin is first used. `StoreLimits` and the epoch deadline are created only
afterwards and limit execution only; epoch interruption cannot interrupt Cranelift, and wasmtime
offers no compile timeout or compiler memory cap. Callers bound the input only coarsely (64 MiB
file cap, 256 MiB per plugin in backups). ADR-031 promises that memory and time are limited and
that a plugin must not take the app down, but the limits do not cover compilation (CWE-400,
issue #403).

## What Changes
- `Plugin::new` refuses files larger than 8 MiB, so the compiler never sees unbounded input,
  on every path that reads a plugin (install, folder, backup)
- Compilation runs on a worker thread; the caller waits at most 10 seconds and then treats the
  plugin as too slow. The failure is remembered, so later uses fail at once
- The app shows the reason for an oversized file in English and German
- Tests prove that an oversized file is refused before compiling, and that a compilation past
  the deadline stops

## Impact
- Specs: `plugins`
- Code: `lumenark-plugin` (`runtime.rs`, `error.rs`), `lumenark-app` (error mapping, texts),
  `docs/plugins.md`
- Dependencies: none

# Design

## The problem
`Plugin::run` compiles the wasm of a plugin on first use, on the calling thread, via
`self.module.get_or_init(|| compile(engine, &self.wasm))`. `compile` calls `Module::new`, which
validates and translates the whole file with Cranelift. Nothing bounds this work:

- `StoreLimits` and the epoch deadline exist only after `Module::new` returns, and they limit
  execution, not compilation. Epoch interruption cannot interrupt Cranelift.
- wasmtime (51) has no compile timeout and no cap on compiler memory. `Config::max_wasm_stack`
  limits the stack of running wasm, not the compiler.
- The callers bound the input only coarsely: `lumenark-services` reads at most 64 MiB per file,
  backups allow 256 MiB per plugin. `lumenark-plugin` itself bounds nothing, so every path that
  constructs a `Plugin` (install, plugin folder, backup restore) can hand unbounded input to the
  compiler.

A crafted file can therefore block the calling thread for a long time or exhaust memory, taking
the app down, while every runtime sandbox limit is bypassed.

## The fix
Two layers of defense in `lumenark-plugin`, so that every caller is covered:

1. **Size bound in `Plugin::new`**: files larger than `MAX_WASM_SIZE` (8 MiB) are refused with
   the new error `PluginError::TooLarge`, before the manifest is read and long before anything
   is compiled. The size of the input bounds the work of the compiler structurally: function
   bodies, function count, and data segments cannot exceed the file.

2. **Deadline for compilation**: `compile_limited` runs `compile` on a worker thread and waits
   on a channel for at most `COMPILE_TIMEOUT` (10 seconds, the same limit the spec gives a run).
   On timeout it returns `PluginError::TooSlow`. Because the result goes into the `OnceLock`
   of the plugin, the failure is remembered and every later use fails at once instead of
   compiling again. `Plugin::check()` compiles at install time, so a plugin that compiles too
   slowly is refused at install, with the same message as a plugin that runs too long.

## Limits
- `MAX_WASM_SIZE = 8 MiB`. The examples in `plugins/` are a few KiB; even a plugin with an
  embedded 3D LUT (64³ colors as floats is about 3 MB) fits. 8 MiB is far beyond any real
  effect, an order of magnitude below the 64 MiB that `lumenark-services` reads, and bounds
  compiler memory to a multiple of the input rather than to the wishes of an attacker.
- `COMPILE_TIMEOUT = 10 s`, matching the 10 seconds of the spec for a run (`MAX_TICKS` × `TICK`).

## Considered alternatives
- **A separate process with OS limits** (rlimit, Job Objects): the only hard cap on compiler
  memory, but cross-platform unsafe code and a serialization format for the compiled module,
  whose deserialization wasmtime marks unsafe. Too much machinery for this crate; the size
  bound plus deadline covers the reported issue.
- **`Config::max_wasm_stack` or other wasmtime limits**: they limit execution, not compilation.
- **Lower `cranelift_opt_level`**: reduces compile time but slows every plugin at runtime.

## Residual risk
A compilation that passes the deadline keeps running on its worker thread until it finishes;
its result is dropped. Rust cannot kill a thread. The damage is bounded: one worker per plugin
and session (the failure is cached), input of at most 8 MiB, and the calling thread is never
blocked longer than the deadline. A separate process remains the stronger bound if this is ever
not enough.

## The tests
- `test_too_large` builds a file of `MAX_WASM_SIZE + 1` bytes and expects `TooLarge` from
  `Plugin::new`; without the size bound the file is read as a plugin and the test fails.
- `test_compiling_takes_too_long` calls `compile_limited` with a deadline of zero and expects
  `TooSlow`: no compilation can finish in the few nanoseconds between spawning the worker and
  waiting on the channel (creating the thread alone takes microseconds). With a generous
  deadline the same module compiles, which shows the deadline is what stops it.

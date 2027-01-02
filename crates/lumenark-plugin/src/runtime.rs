//! Compiles and runs plugins.

use std::collections::BTreeMap;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use wasmtime::{
    Config, Engine, Instance, Memory, Module, OptLevel, Store, StoreLimits, StoreLimitsBuilder,
    Trap, TypedFunc,
};

use crate::error::PluginError;
use crate::manifest::Manifest;
use crate::section::custom_section;

/// The custom section that contains the manifest.
const MANIFEST: &str = "lumenark-plugin";
/// The largest file of a plugin. Real plugins are much smaller; the bound keeps
/// the compiler from being given unbounded input, which nothing else limits.
const MAX_WASM_SIZE: usize = 8 << 20;
/// Enough for several copies of the largest part that is processed at once.
const MAX_MEMORY: usize = 1 << 30;
/// How often the running time is checked.
const TICK: Duration = Duration::from_millis(250);
/// The longest running time, in ticks. Plugins usually need less than one.
const MAX_TICKS: u64 = 40;
/// The longest time compiling a plugin may take, as long as the longest run.
/// Compiling cannot be interrupted, so it runs on a thread of its own.
const COMPILE_TIMEOUT: Duration = Duration::from_secs(10);

const ALLOCATE: &str = "lumenark_allocate";
const RUN: &str = "lumenark_run";
const MEMORY: &str = "memory";

/// The part of a photo that a plugin gets. See `EffectPart` in `lumenark-image`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    pub origin: [f32; 2],
    pub photo: [f32; 2],
}

/// An installed plugin. It is compiled when it is used first.
pub struct Plugin {
    manifest: Manifest,
    wasm: Vec<u8>,
    module: OnceLock<Result<Module, PluginError>>,
}

/// Where a plugin starts, and its arguments.
type RunFunction = TypedFunc<(u32, u32, u32, u32, u32, u32), u32>;

impl Plugin {
    /// Read the manifest of a plugin. Does not run or compile anything.
    pub fn new(wasm: Vec<u8>) -> Result<Self, PluginError> {
        if wasm.len() > MAX_WASM_SIZE {
            return Err(PluginError::TooLarge);
        }
        let manifest = custom_section(&wasm, MANIFEST).ok_or(PluginError::NotAPlugin)?;
        Ok(Self {
            manifest: Manifest::parse(manifest)?,
            wasm,
            module: OnceLock::new(),
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// The whole file.
    pub fn wasm(&self) -> &[u8] {
        &self.wasm
    }

    /// Check whether the plugin can run at all.
    pub fn check(&self) -> Result<(), PluginError> {
        // Without pixels, there is nothing to do.
        let part = Part {
            width: 0,
            height: 0,
            scale: 1.0,
            origin: [0.0; 2],
            photo: [1.0; 2],
        };
        self.run(&mut [], part, &BTreeMap::new())
    }

    /// Change pixels. They do not change if this fails.
    ///
    /// Nothing that a plugin remembers is kept, so the result only depends on the arguments.
    pub fn run(
        &self,
        pixels: &mut [[f32; 4]],
        part: Part,
        values: &BTreeMap<String, f32>,
    ) -> Result<(), PluginError> {
        self.run_limited(pixels, part, values, MAX_TICKS)
    }

    fn run_limited(
        &self,
        pixels: &mut [[f32; 4]],
        part: Part,
        values: &BTreeMap<String, f32>,
        max_ticks: u64,
    ) -> Result<(), PluginError> {
        if pixels.len() != part.width as usize * part.height as usize {
            return Err(PluginError::Stopped("wrong number of pixels".into()));
        }
        let engine = engine()?;
        let module = self
            .module
            .get_or_init(|| compile_limited(engine, &self.wasm, COMPILE_TIMEOUT));
        let module = module.as_ref().map_err(Clone::clone)?;

        let limits = StoreLimitsBuilder::new()
            .memory_size(MAX_MEMORY)
            .memories(1)
            .tables(8)
            .table_elements(100_000)
            .instances(1)
            .build();
        let mut store = Store::new(engine, limits);
        store.limiter(|limits| limits);
        store.set_epoch_deadline(max_ticks);

        let instance = Instance::new(&mut store, module, &[]).map_err(|e| stopped(&e))?;
        let missing = |name: &str| PluginError::Incomplete(format!("“{name}” is missing"));
        let memory = instance
            .get_memory(&mut store, MEMORY)
            .ok_or_else(|| missing(MEMORY))?;
        let allocate: TypedFunc<u32, u32> = instance
            .get_typed_func(&mut store, ALLOCATE)
            .map_err(|_| missing(ALLOCATE))?;
        let run: RunFunction = instance
            .get_typed_func(&mut store, RUN)
            .map_err(|_| missing(RUN))?;

        let copy = |store: &mut Store<StoreLimits>, bytes: &[u8]| {
            let size = u32::try_from(bytes.len()).map_err(|_| wrong_memory())?;
            let address = allocate.call(&mut *store, size).map_err(|e| stopped(&e))?;
            write(memory, store, address, bytes)?;
            Ok::<u32, PluginError>(address)
        };
        let ([left, top], [width, height]) = (part.origin, part.photo);
        let place = [part.scale, left, top, width, height];
        let values = self.manifest.values(values);
        let place_address = copy(&mut store, bytemuck::cast_slice(&place))?;
        let values_address = copy(&mut store, bytemuck::cast_slice(&values))?;
        let address = copy(&mut store, bytemuck::cast_slice(pixels))?;

        let arguments = (
            address,
            part.width,
            part.height,
            place_address,
            values_address,
            values.len() as u32,
        );
        let code = run.call(&mut store, arguments).map_err(|e| stopped(&e))?;
        if code != 0 {
            return Err(PluginError::Stopped(format!("code {code}")));
        }
        let start = address as usize;
        let bytes: &mut [u8] = bytemuck::cast_slice_mut(pixels);
        let result = memory.data(&store).get(start..start + bytes.len());
        bytes.copy_from_slice(result.ok_or_else(wrong_memory)?);
        Ok(())
    }
}

fn write(
    memory: Memory,
    store: &mut Store<StoreLimits>,
    address: u32,
    bytes: &[u8],
) -> Result<(), PluginError> {
    let start = address as usize;
    let place = memory.data_mut(store).get_mut(start..start + bytes.len());
    place.ok_or_else(wrong_memory)?.copy_from_slice(bytes);
    Ok(())
}

fn wrong_memory() -> PluginError {
    PluginError::Stopped("it has not enough memory".into())
}

fn stopped(error: &wasmtime::Error) -> PluginError {
    match error.downcast_ref::<Trap>() {
        Some(Trap::Interrupt) => PluginError::TooSlow,
        Some(trap) => PluginError::Stopped(trap.to_string()),
        None => PluginError::Stopped(error.to_string()),
    }
}

fn compile(engine: &Engine, wasm: &[u8]) -> Result<Module, PluginError> {
    let module = Module::new(engine, wasm).map_err(|e| PluginError::Damaged(format!("{e:#}")))?;
    let imports = module.imports().map(|import| import.name().to_string());
    let imports: Vec<_> = imports.collect();
    if imports.is_empty() {
        Ok(module)
    } else {
        Err(PluginError::Access(imports.join(", ")))
    }
}

/// Compile with a deadline. Compiling cannot be interrupted, so it runs on a
/// thread of its own, and the caller waits only up to `timeout`. A result that
/// comes too late is dropped; the caller has already stopped waiting, and the
/// error is kept by the plugin, so that later uses fail at once.
fn compile_limited(engine: &Engine, wasm: &[u8], timeout: Duration) -> Result<Module, PluginError> {
    let (send, receive) = mpsc::channel();
    let engine = engine.clone();
    let wasm = wasm.to_vec();
    std::thread::Builder::new()
        .name("plugin compiler".into())
        .spawn(move || {
            let _ = send.send(compile(&engine, &wasm));
        })
        .map_err(|e| PluginError::Stopped(format!("plugins cannot run here: {e}")))?;
    match receive.recv_timeout(timeout) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(PluginError::TooSlow),
        Err(RecvTimeoutError::Disconnected) => {
            Err(PluginError::Stopped("the compiler stopped".into()))
        }
    }
}

/// Shared by all plugins. It has a thread that counts the time.
fn engine() -> Result<&'static Engine, PluginError> {
    static ENGINE: OnceLock<Result<Engine, PluginError>> = OnceLock::new();

    let engine = ENGINE.get_or_init(|| {
        let mut config = Config::new();
        config
            .cranelift_opt_level(OptLevel::Speed)
            .epoch_interruption(true)
            // Results must not depend on the processor.
            .relaxed_simd_deterministic(true);
        let problem = |e: String| PluginError::Stopped(format!("plugins cannot run here: {e}"));
        let engine = Engine::new(&config).map_err(|e| problem(e.to_string()))?;
        let clock = engine.weak();
        std::thread::Builder::new()
            .name("plugin clock".into())
            .spawn(move || {
                while let Some(engine) = clock.upgrade() {
                    engine.increment_epoch();
                    drop(engine);
                    std::thread::sleep(TICK);
                }
            })
            .map_err(|e| problem(e.to_string()))?;
        Ok(engine)
    });
    engine.as_ref().map_err(Clone::clone)
}

/// Plugins are used on several threads.
const _: () = {
    const fn is_shareable<T: Send + Sync>() {}
    is_shareable::<Arc<Plugin>>();
};

#[cfg(test)]
mod tests {
    use super::*;

    const PART: Part = Part {
        width: 2,
        height: 1,
        scale: 0.5,
        origin: [3.0, 4.0],
        photo: [100.0, 50.0],
    };

    /// A plugin with this body for `lumenark_run`, whose arguments are `$pixels`, `$width`,
    /// `$height`, `$place`, `$values`, and `$count`.
    fn plugin(run: &str) -> Plugin {
        plugin_with("", run)
    }

    fn plugin_with(start: &str, run: &str) -> Plugin {
        let manifest = r#"{"api": 1, "id": "org.example.test", "name": "Test", "kind": "effect",
            "parameters": [{"id": "gain", "name": "Gain", "type": "number",
                            "min": 0, "max": 10, "default": 2}]}"#
            .replace('"', "\\\"")
            .replace('\n', " ");
        let text = format!(
            r#"(module {start}
                (memory (export "memory") 1)
                (global $next (mut i32) (i32.const 1024))
                (func (export "lumenark_allocate") (param $size i32) (result i32)
                    global.get $next
                    (global.set $next (i32.add (global.get $next) (local.get $size))))
                (func (export "lumenark_run")
                    (param $pixels i32) (param $width i32) (param $height i32)
                    (param $place i32) (param $values i32) (param $count i32) (result i32)
                    {run})
                (@custom "lumenark-plugin" "{manifest}"))"#
        );
        Plugin::new(wat::parse_str(text).unwrap()).unwrap()
    }

    fn run(plugin: &Plugin) -> Result<[[f32; 4]; 2], PluginError> {
        let mut pixels = [[1.0, 2.0, 3.0, 1.0], [4.0, 5.0, 6.0, 1.0]];
        plugin.run(&mut pixels, PART, &BTreeMap::new())?;
        Ok(pixels)
    }

    #[test]
    fn test_run() {
        // The first value is multiplied with the parameter, and the second one is the left side.
        let plugin = plugin(
            "(f32.store (local.get $pixels)
                (f32.mul (f32.load (local.get $pixels)) (f32.load (local.get $values))))
             (f32.store offset=4 (local.get $pixels) (f32.load offset=4 (local.get $place)))
             (i32.const 0)",
        );
        plugin.check().unwrap();
        assert_eq!(
            run(&plugin).unwrap(),
            [[2.0, 3.0, 3.0, 1.0], [4.0, 5.0, 6.0, 1.0]]
        );
        let mut pixels = [[1.0; 4]; 2];
        let values = [("gain".to_string(), 7.0)].into();
        plugin.run(&mut pixels, PART, &values).unwrap();
        assert_eq!(pixels[0][0], 7.0);
    }

    #[test]
    fn test_nothing_is_remembered() {
        let plugin = plugin(
            "(f32.store (local.get $pixels) (f32.load (i32.const 8)))
             (f32.store (i32.const 8) (f32.const 9))
             (i32.const 0)",
        );
        for _ in 0..2 {
            assert_eq!(run(&plugin).unwrap()[0][0], 0.0);
        }
    }

    #[test]
    fn test_plugins_cannot_do_harm() {
        let stops = |body: &str| run(&plugin(body)).unwrap_err();
        assert!(matches!(stops("unreachable"), PluginError::Stopped(_)));
        assert_eq!(
            stops("(i32.const 3)"),
            PluginError::Stopped("code 3".into())
        );
        let outside = "(i32.store (i32.const -4) (i32.const 1)) (i32.const 0)";
        assert!(matches!(stops(outside), PluginError::Stopped(_)));
        // Growing fails, which is -1.
        let grow = "(i32.eq (memory.grow (i32.const 30000)) (i32.const -1)) (i32.const 1) i32.xor";
        assert!(run(&plugin(grow)).is_ok());

        let endless = plugin("(loop $again (br $again)) unreachable");
        let mut pixels = [[0.0; 4]; 2];
        let result = endless.run_limited(&mut pixels, PART, &BTreeMap::new(), 1);
        assert_eq!(result, Err(PluginError::TooSlow));

        let import = r#"(import "wasi_snapshot_preview1" "fd_write" (func (param i32)))"#;
        let plugin = plugin_with(import, "(i32.const 0)");
        assert_eq!(plugin.check(), Err(PluginError::Access("fd_write".into())));
    }

    #[test]
    fn test_too_many_pixels_for_the_plugin() {
        // It never gets more memory than one page.
        let plugin = plugin("(i32.const 0)");
        let part = Part {
            width: 100,
            height: 100,
            ..PART
        };
        let mut pixels = vec![[0.0; 4]; 10_000];
        let result = plugin.run(&mut pixels, part, &BTreeMap::new());
        assert_eq!(result, Err(wrong_memory()));
    }

    #[test]
    fn test_too_large() {
        // One byte more than the limit is refused before anything is compiled.
        let wasm = vec![0; MAX_WASM_SIZE + 1];
        assert!(matches!(Plugin::new(wasm), Err(PluginError::TooLarge)));
        // The limit itself is still read as a file, not refused for its size.
        let wasm = vec![0; MAX_WASM_SIZE];
        assert!(matches!(Plugin::new(wasm), Err(PluginError::NotAPlugin)));
    }

    #[test]
    fn test_compiling_takes_too_long() {
        let engine = engine().unwrap();
        let wasm = wat::parse_str("(module (func (export \"f\")))").unwrap();
        // A zero deadline is not met in practice: the worker needs
        // microseconds to start and compile, while the wait on the channel
        // follows the spawn within nanoseconds. A caller preempted exactly
        // there could theoretically lose the race.
        let result = compile_limited(engine, &wasm, Duration::ZERO);
        assert!(matches!(result, Err(PluginError::TooSlow)));
        // A generous deadline lets the same module compile.
        let result = compile_limited(engine, &wasm, Duration::from_secs(60));
        assert!(result.is_ok());
    }

    #[test]
    fn test_other_files() {
        for content in ["", "\0asm", "something else"] {
            let result = Plugin::new(content.into());
            assert!(matches!(result, Err(PluginError::NotAPlugin)));
        }
        let wasm = wat::parse_str("(module)").unwrap();
        assert!(matches!(Plugin::new(wasm), Err(PluginError::NotAPlugin)));

        let incomplete = r#"(module (@custom "lumenark-plugin"
            "{\"api\": 1, \"id\": \"a.b\", \"name\": \"A\", \"kind\": \"effect\"}"))"#;
        let plugin = Plugin::new(wat::parse_str(incomplete).unwrap()).unwrap();
        assert!(matches!(plugin.check(), Err(PluginError::Incomplete(_))));
    }
}

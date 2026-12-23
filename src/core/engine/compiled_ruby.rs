//! Loads Ruby, which scripts/liquid_engine.py has compiled for this computer.

use std::fs::File;
use std::path::Path;

use wasmtime::{Config, Engine, Module};

/// Enough for Liquid's own limit of 100 blocks inside each other.
const STACK_BYTES: usize = 1024 * 1024;

pub struct CompiledRuby {
    pub module: Module,
}

impl CompiledRuby {
    pub fn load(file: &Path) -> wasmtime::Result<CompiledRuby> {
        // For the usual message when it's missing.
        File::open(file)?;

        let mut config = Config::new();
        // Counts the steps of a render, so an endless one can be stopped.
        config.consume_fuel(true);
        config.max_wasm_stack(STACK_BYTES);
        // Ruby has its own messages, and the addresses in these help nobody.
        config.wasm_backtrace_max_frames(None);
        let engine = Engine::new(&config)?;
        let module = load_module(&engine, file)?;
        Ok(CompiledRuby { module })
    }
}

/// Compiling Ruby at every start would take 2 to 6 seconds and 400 MB or more, and
/// only this function loads what is compiled already.
#[allow(
    unsafe_code,
    reason = "the file is trusted like the program: it's installed together with it, \
              and wasmtime refuses one from another version or with other settings"
)]
fn load_module(engine: &Engine, file: &Path) -> wasmtime::Result<Module> {
    unsafe { Module::deserialize_file(engine, file) }
}

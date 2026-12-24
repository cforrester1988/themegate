//! Runs a Ruby program from start to end, within limits.

use std::fmt;
use std::sync::Arc;

use wasmtime::{Linker, Store, StoreLimits, StoreLimitsBuilder, Trap};

use super::compiled_ruby::CompiledRuby;
use super::system_calls::{self, Exit};
use super::waiting::Waiting;
use crate::core::error::Error;

/// How many steps Ruby may take between two answers: about 10 seconds. All 285 files
/// of Horizon together take 11 billion to parse and render once. It counts steps and
/// not time, so that the same render ends the same way on every computer.
pub const MOST_STEPS: u64 = 25_000_000_000;

/// Horizon's 285 files need less than 200 MB.
const MOST_MEMORY_BYTES: usize = 1024 * 1024 * 1024;

/// Ruby never gives memory back. Above this, the next render gets a fresh start, so that
/// it doesn't fail because of those before it.
pub const MOST_MEMORY_FOR_NEXT: usize = MOST_MEMORY_BYTES / 2;

/// The Ruby code that loads all other files.
const LOADER: &str = include_str!("ruby/loader.rb");

/// What the system calls work with.
pub struct Host {
    pub arguments: Vec<String>,
    /// What Ruby reads now: first its files and the shared data, then one render at a time.
    pub input: Vec<u8>,
    /// How much of it Ruby has read.
    pub input_read: usize,
    pub waiting: Arc<Waiting>,
    /// The places of the renders that Ruby has taken, in the order of its answers.
    pub taken: Vec<usize>,
    /// How many steps each answer took.
    pub steps: Vec<u64>,
    /// Those since the last answer, up to the last time that Ruby wrote something.
    pub steps_so_far: u64,
    pub output: Vec<u8>,
    /// What Ruby wrote to standard error.
    pub messages: Vec<u8>,
    /// How much memory Ruby had taken when it last wrote its output.
    pub memory_used: usize,
    limits: StoreLimits,
}

pub struct Run {
    pub output: String,
    pub ending: Ending,
    /// See `Host` for these two.
    pub taken: Vec<usize>,
    pub steps: Vec<u64>,
    #[cfg(test)]
    pub memory_used: usize,
}

/// Stops Ruby after an answer, for `Ending::NeedsFreshStart`.
#[derive(Debug)]
pub struct FreshStart;

impl std::error::Error for FreshStart {}

impl fmt::Display for FreshStart {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("Ruby needs a fresh start")
    }
}

/// How Ruby ended.
#[derive(Debug)]
pub enum Ending {
    Finished,
    TooManySteps,
    /// Every render so far has its answer, but the memory is too full for another one.
    NeedsFreshStart,
    /// With Ruby's own message, or else that of the WebAssembly runtime.
    Failed(String),
}

impl fmt::Display for Ending {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Ending::Finished => formatter.write_str("Ruby ended early without a message"),
            Ending::TooManySteps => {
                formatter.write_str("it takes too long. Is there a loop that never ends?")
            }
            Ending::NeedsFreshStart => write!(formatter, "{FreshStart}"),
            Ending::Failed(message) => write!(formatter, "Ruby stopped. {message}"),
        }
    }
}

impl CompiledRuby {
    /// Runs `main.rb`, which is one of gate's `own_files`. `library` is the content of the
    /// file from scripts/liquid_engine.py. Ruby reads `start` first, and then what waits.
    pub fn run(
        &self,
        library: &[u8],
        own_files: &[(&str, &str)],
        start: &[u8],
        waiting: &Arc<Waiting>,
    ) -> Result<Run, Error> {
        let host = Host {
            arguments: ["ruby", "--disable-gems", "-e", LOADER]
                .map(String::from)
                .to_vec(),
            input: [library, &joined(own_files), start].concat(),
            input_read: 0,
            waiting: Arc::clone(waiting),
            taken: Vec::new(),
            steps: Vec::new(),
            steps_so_far: 0,
            output: Vec::new(),
            messages: Vec::new(),
            memory_used: 0,
            limits: StoreLimitsBuilder::new()
                .memory_size(MOST_MEMORY_BYTES)
                .build(),
        };
        let mut store = Store::new(self.module.engine(), host);
        store.limiter(|host| &mut host.limits);

        let result = self.call(&mut store);
        let host = store.into_data();
        let ending = ending(result, &String::from_utf8_lossy(&host.messages));
        // Ruby checks its text, so a part of a character can only be at an unfinished end.
        let output = String::from_utf8_lossy(&host.output).into_owned();
        Ok(Run {
            output,
            ending,
            taken: host.taken,
            steps: host.steps,
            #[cfg(test)]
            memory_used: host.memory_used,
        })
    }

    fn call(&self, store: &mut Store<Host>) -> wasmtime::Result<()> {
        store.set_fuel(MOST_STEPS)?;
        let mut linker = Linker::new(self.module.engine());
        system_calls::add_to(&mut linker)?;
        // All others end the run: files, folders and connections among them.
        linker.define_unknown_imports_as_traps(&self.module)?;
        let instance = linker.instantiate(&mut *store, &self.module)?;
        let start = instance.get_typed_func::<(), ()>(&mut *store, "_start")?;
        start.call(store, ())
    }
}

/// All files in one text, each after a line with its name and size. The library has the
/// same format, and `loader.rb` reads both.
fn joined(files: &[(&str, &str)]) -> Vec<u8> {
    let mut text = format!("{}\n", files.len());
    for (name, source) in files {
        text.push_str(&format!("{name} {}\n{source}", source.len()));
    }
    text.into_bytes()
}

fn ending(result: wasmtime::Result<()>, messages: &str) -> Ending {
    let Err(error) = result else {
        return Ending::Finished;
    };
    if error.downcast_ref::<Trap>() == Some(&Trap::OutOfFuel) {
        return Ending::TooManySteps;
    }
    if error.is::<FreshStart>() {
        return Ending::NeedsFreshStart;
    }
    if error.downcast_ref::<Trap>() == Some(&Trap::MemoryOutOfBounds) {
        // Ruby's stack is a part of its memory, and ends where the memory starts.
        return Ending::Failed("Its memory or its stack was full.".to_string());
    }
    match error.downcast_ref::<Exit>() {
        Some(Exit(0)) => Ending::Finished,
        Some(_) => Ending::Failed(messages.trim().to_string()),
        // The alternate form has the cause too, on one line.
        None => Ending::Failed(format!("{error:#} {messages}")),
    }
}

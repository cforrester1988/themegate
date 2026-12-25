//! What Ruby can ask of the computer: its arguments, standard input and output, a
//! clock and random bytes. There's nothing here for files or connections.
//!
//! The calls and their numbers are those of WASI preview 1:
//! https://github.com/WebAssembly/WASI/blob/main/legacy/preview1/docs.md
//! Each one gets addresses in Ruby's memory to read from or write to.

use std::fmt;

use wasmtime::{Caller, Extern, Linker, Memory, Result};

use super::run::{FreshStart, Host, MOST_STEPS};
use super::waiting::Task;

const MODULE: &str = "wasi_snapshot_preview1";

const SUCCESS: i32 = 0;
/// "This file isn't open."
const BAD_FILE: i32 = 8;

const STANDARD_INPUT: i32 = 0;
const STANDARD_OUTPUT: i32 = 1;
const STANDARD_ERROR: i32 = 2;
/// A stream of characters, as a terminal or a pipe is.
const CHARACTERS: u8 = 2;

/// 2024-01-01 00:01:58 UTC in nanoseconds, the time in Shopify's tests for Liquid.
/// It stands still, so that two renders give the same text.
const NOW: u64 = 1_704_067_318_000_000_000;

/// Ruby has ended, with this code.
#[derive(Debug)]
pub struct Exit(pub i32);

impl std::error::Error for Exit {}

impl fmt::Display for Exit {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "Ruby ended with code {}", self.0)
    }
}

pub fn add_to(linker: &mut Linker<Host>) -> Result<()> {
    linker.func_wrap(MODULE, "args_sizes_get", argument_sizes)?;
    linker.func_wrap(MODULE, "args_get", arguments)?;
    linker.func_wrap(MODULE, "environ_sizes_get", environment_sizes)?;
    linker.func_wrap(MODULE, "environ_get", |_: u32, _: u32| SUCCESS)?;
    linker.func_wrap(MODULE, "clock_time_get", clock)?;
    linker.func_wrap(MODULE, "random_get", random_bytes)?;
    // Ruby asks which folders it may use, and gets the answer that there are none.
    linker.func_wrap(MODULE, "fd_prestat_get", |_: i32, _: u32| BAD_FILE)?;
    linker.func_wrap(MODULE, "fd_fdstat_get", stream_rights)?;
    linker.func_wrap(MODULE, "fd_filestat_get", stream_details)?;
    linker.func_wrap(MODULE, "fd_read", read)?;
    linker.func_wrap(MODULE, "fd_write", write)?;
    linker.func_wrap(MODULE, "proc_exit", exit)?;
    Ok(())
}

fn argument_sizes(mut ruby: Caller<Host>, count_at: u32, bytes_at: u32) -> Result<i32> {
    let arguments = &ruby.data().arguments;
    let count = arguments.len();
    // Each one ends with a zero byte.
    let bytes: usize = arguments.iter().map(|argument| argument.len() + 1).sum();
    put_number(&mut ruby, count_at, count)?;
    put_number(&mut ruby, bytes_at, bytes)?;
    Ok(SUCCESS)
}

fn arguments(mut ruby: Caller<Host>, addresses_at: u32, texts_at: u32) -> Result<i32> {
    let mut address_at = addresses_at;
    let mut text_at = texts_at;
    for argument in ruby.data().arguments.clone() {
        put_number(&mut ruby, address_at, text_at as usize)?;
        put(&mut ruby, text_at, argument.as_bytes())?;
        text_at += u32::try_from(argument.len())?;
        put(&mut ruby, text_at, &[0])?;
        text_at += 1;
        address_at += 4;
    }
    Ok(SUCCESS)
}

fn environment_sizes(mut ruby: Caller<Host>, count_at: u32, bytes_at: u32) -> Result<i32> {
    put_number(&mut ruby, count_at, 0)?;
    put_number(&mut ruby, bytes_at, 0)?;
    Ok(SUCCESS)
}

fn clock(mut ruby: Caller<Host>, _clock: i32, _precision: i64, time_at: u32) -> Result<i32> {
    put(&mut ruby, time_at, &NOW.to_le_bytes())?;
    Ok(SUCCESS)
}

/// Always the same, for the reason that the clock stands still.
fn random_bytes(mut ruby: Caller<Host>, bytes_at: u32, count: u32) -> Result<i32> {
    put(&mut ruby, bytes_at, &vec![7; count as usize])?;
    Ok(SUCCESS)
}

/// What a stream is and what may be done with it: 24 bytes, the first of them for its
/// kind. The rights start at byte 8, one bit each, and here they are to read (bit 1) and
/// to write (bit 6).
fn stream_rights(ruby: Caller<Host>, file: i32, answer_at: u32) -> Result<i32> {
    let mut answer = [0; 24];
    answer[0] = CHARACTERS;
    answer[8] = 1 << 1 | 1 << 6;
    describe_stream(ruby, file, answer_at, &answer)
}

/// The same question for size and dates: 64 bytes, with the kind at byte 16. All others
/// stay zero, because a stream has none.
fn stream_details(ruby: Caller<Host>, file: i32, answer_at: u32) -> Result<i32> {
    let mut answer = [0; 64];
    answer[16] = CHARACTERS;
    describe_stream(ruby, file, answer_at, &answer)
}

fn describe_stream(
    mut ruby: Caller<Host>,
    file: i32,
    answer_at: u32,
    answer: &[u8],
) -> Result<i32> {
    if !(STANDARD_INPUT..=STANDARD_ERROR).contains(&file) {
        return Ok(BAD_FILE);
    }
    put(&mut ruby, answer_at, answer)?;
    Ok(SUCCESS)
}

/// Fills the buffers in a list. Each entry has a buffer's address and its size.
fn read(mut ruby: Caller<Host>, file: i32, list_at: u32, count: u32, read_at: u32) -> Result<i32> {
    if file != STANDARD_INPUT {
        return Ok(BAD_FILE);
    }
    take_next_render(ruby.data_mut());
    let mut total = 0;
    for index in 0..count {
        let buffer_at = number_at(&mut ruby, list_at + 8 * index)?;
        let size = number_at(&mut ruby, list_at + 8 * index + 4)? as usize;
        let rest = &ruby.data().input[ruby.data().input_read..];
        let bytes = rest[..size.min(rest.len())].to_vec();
        put(&mut ruby, buffer_at, &bytes)?;
        ruby.data_mut().input_read += bytes.len();
        total += bytes.len();
    }
    put_number(&mut ruby, read_at, total)?;
    Ok(SUCCESS)
}

/// Ruby asks for more when it has read a whole line, so it gets one render at a time. The
/// others stay for the engines that run beside this one.
fn take_next_render(host: &mut Host) {
    if host.input_read < host.input.len() {
        return;
    }
    if let Some(Task { index, line, .. }) = host.waiting.take(host.taken.last().copied()) {
        host.taken.push(index);
        host.input = line;
        host.input_read = 0;
    }
}

/// Takes the texts in a list like the one `read` gets.
fn write(
    mut ruby: Caller<Host>,
    file: i32,
    list_at: u32,
    count: u32,
    written_at: u32,
) -> Result<i32> {
    if file != STANDARD_OUTPUT && file != STANDARD_ERROR {
        return Ok(BAD_FILE);
    }
    let mut text = Vec::new();
    for index in 0..count {
        let part_at = number_at(&mut ruby, list_at + 8 * index)?;
        let size = number_at(&mut ruby, list_at + 8 * index + 4)?;
        text.extend(bytes_at(&mut ruby, part_at, size)?);
    }
    put_number(&mut ruby, written_at, text.len())?;
    if file == STANDARD_ERROR {
        ruby.data_mut().messages.extend(text);
        return Ok(SUCCESS);
    }
    add_to_output(&mut ruby, &text)?;
    Ok(SUCCESS)
}

/// Each answer is one line. Ruby writes a long one in several pieces, and a line break ends it.
fn add_to_output(ruby: &mut Caller<Host>, text: &[u8]) -> Result<()> {
    let steps = MOST_STEPS - ruby.get_fuel()?;
    ruby.set_fuel(MOST_STEPS)?;
    let memory_used = memory(ruby)?.data_size(&mut *ruby);
    let host = ruby.data_mut();
    host.output.extend(text);
    host.memory_used = memory_used;
    host.steps_of_answer += steps;
    if !text.ends_with(b"\n") {
        return Ok(());
    }

    let steps = std::mem::take(&mut host.steps_of_answer);
    if !host.is_ready {
        host.is_ready = true;
        return Ok(());
    }
    host.steps.push(steps);
    // Ruby never gives memory back. So the next render gets a fresh start, or it could fail
    // because of those before it.
    if memory_used > host.most_memory / 2 {
        return Err(FreshStart.into());
    }
    Ok(())
}

fn exit(code: i32) -> Result<()> {
    Err(Exit(code).into())
}

fn memory(ruby: &mut Caller<Host>) -> Result<Memory> {
    ruby.get_export("memory")
        .and_then(Extern::into_memory)
        .ok_or_else(|| wasmtime::Error::msg("Ruby's memory is missing"))
}

fn put(ruby: &mut Caller<Host>, address: u32, bytes: &[u8]) -> Result<()> {
    memory(ruby)?.write(ruby, address as usize, bytes)?;
    Ok(())
}

/// Numbers in Ruby's memory have 32 bits.
fn put_number(ruby: &mut Caller<Host>, address: u32, number: usize) -> Result<()> {
    put(ruby, address, &u32::try_from(number)?.to_le_bytes())
}

fn number_at(ruby: &mut Caller<Host>, address: u32) -> Result<u32> {
    let mut bytes = [0; 4];
    memory(ruby)?.read(ruby, address as usize, &mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn bytes_at(ruby: &mut Caller<Host>, address: u32, size: u32) -> Result<Vec<u8>> {
    let start = address as usize;
    let memory = memory(ruby)?;
    memory
        .data(&*ruby)
        .get(start..start + size as usize)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| wasmtime::Error::msg("Ruby gave an address outside its memory"))
}

//! Prints messages for people, such as errors and warnings about the run.

use std::io::{self, Write};

/// Writes to standard error. `eprintln!` would panic when nobody reads it any
/// more, and a message that can't be shown is no reason to stop.
pub fn print_message(text: &str) {
    let _ = writeln!(io::stderr(), "{text}");
}

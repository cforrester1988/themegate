//! The `gate` command: reads the command line. The modules get their commands here.

mod check;
mod core;
mod rename;
mod test;

use std::process::ExitCode;

use clap::{CommandFactory, Parser};

/// Checks and tools for Shopify themes and apps
#[derive(Parser)]
#[command(name = "themegate", bin_name = "gate", version = env!("THEMEGATE_VERSION"))]
struct Cli {}

fn main() -> ExitCode {
    // There are no commands to read yet. This answers --version and --help, and
    // ends with code 2 on an unknown option.
    Cli::parse();

    // Clap can print help by itself when there's no command, but then ends with code 2.
    match Cli::command().print_help() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(2),
    }
}

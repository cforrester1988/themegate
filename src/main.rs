//! The `gate` command: reads the command line. The modules get their commands here.

mod check;
mod core;
mod definitions;
mod rename;
mod test;

use std::io::Write;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand};

/// Checks and tools for Shopify themes and apps
#[derive(Parser)]
#[command(name = "themegate", bin_name = "gate", version = env!("THEMEGATE_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Collect a store's metafield and metaobject definitions in one file
    #[command(subcommand)]
    Definitions(definitions::Command),
}

fn main() -> ExitCode {
    // Answers --version and --help, and ends with code 2 on an unknown option.
    let Some(command) = Cli::parse().command else {
        // Clap can print help by itself when there's no command, but then ends with code 2.
        return match Cli::command().print_help() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(2),
        };
    };

    let result = match command {
        Command::Definitions(command) => definitions::run(command),
    };
    match result {
        // Unlike `print!`, this doesn't panic when the reader has gone, as in `gate | head`.
        Ok(text) => match std::io::stdout().write_all(text.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(2),
        },
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::from(2)
        }
    }
}

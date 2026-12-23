//! The `gate` command: reads the command line. The modules get their commands here.

mod check;
mod core;
mod rename;
mod test;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand};

use crate::core::error::Error;
use crate::core::report::Severity;

/// Checks and tools for Shopify themes and apps
#[derive(Parser)]
#[command(name = "themegate", bin_name = "gate", version = env!("THEMEGATE_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Find mistakes in a theme with Shopify's own rules
    Check {
        /// The theme's folder
        #[arg(default_value = ".")]
        path: PathBuf,

        /// The least serious finding that ends the run with code 1
        #[arg(long, value_enum, default_value_t = Severity::Error)]
        fail_level: Severity,
    },
}

fn main() -> ExitCode {
    // Answers --version and --help, and ends with code 2 on an unknown option.
    let result = match Cli::parse().command {
        Some(Command::Check { path, fail_level }) => check::run(&path, fail_level),
        None => print_help(),
    };
    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

/// Clap can print help by itself when there's no command, but then ends with code 2.
fn print_help() -> Result<ExitCode, Error> {
    Cli::command().print_help().map_err(Error::Output)?;
    Ok(ExitCode::SUCCESS)
}

//! The `gate` command: reads the command line. The modules get their commands here.

mod check;
mod core;
mod definitions;
mod rename;
mod test;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand};

use crate::core::message::print_message;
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
    /// Find mistakes in a theme with Shopify's rules and gate's own checks
    Check {
        /// The theme's folder
        #[arg(default_value = ".")]
        path: PathBuf,

        /// The least serious finding that ends the run with code 1
        #[arg(long, value_enum, default_value_t = Severity::Error)]
        fail_level: Severity,
    },
    /// Collect a store's metafield and metaobject definitions in one file
    #[command(subcommand)]
    Definitions(definitions::Command),
}

fn main() -> ExitCode {
    // Answers --version and --help, and ends with code 2 on an unknown option.
    let Some(command) = Cli::parse().command else {
        // Clap can print help by itself when there's no command, but then ends with code 2.
        return end_after_printing(Cli::command().print_help(), ExitCode::SUCCESS);
    };

    // The text to print, and the code to end with.
    let result = match command {
        Command::Check { path, fail_level } => check::run(&path, fail_level),
        Command::Definitions(command) => {
            definitions::run(command).map(|text| (text, ExitCode::SUCCESS))
        }
    };
    match result {
        Ok((text, code)) => {
            let mut stdout = io::stdout();
            let printed = stdout
                .write_all(text.as_bytes())
                .and_then(|()| stdout.flush());
            end_after_printing(printed, code)
        }
        Err(error) => {
            print_message(&format!("Error: {error}"));
            ExitCode::from(2)
        }
    }
}

/// `code` is what the run ends with when the printing went well.
fn end_after_printing(printed: io::Result<()>, code: ExitCode) -> ExitCode {
    match printed {
        Ok(()) => code,
        // The reader had seen enough, as in `gate check | head`.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => code,
        Err(error) => {
            print_message(&format!("Error: The result couldn't be printed: {error}"));
            ExitCode::from(2)
        }
    }
}

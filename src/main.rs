//! The `gate` command: reads the command line. The modules get their commands here.

mod check;
mod core;
mod definitions;
mod rename;
mod render;
mod test;

use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand};

use crate::core::message::print_message;
use crate::core::report::Format;
use crate::core::report::Severity;
use crate::core::report::format_stopped;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::watched::format_stopped_line;
use crate::core::watch::Style;

/// Checks and tools for Shopify themes and apps
#[derive(Parser)]
#[command(name = "themegate", bin_name = "gate", version = env!("THEMEGATE_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Find mistakes in a theme or an app's theme extensions, with Shopify's rules and gate's own checks
    Check {
        /// The folder of a theme, an app or a theme app extension
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Also show the findings that the baseline accepts
        #[arg(long)]
        no_baseline: bool,

        /// The least serious finding that ends the run with code 1
        #[arg(long, value_enum, default_value_t = Severity::Error)]
        fail_level: Severity,

        /// How to print the result
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,

        /// Stay open and check again after every save
        #[arg(long, conflicts_with = "fail_level")]
        watch: bool,

        /// With --watch, print every finding after each run and not only what changed
        #[arg(long, requires = "watch")]
        list_all: bool,
    },
    /// One of the checks of `gate check --watch`, for gate itself
    #[command(name = check::own_program::COMMAND, hide = true)]
    CheckForWatch {
        path: PathBuf,

        #[arg(long)]
        no_baseline: bool,
    },
    /// Render a theme's pages and find what prints an error
    Render {
        /// The folder of a theme, or files in one to render only what uses them
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,

        /// The language to render, such as `fr`. Without it, it's the one of the theme's default
        /// file, or those in the theme's own data
        #[arg(long, value_name = "CODE")]
        language: Option<String>,

        /// Also write the HTML to this folder, one file for each section and layout
        #[arg(long, value_name = "FOLDER")]
        output: Option<PathBuf>,

        /// The least serious finding that ends the run with code 1
        #[arg(long, value_enum, default_value_t = Severity::Error)]
        fail_level: Severity,

        /// How to print the result
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Accept the findings a theme or an app has now, so `gate check` shows only new ones
    #[command(subcommand)]
    Baseline(BaselineCommand),
    /// Collect a store's metafield and metaobject definitions in one file
    #[command(subcommand)]
    Definitions(definitions::Command),
}

#[derive(Subcommand)]
enum BaselineCommand {
    /// Write the accepted findings to .themegate-baseline.json, or take out those that are gone
    Write {
        /// The folder of a theme or an app
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Also accept findings that aren't in the file yet
        #[arg(long)]
        accept_new: bool,
    },
}

fn main() -> ExitCode {
    let command = match Cli::try_parse() {
        Ok(cli) => cli.command,
        Err(message) => return end_without_command(&message),
    };
    let Some(command) = command else {
        // Clap can print help by itself when there's no command, but then ends with code 2.
        return end_after_printing(Cli::command().print_help(), ExitCode::SUCCESS);
    };

    match command {
        Command::Check {
            path,
            no_baseline,
            fail_level,
            format,
            watch: false,
            ..
        } => end_with_report(check::run(&path, !no_baseline, fail_level, format), format),
        Command::Check {
            path,
            no_baseline,
            format,
            list_all,
            ..
        } => match watch_style(format, list_all) {
            Some(style) => {
                // Not 0 or 1, which stand for a finished run.
                let ended = check::watch(&path, !no_baseline, style);
                end_after_printing(ended, ExitCode::from(2))
            }
            None => end_with_report(Err(no_github_format()), format),
        },
        Command::CheckForWatch { path, no_baseline } => {
            match check::own_program::answer(&path, !no_baseline) {
                Ok(text) => print_result(&text, ExitCode::SUCCESS),
                Err(_) => ExitCode::from(2),
            }
        }
        Command::Render {
            paths,
            language,
            output,
            fail_level,
            format,
        } => {
            let wanted = render::Wanted {
                paths,
                language,
                output,
            };
            let result = render::run(&wanted, fail_level, format);
            end_with_report(result, format)
        }
        Command::Baseline(BaselineCommand::Write { path, accept_new }) => {
            match check::write_baseline(&path, accept_new) {
                Ok((text, code)) => print_result(&text, ExitCode::from(code)),
                Err(problem) => {
                    print_message(&format!("Error: {}", problem.message));
                    ExitCode::from(2)
                }
            }
        }
        Command::Definitions(command) => match definitions::run(command) {
            Ok(text) => print_result(&text, ExitCode::SUCCESS),
            Err(error) => {
                print_message(&format!("Error: {error}"));
                ExitCode::from(2)
            }
        },
    }
}

/// Nothing for a format that `--watch` doesn't have.
fn watch_style(format: Format, list_all: bool) -> Option<Style> {
    match format {
        Format::Text if list_all => Some(Style::Everything),
        Format::Text => Some(Style::Changes),
        Format::Json => Some(Style::Json),
        Format::Github => None,
    }
}

fn no_github_format() -> Problem {
    let message = "--watch can't be used with --format github, which is for one run in a workflow";
    Problem::new(ProblemCode::WrongOptions, message)
}

/// `result` has the text to print and the code to end with, or why nothing was looked at.
fn end_with_report(result: Result<(String, u8), Problem>, format: Format) -> ExitCode {
    match result {
        Ok((text, code)) => print_result(&text, ExitCode::from(code)),
        Err(problem) => {
            print_message(&format!("Error: {}", problem.message));
            print_result(&format_stopped(problem, format), ExitCode::from(2))
        }
    }
}

/// Prints what clap has to say when it gives no command: the help or the version,
/// or what's wrong with the options.
fn end_without_command(message: &clap::Error) -> ExitCode {
    let printed = message.print();
    if !message.use_stderr() {
        return end_after_printing(printed, ExitCode::SUCCESS);
    }
    let text = message.to_string();
    let text = text.trim_start_matches("error: ").trim_end();
    let problem = Problem::new(ProblemCode::WrongOptions, text);
    let options = options_in(env::args_os());
    let format = requested_format(&options);
    let text = if format == Format::Json && options.contains(&"--watch".to_string()) {
        format_stopped_line(problem)
    } else {
        format_stopped(problem, format)
    };
    print_result(&text, ExitCode::from(2))
}

/// Only paths come after `--`.
fn options_in(arguments: impl Iterator<Item = OsString>) -> Vec<String> {
    arguments
        .map(|argument| argument.to_string_lossy().into_owned())
        .take_while(|argument| argument != "--")
        .collect()
}

/// The format that wrong options ask for. Clap doesn't say what it understood of
/// them, and a script that wants JSON needs it most when something is wrong.
fn requested_format(options: &[String]) -> Format {
    // One text, so `--format json` and `--format=json` look the same.
    let options = options.join(" ").replace("--format=", "--format ");
    // The space after a name keeps `--format jsonl` from counting as JSON.
    for (name, format) in [("json", Format::Json), ("github", Format::Github)] {
        if format!("{options} ").contains(&format!("--format {name} ")) {
            return format;
        }
    }
    Format::Text
}

fn print_result(text: &str, code: ExitCode) -> ExitCode {
    let mut stdout = io::stdout();
    let printed = stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush());
    end_after_printing(printed, code)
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

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{options_in, requested_format};
    use crate::core::report::Format;

    #[test]
    fn wrong_options_still_say_which_format_they_ask_for() {
        for (arguments, expected) in [
            ("gate check --format json --wrong", Format::Json),
            ("gate check --wrong --format=json", Format::Json),
            ("gate --format github", Format::Github),
            ("gate check --fail-level --format json", Format::Json),
            ("gate check --wrong", Format::Text),
            ("gate check --format wrong", Format::Text),
            ("gate check --wrong json", Format::Text),
            ("gate check a b -- --format json", Format::Text),
        ] {
            let list = arguments.split(' ').map(OsString::from);
            assert_eq!(requested_format(&options_in(list)), expected, "{arguments}");
        }
    }
}

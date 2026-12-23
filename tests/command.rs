//! Runs the built `gate` program and checks what it prints and its exit code.

use std::path::Path;
use std::process::{Command, Output};

fn gate(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gate"))
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn version_names_the_program_and_its_commit() {
    let output = gate(&["--version"]);

    let mut expected = format!("themegate {}", env!("CARGO_PKG_VERSION"));
    if Path::new(".git").exists() {
        let git = Command::new("git")
            .args(["rev-parse", "--short", "HEAD"])
            .output()
            .unwrap();
        let commit = String::from_utf8(git.stdout).unwrap();
        expected.push_str(&format!(" ({})", commit.trim()));
    }
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), expected);
}

#[test]
fn no_arguments_prints_help() {
    let output = gate(&[]);

    assert_eq!(output.status.code(), Some(0));
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("Usage: gate"), "{help}");
}

#[test]
fn unknown_option_ends_with_code_2() {
    let output = gate(&["--no-such-option"]);

    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("--no-such-option"), "{error}");
}

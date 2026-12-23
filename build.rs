//! Works out the version text that `gate --version` prints: the version from
//! Cargo.toml and, in a Git checkout, the short commit.

use std::path::Path;
use std::process::Command;

fn main() {
    let version = env!("CARGO_PKG_VERSION");
    let text = match short_commit() {
        Some(commit) => format!("{version} ({commit})"),
        None => version.to_string(),
    };
    println!("cargo::rustc-env=THEMEGATE_VERSION={text}");
}

fn short_commit() -> Option<String> {
    // Without this, source unpacked inside another repository would show that one's commit.
    if !Path::new(".git").exists() {
        return None;
    }
    // Git adds a line to this file at every commit and branch switch, so Cargo
    // runs this script again when the commit changes.
    let log = git(&["rev-parse", "--git-path", "logs/HEAD"])?;
    println!("cargo::rerun-if-changed={log}");
    // Naming one file stops Cargo from watching the others, this one included.
    println!("cargo::rerun-if-changed=build.rs");
    git(&["rev-parse", "--short", "HEAD"])
}

fn git(arguments: &[&str]) -> Option<String> {
    let output = Command::new("git").args(arguments).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim().to_string())
}

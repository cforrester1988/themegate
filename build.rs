//! Works out the versions that `gate` prints: its own from Cargo.toml with, in a
//! Git checkout, the short commit, and that of Shopify's checks.

use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let version = env!("CARGO_PKG_VERSION");
    let text = match short_commit() {
        Some(commit) => format!("{version} ({commit})"),
        None => version.to_string(),
    };
    println!("cargo::rustc-env=THEMEGATE_VERSION={text}");

    match theme_check_version() {
        Some(version) => println!("cargo::rustc-env=THEME_CHECK_VERSION={version}"),
        None => println!("cargo::error=Cargo.toml has no line such as: theme-check = \"=0.2.0\""),
    }
    // Naming any file stops Cargo from watching the others, this one included.
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=Cargo.toml");
}

/// The version that Cargo.toml pins. The library itself doesn't tell it.
fn theme_check_version() -> Option<String> {
    let manifest = fs::read_to_string("Cargo.toml").ok()?;
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("theme-check = \"="))?;
    Some(version.trim_end_matches('"').to_string())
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

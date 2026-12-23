//! Searches the source for what the architecture spec forbids and no lint
//! covers: AR1 (modules stay apart), AR2 (one adapter), CR5 (no macros) and
//! D29 (gate starts no program and opens no connection).

use std::fs;
use std::path::{Path, PathBuf};

const MODULES: [&str; 4] = ["check", "definitions", "rename", "test"];
// Each way to import them, because the search only sees one line at a time.
const PROGRAMS_AND_CONNECTIONS: [&str; 7] = [
    "process::Command",
    "process::{",
    "process::*",
    "use std::process;",
    "process as ",
    "net::",
    "std::net",
];
const SHOPIFY_CRATES: [&str; 3] = ["theme_check", "liquid_parser", "liquid_ast"];

#[test]
fn source_follows_the_architecture_rules() {
    let mut files = vec![PathBuf::from("build.rs")];
    add_rust_files(Path::new("src"), &mut files);

    let mut problems = Vec::new();
    for file in files {
        let forbidden = forbidden_in(&file);
        let source = fs::read_to_string(&file).unwrap();
        for (index, line) in source.lines().enumerate() {
            for text in &forbidden {
                if line.contains(text.as_str()) {
                    problems.push(format!("{}:{}: `{text}`", file.display(), index + 1));
                }
            }
        }
    }

    assert!(
        problems.is_empty(),
        "Not allowed here, see AR1, AR2 and CR5 in .agents/plans/specs/architecture.md, and D29 in decisions.md:\n{}",
        problems.join("\n")
    );
}

fn add_rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            add_rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

/// The pieces of code that may not appear in this file.
fn forbidden_in(file: &Path) -> Vec<String> {
    let mut forbidden = vec!["macro_rules!".to_string()];

    // build.rs asks Git for the commit, but the program itself starts nothing.
    if file.starts_with("src") {
        forbidden.extend(PROGRAMS_AND_CONNECTIONS.map(str::to_string));
    }

    if !file.starts_with("src/core/shopify") {
        for name in SHOPIFY_CRATES {
            forbidden.push(format!("{name}::"));
            forbidden.push(format!("use {name}"));
        }
    }

    // Only main.rs may use every module.
    if file != Path::new("src/main.rs") {
        // Grouped imports would hide a module's name from this search.
        forbidden.push("crate::{".to_string());
        forbidden.push("super::{".to_string());
        for module in MODULES {
            if !file.starts_with(Path::new("src").join(module)) {
                forbidden.push(format!("crate::{module}"));
                forbidden.push(format!("super::{module}"));
            }
        }
    }
    forbidden
}

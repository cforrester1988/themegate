//! Searches the code for what the architecture spec forbids and no lint
//! covers: AR1 (modules stay apart), AR2 (one adapter), CR4 (no unsafe code but
//! one exception), CR5 (no macros), AR9 (gate starts no program but itself) and D29 (it opens
//! no connection).
//!
//! It reads text, not Rust, so an import that renames a crate can get past it.

use std::fs;
use std::path::{Path, PathBuf};

const SHOPIFY_CRATES: [&str; 3] = ["theme_check", "liquid_parser", "liquid_ast"];
// Each way to import them, because the search only sees one line at a time.
const PROGRAMS_AND_CONNECTIONS: [&str; 8] = [
    "Command::new",
    "process::Command",
    "process::{",
    "process::*",
    "use std::process;",
    "process as ",
    "net::",
    "std::net",
];

/// Each check of `gate check --watch` is gate itself, started again.
const STARTS_GATE_ITSELF: &str = "src/check/own_program.rs";

#[test]
fn code_follows_the_architecture_rules() {
    let modules = module_names();
    let mut files = vec![PathBuf::from("build.rs")];
    add_rust_files(Path::new("src"), &mut files);
    add_rust_files(Path::new("tests"), &mut files);

    let mut problems = Vec::new();
    let mut unsafe_lines = 0;
    for file in files {
        let source = fs::read_to_string(&file).unwrap();
        for (index, line) in source.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            // The lint's own name is `unsafe_code`.
            if file.starts_with("src") && line.replace("unsafe_code", "").contains("unsafe") {
                unsafe_lines += 1;
            }
            if let Some(problem) = problem_in(line, &file, &modules) {
                problems.push(format!("{}:{}: {problem}", file.display(), index + 1));
            }
        }
    }

    assert!(
        problems.is_empty(),
        "See AR1, AR2, AR9, CR4 and CR5 in .agents/plans/specs/architecture.md, and D29 in decisions.md:\n{}",
        problems.join("\n")
    );
    assert_eq!(unsafe_lines, 1, "only one call may be unsafe, see CR4");
}

#[test]
fn only_one_line_of_one_file_starts_a_program() {
    let starts_gate = "        let mut command = Command::new(env::current_exe()?);";
    let starts_curl = "        let mut command = Command::new(\"curl\");";
    let own_program = Path::new(STARTS_GATE_ITSELF);
    assert_eq!(problem_in(starts_gate, own_program, &[]), None);
    assert!(problem_in(starts_curl, own_program, &[]).is_some());
    assert!(problem_in(starts_gate, Path::new("src/check/mod.rs"), &[]).is_some());
}

/// Every folder in src is a module, except the core.
fn module_names() -> Vec<String> {
    let mut names = Vec::new();
    for entry in fs::read_dir("src").unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if entry.path().is_dir() && name != "core" {
            names.push(name);
        }
    }
    names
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

fn problem_in(line: &str, file: &Path, modules: &[String]) -> Option<String> {
    if !file.starts_with("src/core/shopify") && names_shopify_crate(line) {
        return Some("only src/core/shopify may name Shopify's crates".to_string());
    }
    if file.starts_with("tests") {
        return None;
    }
    // The lint allows an exception with a reason, and this keeps it the only one.
    if file != Path::new("src/core/engine/compiled_ruby.rs") && line.contains("unsafe") {
        return Some("only src/core/engine/compiled_ruby.rs may use unsafe code".to_string());
    }
    if line.contains("macro_rules!") {
        return Some("no macros of our own".to_string());
    }
    // build.rs asks Git for the commit, but the program itself starts nothing.
    let reaches_out = PROGRAMS_AND_CONNECTIONS
        .iter()
        .any(|text| line.contains(text));
    let starts_gate = file == Path::new(STARTS_GATE_ITSELF)
        && (line == "use std::process::Command;"
            || line.trim() == "let mut command = Command::new(env::current_exe()?);");
    if file.starts_with("src") && reaches_out && !starts_gate {
        return Some("gate starts no program but itself and opens no connection".to_string());
    }
    // main.rs starts the modules, so it may name them all.
    if file == Path::new("src/main.rs") {
        return None;
    }
    if hides_what_it_imports(line, file) {
        return Some("import one full path, such as `use crate::core::report;`".to_string());
    }
    for module in modules {
        if names_module(line, module) && !file.starts_with(Path::new("src").join(module)) {
            return Some(format!("only main.rs may use the module `{module}`"));
        }
    }
    None
}

/// Whether the line has a path to the module, such as `crate::check` or `super::check`.
fn names_module(line: &str, module: &str) -> bool {
    ["crate", "super"].iter().any(|start| {
        line.split(&format!("{start}::{module}"))
            .skip(1)
            .any(|rest| {
                // `check_names` is another name, and `check(` calls a function.
                !rest.starts_with(|next: char| next.is_alphanumeric() || next == '_' || next == '(')
            })
    })
}

fn names_shopify_crate(line: &str) -> bool {
    SHOPIFY_CRATES.iter().any(|name| {
        line.contains(&format!("{name}::"))
            || line.contains(&format!("use {name}"))
            || line.contains(&format!("use ::{name}"))
    })
}

/// Imports that reach outside the file's folder without naming what they take.
/// The search for module names would miss a module that came in this way.
fn hides_what_it_imports(line: &str, file: &Path) -> bool {
    // At the top of a mod.rs, `super` is the folder above. Indented, as in
    // `mod tests`, it's the file itself.
    let leaves_folder = file.ends_with("mod.rs") && line.starts_with("use super::");
    leaves_folder
        || line.contains("super::super")
        || line.contains("crate::*")
        || line.contains("crate::{")
}

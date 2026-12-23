//! Tells whether Shopify's library had its object list: the filters, objects,
//! tags and schemas that its rules compare a theme with.
//!
//! The library downloads the list and keeps a copy. Without either it goes on
//! with an empty list and says so only in its log, so that's what this reads.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

/// The files that every run needs, without `.json`. There's also a manifest,
/// which names the schemas and is another one for a theme than for an app.
const NEEDED: [&str; 4] = ["filters", "objects", "tags", "shopify_system_translations"];
const MANIFEST: &str = "manifest_";

/// `log` holds the library's messages from one run.
pub fn find_problem(log: &[String]) -> Option<Problem> {
    let loaded: Vec<PathBuf> = log.iter().filter_map(|line| loaded_file(line)).collect();
    let Some(folder) = loaded.first().and_then(|file| file.parent()) else {
        return Some(Problem::new(
            ProblemCode::NoObjectList,
            "Shopify's list of filters, objects and tags isn't on this computer and couldn't be \
             downloaded, so Shopify's rules have no result. Run gate once with a network \
             connection. It needs the program `curl` for the download",
        ));
    };
    let broken = find_broken_file(&loaded)?;
    Some(Problem::new(
        ProblemCode::NoObjectList,
        // The library compares only a version number, so it would keep this copy.
        format!(
            "Shopify's list of filters, objects and tags is damaged ({broken} can't be used), so \
             Shopify's rules have no result. Remove the folder {} and run gate again with a \
             network connection",
            folder.display()
        ),
    ))
}

/// The log has `Loaded resource from <path>`, or `Loaded fallback resource from
/// <path>` for a list beside the program.
fn loaded_file(line: &str) -> Option<PathBuf> {
    let (what, path) = line.strip_prefix("Loaded ")?.split_once(" from ")?;
    what.ends_with("resource").then(|| PathBuf::from(path))
}

/// The name of the first file that's missing or has nothing in it.
fn find_broken_file(loaded: &[PathBuf]) -> Option<String> {
    for needed in NEEDED {
        let file = loaded
            .iter()
            .find(|file| file_name(file) == format!("{needed}.json"));
        if !file.is_some_and(|file| holds_something(&read_json(file))) {
            return Some(format!("{needed}.json"));
        }
    }

    let Some(manifest) = loaded
        .iter()
        .find(|file| file_name(file).starts_with(MANIFEST))
    else {
        return Some("the list of schemas".to_string());
    };
    let content = read_json(manifest);
    let schemas = content["schemas"].as_array().cloned().unwrap_or_default();
    if schemas.is_empty() {
        return Some(file_name(manifest));
    }
    for schema in schemas {
        // The library looks for this name beside the manifest, and leaves out a
        // schema that it can't read without logging it.
        let name = file_name(Path::new(schema["uri"].as_str().unwrap_or_default()));
        if !holds_something(&read_json(&manifest.with_file_name(&name))) {
            return Some(name);
        }
    }
    None
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// `null` when the file can't be read or isn't JSON.
fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

fn holds_something(content: &Value) -> bool {
    match content {
        Value::Array(items) => !items.is_empty(),
        Value::Object(fields) => !fields.is_empty(),
        _ => false,
    }
}

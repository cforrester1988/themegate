//! Finds the files that belong to a theme's config: `.theme-check.yml`, those it extends or
//! requires and those with definitions. Shopify's library doesn't tell which files it read.

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::slice;

use serde_json::Value;
use theme_check::yaml;

use crate::core::project::app_paths::full_path;
use crate::core::shopify::catch_library_crash;
use crate::core::shopify::config;
use crate::core::shopify::config::FILE_NAME;

/// Also names files that aren't there, because the config changes when they are.
pub fn config_files(folder: &Path) -> Vec<PathBuf> {
    let mut read = Vec::new();
    // The library only looks whether these are there.
    let mut looked_for = Vec::new();
    let mut to_read = vec![folder.join(FILE_NAME)];
    while let Some(file) = to_read.pop() {
        // Two files can extend each other, which the library refuses.
        if read.contains(&file) {
            continue;
        }
        let content = content_of(&file);
        for name in names_under("extends", &content) {
            // As in `theme-check:recommended` or `:default`, which come with the library.
            if name.starts_with("theme-check:") || name.starts_with(':') {
                continue;
            }
            let search = search_for(&name, &file);
            looked_for.extend(search.places);
            to_read.extend(search.found);
        }
        for name in names_under("require", &content) {
            // Its code isn't run, but the library refuses the config when it's missing.
            looked_for.extend(search_for(&name, &file).places);
        }
        read.push(file);
    }
    [read, looked_for].concat()
}

/// The files with definitions of metafields and metaobjects that the config names. None when it
/// names none.
pub fn definition_files(folder: &Path) -> Vec<PathBuf> {
    let content = config::read_or_refuse(folder).unwrap_or_default();
    let names = content["Definitions"]["files"].as_array();
    let names = names.into_iter().flatten().filter_map(Value::as_str);
    names
        .map(|name| match Path::new(name).is_absolute() {
            true => PathBuf::from(name),
            false => full_path(folder, name),
        })
        .collect()
}

/// Nothing when the file can't be used.
fn content_of(file: &Path) -> Value {
    let text = fs::read(file).unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    let content = catch_library_crash(|| yaml::parse(&text).unwrap_or_default());
    content.unwrap_or_default()
}

/// One name or a list of them.
fn names_under(key: &str, content: &Value) -> Vec<String> {
    match &content[key] {
        Value::Array(names) => config::texts(names),
        name => config::texts(slice::from_ref(name)),
    }
}

struct Search {
    /// Where the library looks in `node_modules`, up to where the file is.
    places: Vec<PathBuf>,
    /// The file itself, which may be missing when the name says where it is.
    found: Option<PathBuf>,
}

/// Looks for a file as `resolve_path` in the library's `src/node/config.rs` does. A name without
/// a `.` or `/` at the start is that of a file in `node_modules`, here or in a folder above. An
/// old name such as `default` is looked for there as well, which does no harm.
fn search_for(name: &str, named_in: &Path) -> Search {
    let folder = named_in.parent().unwrap_or(named_in);
    if name.starts_with('/') || name.starts_with('.') {
        let found = match name.starts_with('/') {
            true => PathBuf::from(name),
            false => full_path(folder, name),
        };
        return Search {
            places: Vec::new(),
            found: Some(found),
        };
    }
    let mut places = Vec::new();
    for above in folder.ancestors() {
        let place = above.join("node_modules").join(name);
        places.push(place.clone());
        if place.is_file() {
            // What it extends starts from where it really is. The link counts as well, because
            // it can be made to lead somewhere else.
            let found = Some(fs::canonicalize(&place).unwrap_or(place));
            return Search { places, found };
        }
    }
    Search {
        places,
        found: None,
    }
}

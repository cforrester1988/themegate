//! Finds the files that belong to a theme's config: `.theme-check.yml`, those it extends and
//! those with definitions. Shopify's library doesn't tell which files it read.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use serde_json::Value;
use theme_check::yaml;

use crate::core::project::app_paths::full_path;
use crate::core::shopify::catch_library_crash;
use crate::core::shopify::config;
use crate::core::shopify::config::FILE_NAME;

/// Also names files that aren't there, because the config changes when they are.
pub fn config_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut to_read = vec![folder.join(FILE_NAME)];
    while let Some(file) = to_read.pop() {
        // Two files can extend each other, which the library refuses.
        if files.contains(&file) {
            continue;
        }
        for name in extended_by(&file) {
            to_read.extend(places_of(&name, &file));
        }
        files.push(file);
    }
    files
}

/// The files with definitions of metafields and metaobjects that the config names.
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

/// The names under `extends`, or none when the file can't be used.
fn extended_by(file: &Path) -> Vec<String> {
    let text = fs::read(file).unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    let content = catch_library_crash(|| yaml::parse(&text).unwrap_or_default());
    let extends = content.unwrap_or_default()["extends"].clone();
    let names = match extends {
        Value::Array(names) => names,
        name => vec![name],
    };
    let names = names.iter().filter_map(Value::as_str);
    // As in `theme-check:recommended`, which comes with the library.
    let names = names.filter(|name| !name.contains(':'));
    names.map(str::to_string).collect()
}

/// Where the library looks for a file, as `resolve_path` in its `src/node/config.rs` does. A
/// name without a `.` or `/` at the start is that of a file in `node_modules`, here or in a
/// folder above. An old name such as `default` is looked for there as well, which does no harm.
fn places_of(name: &str, extending: &Path) -> Vec<PathBuf> {
    if name.starts_with('/') {
        return vec![PathBuf::from(name)];
    }
    let folder = extending.parent().unwrap_or(extending);
    if name.starts_with('.') {
        return vec![full_path(folder, name)];
    }
    let mut places = Vec::new();
    for above in folder.ancestors() {
        let place = above.join("node_modules").join(name);
        if place.is_file() {
            // What it extends starts from where it really is.
            places.push(fs::canonicalize(&place).unwrap_or(place));
            break;
        }
        places.push(place);
    }
    places
}

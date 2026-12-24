//! Turns a path from the app's folder into a full one and back. An app can have extensions
//! outside its own folder, so such a path can start with `..`.

use std::path::{Component, Path, PathBuf};

/// Without `.` or `..` in it, because Shopify's library can't compare such paths.
pub fn full_path(app: &Path, path: &str) -> PathBuf {
    let mut full_path = app.to_path_buf();
    for part in path.split('/') {
        match part {
            "." => {}
            ".." => {
                full_path.pop();
            }
            _ => full_path.push(part),
        }
    }
    full_path
}

/// `.` for the app's own folder.
pub fn path_from_app(app: &Path, full_path: &Path) -> String {
    let mut parts = Vec::new();
    let mut above = app;
    while !full_path.starts_with(above) {
        let Some(parent) = above.parent() else {
            break;
        };
        above = parent;
        parts.push("..".to_string());
    }
    let below = full_path.strip_prefix(above).unwrap_or(full_path);
    for part in below.components() {
        if let Component::Normal(name) = part {
            parts.push(name.to_string_lossy().into_owned());
        }
    }
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

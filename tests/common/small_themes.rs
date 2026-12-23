//! Writes the small themes that the tests are made of.

use std::fs;
use std::path::{Path, PathBuf};

/// The least that counts as a theme. Shopify's rules find nothing in it.
const CLEAN_THEME: [(&str, &str); 3] = [
    ("config/settings_schema.json", "[]"),
    (
        "layout/theme.liquid",
        "{{ content_for_header }}\n{{ content_for_layout }}\n",
    ),
    ("templates/index.json", r#"{ "sections": {}, "order": [] }"#),
];

/// Writes an empty folder with these files. `name` is the test's own.
pub fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("themes")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    for (path, text) in files {
        let file = folder.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    folder
}

/// The same, with a clean theme in it as well.
pub fn theme(name: &str, extra_files: &[(&str, &str)]) -> PathBuf {
    folder(name, &[&CLEAN_THEME, extra_files].concat())
}

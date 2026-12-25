//! Finds every file that Shopify's rules read as a part of the theme: all Liquid and JSON
//! files below its folder, also those that Shopify itself doesn't use.

use std::fs::{self, DirEntry, FileType};
use std::io;
use std::path::Path;

/// Paths are relative to the theme's root.
#[derive(Default)]
pub struct Found {
    pub files: Vec<String>,
    /// Each with the reason.
    pub unreadable_folders: Vec<(String, String)>,
}

pub fn find_all_files(theme_root: &Path) -> Found {
    let mut found = Found::default();
    add_folder(theme_root, "", true, &mut found);
    found.files.sort();
    found
}

/// `folder` is empty for the theme's root.
pub fn path_in(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_string()
    } else {
        format!("{folder}/{name}")
    }
}

/// Goes through the folders as `glob_theme_files` in the `src/node/mod.rs` of Shopify's
/// library does: hidden files and folders are skipped, and a linked folder is looked into,
/// but not the folders inside it.
fn add_folder(theme_root: &Path, folder: &str, with_subfolders: bool, found: &mut Found) {
    let entries = fs::read_dir(theme_root.join(folder));
    // One entry that can't be read counts as the whole folder.
    let entries: io::Result<Vec<DirEntry>> = entries.and_then(Iterator::collect);
    let entries = match entries {
        Ok(entries) => entries,
        Err(error) => {
            let reason = error.to_string();
            found.unreadable_folders.push((folder.to_string(), reason));
            return;
        }
    };
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = path_in(folder, &name);
        // The folder above knows this about it, also when it can't be opened. A link can lead
        // to a file or a folder. Asking that of every file would double the time.
        let kind = entry.file_type();
        let is_real_folder = kind.as_ref().is_ok_and(FileType::is_dir);
        let is_real_file = kind.as_ref().is_ok_and(FileType::is_file);
        if is_real_folder || !is_real_file && entry.path().is_dir() {
            if with_subfolders {
                add_folder(theme_root, &path, is_real_folder, found);
            }
        } else if path.ends_with(".liquid") || path.ends_with(".json") {
            found.files.push(path);
        }
    }
}

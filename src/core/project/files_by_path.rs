//! Finds every file that a check could open by its path, such as `snippets/a/b.liquid` for
//! `{% render 'a/b' %}`. Hidden files and those behind any link are among them, which
//! `all_files.rs` leaves out as Shopify's search for files does.

use std::fs;
use std::fs::DirEntry;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use crate::core::project::all_files::Found;
use crate::core::project::all_files::path_in;
use crate::core::project::files::theme_folders;

struct Folder {
    /// From the theme's root, with the links in it.
    path: String,
    /// Where it really is.
    real_path: PathBuf,
    /// The same for each folder on the way to it.
    above: Vec<PathBuf>,
}

/// A folder that several links lead to is looked into under each path, because a check can open
/// its files by any of them.
pub fn find_files_by_path(theme_root: &Path) -> Found {
    let mut found = Found::default();
    let Ok(real_path) = fs::canonicalize(theme_root) else {
        return found;
    };
    let root = Folder {
        path: String::new(),
        real_path,
        above: Vec::new(),
    };
    for name in theme_folders() {
        // It's looked into with the folder that it's in.
        if !name.contains('/') {
            add_folder(&root, name, &mut found);
        }
    }
    found
}

fn add_folder(parent: &Folder, name: &str, found: &mut Found) {
    let Some(folder) = open(parent, name) else {
        return;
    };
    match entries_of(&folder.real_path) {
        Ok(entries) => {
            for entry in entries {
                add_entry(&folder, &entry, found);
            }
        }
        Err(error) => {
            let reason = error.to_string();
            found.unreadable_folders.push((folder.path, reason));
        }
    }
}

/// Nothing when there's no such folder, and for a link to one that it lies in itself: that leads
/// in a circle, or through everything around the theme.
fn open(parent: &Folder, name: &str) -> Option<Folder> {
    let real_path = fs::canonicalize(parent.real_path.join(name)).ok()?;
    let mut above = parent.above.clone();
    above.push(parent.real_path.clone());
    let leads_back = above.iter().any(|folder| folder.starts_with(&real_path));
    if leads_back || !real_path.is_dir() {
        return None;
    }
    Some(Folder {
        path: path_in(&parent.path, name),
        real_path,
        above,
    })
}

fn entries_of(folder: &Path) -> io::Result<Vec<DirEntry>> {
    fs::read_dir(folder)?.collect()
}

fn add_entry(folder: &Folder, entry: &DirEntry, found: &mut Found) {
    let name = entry.file_name().to_string_lossy().into_owned();
    let path = path_in(&folder.path, &name);
    if counts(&path, &name) {
        // Even a folder, because rules only ask whether there's something with that name.
        found.files.push(path);
    }
    // Only a folder or a link can lead further.
    if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
        add_folder(folder, &name, found);
    }
}

fn counts(path: &str, name: &str) -> bool {
    if is_asset(path) {
        // Editors keep what isn't saved yet in hidden files.
        return !name.starts_with('.') || name.ends_with(".css") || name.ends_with(".js");
    }
    name.ends_with(".liquid") || name.ends_with(".json")
}

fn is_asset(path: &str) -> bool {
    path.split('/').next() == Some("assets")
}

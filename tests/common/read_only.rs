//! Makes a write fail, for the tests of what happens then.

use std::fs;
use std::path::Path;

/// Runs `action` while nothing can be written in the folder. Nothing when that can't
/// be arranged: root may write everywhere, and Windows has no such permission.
pub fn in_read_only<T>(folder: &Path, action: impl FnOnce() -> T) -> Option<T> {
    let usual = fs::metadata(folder).unwrap().permissions();
    let mut read_only = usual.clone();
    read_only.set_readonly(true);
    fs::set_permissions(folder, read_only).unwrap();
    let trial = folder.join("trial");
    let is_locked = fs::write(&trial, "").is_err();
    let result = is_locked.then(action);
    // Otherwise the next run couldn't clear the folder.
    fs::set_permissions(folder, usual).unwrap();
    if !is_locked {
        fs::remove_file(trial).unwrap();
    }
    result
}

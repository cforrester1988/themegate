//! Writes a file in the user's project so that nothing can be lost halfway.

use std::fs;
use std::io;
use std::path::Path;
use std::process::id;

/// Writes the whole file or, when anything fails, leaves the old one as it was.
pub fn replace_file(path: &Path, text: &str) -> io::Result<()> {
    // Renaming would replace a link by a file and leave what it links to as it was.
    let path = if path.is_symlink() {
        fs::canonicalize(path)?
    } else {
        path.to_path_buf()
    };
    // Renaming replaces the old file in one step, so a full disk can't leave half a file.
    // The number is this run's own, because two runs can write at the same time.
    let mut unfinished = path.clone().into_os_string();
    unfinished.push(format!(".{}.tmp", id()));
    let result = fs::write(&unfinished, text).and_then(|()| fs::rename(&unfinished, &path));
    if result.is_err() {
        // It may not exist, and the first error is the one to report.
        let _ = fs::remove_file(&unfinished);
    }
    result
}

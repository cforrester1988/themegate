//! Writes a file in the user's project so that nothing can be lost halfway.

use std::fs;
use std::io;
use std::path::Path;

/// Writes the whole file or, when anything fails, leaves the old one as it was.
pub fn replace_file(path: &Path, text: &str) -> io::Result<()> {
    // Renaming replaces the old file in one step, so a full disk can't leave half a file.
    let mut unfinished = path.as_os_str().to_owned();
    unfinished.push(".tmp");
    let result = fs::write(&unfinished, text).and_then(|()| fs::rename(&unfinished, path));
    if result.is_err() {
        // It may not exist, and the first error is the one to report.
        let _ = fs::remove_file(&unfinished);
    }
    result
}

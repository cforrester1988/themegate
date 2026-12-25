//! Finds the theme files that Shopify's library couldn't read. It leaves them out
//! without a word, so this looks for the same files and compares.

use std::collections::HashSet;
use std::path::Path;

use theme_check::path::file_uri;
use theme_check::path::normalize;

use crate::core::project::all_files::find_all_files;
use crate::core::project::all_files::path_in;
use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::shopify::ignored_files::IgnoredFiles;

/// `read_uris` are the addresses of the files that the library read.
pub fn find_unread_files(
    theme_root: &Path,
    read_uris: &[String],
    ignored: &IgnoredFiles,
) -> Vec<Problem> {
    let found = find_all_files(theme_root);
    let read: HashSet<&String> = read_uris.iter().collect();
    let mut problems = Vec::new();
    for (folder, reason) in found.unreadable_folders {
        if !ignores_all_in(&folder, ignored) {
            problems.push(Problem::unreadable(&folder, &reason));
        }
    }
    for file in found.files {
        // Written as the library writes it, which takes `%20` in a name for a space.
        let uri = normalize(&file_uri(&theme_root.join(&file).to_string_lossy()));
        if read.contains(&uri) || ignored.contains(&file) {
            continue;
        }
        let reason = match read_text(theme_root, &file) {
            Err(reason) => reason,
            Ok(_) => "it changed during the check".to_string(),
        };
        problems.push(Problem::unreadable(&file, &reason));
    }
    problems
}

/// Whether the config ignores whatever is in the folder. Nobody can see what that
/// is, so this asks for files that could be there, in the folder and one deeper.
/// A pattern such as `vendor` matches the folder but none of its files.
fn ignores_all_in(folder: &str, ignored: &IgnoredFiles) -> bool {
    ["_.liquid", "_.json", "_/_.liquid", "_/_.json"]
        .iter()
        .all(|file| ignored.contains(&path_in(folder, file)))
}

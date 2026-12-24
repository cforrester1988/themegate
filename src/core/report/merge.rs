//! Puts the report on one extension into the one on its app.

use std::path::Path;

use crate::core::report::CheckedExtension;
use crate::core::report::Coverage;
use crate::core::report::Report;

impl Report {
    /// `folder` is the extension's path from the app's folder. Every path in the
    /// extension's report gets it in front.
    pub fn add_extension(&mut self, folder: &str, root: &Path, extension: Report) {
        // The config's `root` can be a folder inside the extension.
        let inside = extension.theme_root.strip_prefix(root);
        let inside = inside.map_or(String::new(), |inside| {
            inside.to_string_lossy().into_owned()
        });
        let files_folder = path_in(folder, &inside);

        self.extensions
            .get_or_insert_default()
            .push(CheckedExtension {
                path: folder.to_string(),
                files: extension.files.len(),
            });
        for file in extension.files {
            self.files.push(path_in(&files_folder, &file));
        }
        for mut finding in extension.findings {
            finding.place.path = path_in(&files_folder, &finding.place.path);
            self.findings.push(finding);
        }
        for mut coverage in extension.coverage {
            for place in &mut coverage.unread_code {
                place.path = path_in(&files_folder, &place.path);
            }
            self.add_coverage(coverage);
        }
        for mut problem in extension.problems {
            // The message names files by their path in the extension.
            problem.message = format!("In {files_folder}: {}", problem.message);
            problem.path = problem.path.map(|path| path_in(&files_folder, &path));
            self.problems.push(problem);
        }
        self.custom_checks_skipped |= extension.custom_checks_skipped;
    }

    fn add_coverage(&mut self, new: Coverage) {
        let mut known = self.coverage.iter_mut();
        let Some(coverage) = known.find(|coverage| coverage.check == new.check) else {
            self.coverage.push(new);
            return;
        };
        coverage.checked += new.checked;
        for (reason, count) in new.unchecked {
            *coverage.unchecked.entry(reason).or_default() += count;
        }
        coverage.unread_code.extend(new.unread_code);
    }
}

/// `path` can be empty or `.` for the folder itself.
fn path_in(folder: &str, path: &str) -> String {
    match (folder, path) {
        (folder, "" | ".") => folder.to_string(),
        (".", path) => path.to_string(),
        (folder, path) => format!("{folder}/{path}"),
    }
}

//! Puts the report on one extension into the one on its app.

use std::path::Path;

use crate::core::report::CheckedExtension;
use crate::core::report::Coverage;
use crate::core::report::Report;
use crate::core::report::problem::ProblemCode;

impl Report {
    /// `folder` is the extension's path from the app's folder, and `root` its full path. Every
    /// path in the extension's report gets the first in front.
    ///
    /// Shopify's rules look at all files below a folder. When one of the `others`, also paths
    /// from the app's folder, is inside this extension, its files have their own report.
    pub fn add_extension(
        &mut self,
        folder: &str,
        root: &Path,
        mut extension: Report,
        others: &[&String],
    ) {
        // The config's `root` can be a folder inside the extension.
        let inside = extension.theme_root.strip_prefix(root);
        let inside = inside.map_or(String::new(), |inside| {
            inside.to_string_lossy().into_owned()
        });
        let files_folder = path_in(folder, &inside);
        extension.put_paths_in(folder, &files_folder);
        for other in others {
            if folder == "." || other.starts_with(&format!("{folder}/")) {
                extension.leave_out_files_in(other);
            }
        }

        self.extensions
            .get_or_insert_default()
            .push(CheckedExtension {
                path: folder.to_string(),
                files: extension.files.len(),
            });
        self.files.extend(extension.files);
        self.findings.extend(extension.findings);
        self.problems.extend(extension.problems);
        for coverage in extension.coverage {
            self.add_coverage(coverage);
        }
        self.unclear_arguments.extend(extension.unclear_arguments);
        self.custom_checks_skipped |= extension.custom_checks_skipped;
        self.has_newest_list |= extension.has_newest_list;
    }

    fn put_paths_in(&mut self, folder: &str, files_folder: &str) {
        for file in &mut self.files {
            *file = path_in(files_folder, file);
        }
        for finding in &mut self.findings {
            finding.place.path = path_in(files_folder, &finding.place.path);
        }
        for coverage in &mut self.coverage {
            for place in &mut coverage.unread_code {
                place.path = path_in(files_folder, &place.path);
            }
        }
        for place in &mut self.unclear_arguments {
            place.path = path_in(files_folder, &place.path);
        }
        for problem in &mut self.problems {
            // The config names definitions files by their path from its own folder.
            let start = match problem.code {
                ProblemCode::BadDefinitions => folder,
                _ => files_folder,
            };
            // The message names files by their path in the extension.
            problem.message = format!("In {start}: {}", problem.message);
            problem.path = problem.path.as_ref().map(|path| path_in(start, path));
        }
    }

    /// Our own checks count only what's in the extension's own folders, so what they counted
    /// stays right.
    fn leave_out_files_in(&mut self, folder: &str) {
        let is_outside = |path: &str| !path.starts_with(&format!("{folder}/"));
        self.files.retain(|file| is_outside(file));
        self.findings
            .retain(|finding| is_outside(&finding.place.path));
        self.problems
            .retain(|problem| problem.path.as_deref().is_none_or(is_outside));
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

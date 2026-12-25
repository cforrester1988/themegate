//! Writes the HTML of a run to a folder, one file for each section and layout, so that any
//! diff tool can compare two runs.
//!
//! The folder has a list of the files that gate made. gate deletes and replaces only those, and
//! refuses a folder with anything else in it.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

const LIST: &str = ".gate-render";
const FIRST_LINE: &str = "Files made by gate render --output, which replaces them on its next run";

pub struct OutputFolder {
    folder: PathBuf,
    /// The files that an earlier run made, by their path in the folder.
    made_before: BTreeSet<String>,
}

impl OutputFolder {
    /// The problem says why nothing can be written there.
    pub fn open(folder: &Path) -> Result<OutputFolder, Problem> {
        let cannot_read = |error: io::Error| cannot_use(folder, &error.to_string());
        let mut found = BTreeSet::new();
        if folder.exists() {
            add_files(folder, "", &mut found).map_err(cannot_read)?;
        } else if folder.is_symlink() {
            return Err(cannot_use(
                folder,
                "it's a link to a folder that isn't there",
            ));
        }
        // Writing through it would change a file somewhere else.
        if folder.join(LIST).is_symlink() {
            let reason = format!("its {LIST} is a link, which gate didn't make");
            return Err(cannot_use(folder, &reason));
        }
        let list = if found.contains(LIST) {
            fs::read_to_string(folder.join(LIST)).map_err(cannot_read)?
        } else {
            String::new()
        };
        let mut lines = list.lines();
        let mut listed = BTreeSet::new();
        // Somebody else may have a file with that name.
        if lines.next() == Some(FIRST_LINE) {
            found.remove(LIST);
            listed.extend(lines);
        }
        let mut others = found.iter().filter(|file| !listed.contains(file.as_str()));
        if let Some(other) = others.next() {
            let reason = format!(
                "it has {other}, which gate didn't make. Name a new or empty folder, or one that \
                 `gate render --output` has made"
            );
            return Err(cannot_use(folder, &reason));
        }
        Ok(OutputFolder {
            folder: folder.to_path_buf(),
            made_before: found,
        })
    }

    /// `files` have their path in the folder and their text.
    pub fn write(&self, files: &[(String, String)]) -> Result<(), Problem> {
        self.replace_files(files)
            .map_err(|error| cannot_use(&self.folder, &error.to_string()))
    }

    fn replace_files(&self, files: &[(String, String)]) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let new: BTreeSet<String> = files.iter().map(|(path, _)| path.clone()).collect();
        // First, so that gate still knows its files when it's stopped halfway.
        self.write_list(&(&new | &self.made_before))?;
        for path in &self.made_before {
            fs::remove_file(self.folder.join(path))?;
        }
        for (path, text) in files {
            let file = self.folder.join(path);
            if let Some(parent) = file.parent() {
                fs::create_dir_all(parent)?;
            }
            // It fails when somebody else has made this file since `open`.
            fs::File::create_new(&file)?.write_all(text.as_bytes())?;
        }
        for path in &self.made_before {
            self.remove_empty_folders(path);
        }
        self.write_list(&new)
    }

    fn write_list(&self, files: &BTreeSet<String>) -> io::Result<()> {
        let mut text = format!("{FIRST_LINE}\n");
        for file in files {
            text.push_str(&format!("{file}\n"));
        }
        fs::write(self.folder.join(LIST), text)
    }

    /// Those around a file that is gone now.
    fn remove_empty_folders(&self, path: &str) {
        let mut folder = Path::new(path).parent();
        while let Some(inner) = folder.filter(|inner| !inner.as_os_str().is_empty()) {
            // It fails for one that still has something in it, and that one stays.
            if fs::remove_dir(self.folder.join(inner)).is_err() {
                break;
            }
            folder = inner.parent();
        }
    }
}

/// `inner` is the path of the folder in `root`, and empty for that one itself. A link counts as
/// a file, because gate makes none.
fn add_files(root: &Path, inner: &str, found: &mut BTreeSet<String>) -> io::Result<()> {
    for entry in fs::read_dir(root.join(inner))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if inner.is_empty() {
            name
        } else {
            format!("{inner}/{name}")
        };
        if entry.file_type()?.is_dir() {
            add_files(root, &path, found)?;
        } else {
            found.insert(path);
        }
    }
    Ok(())
}

fn cannot_use(folder: &Path, reason: &str) -> Problem {
    let message = format!("gate can't write to {}: {reason}", folder.display());
    Problem::new(ProblemCode::BadOutput, message)
}

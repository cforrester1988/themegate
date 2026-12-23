//! Reads and writes the baseline file. docs/baseline.md describes it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::core::baseline::Baseline;
use crate::core::error::Error;
use crate::core::project::replace_file::replace_file;
use crate::core::report::fingerprint::Fingerprint;

const VERSION: u32 = 1;

#[derive(Deserialize)]
struct BaselineFile {
    findings: Vec<Entry>,
}

/// One line of the file.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Entry {
    path: String,
    check: String,
    message: String,
    code_hash: String,
    count: usize,
}

/// Only the version, so a file from a newer gate isn't blamed for its other fields.
#[derive(Deserialize)]
struct VersionOnly {
    version: u32,
}

impl Baseline {
    /// Beside `.theme-check.yml`, whose `root` can point to a folder that a build
    /// makes again each time.
    pub fn path_in(folder: &Path) -> PathBuf {
        folder.join(".themegate-baseline.json")
    }

    /// Nothing when there's no such file. One that can't be used is an error, because
    /// it says nothing about what was accepted.
    pub fn read(folder: &Path) -> Result<Option<Baseline>, Error> {
        let path = Baseline::path_in(folder);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if path.is_symlink() {
                    return Err(unusable(&path, "it links to a file that isn't there"));
                }
                return Ok(None);
            }
            Err(error) => return Err(unusable(&path, &error.to_string())),
        };
        parse(&text)
            .map(Some)
            .map_err(|reason| unusable(&path, &reason))
    }

    /// Writes the whole file or, when anything fails, leaves the old one as it was.
    pub fn write(&self, folder: &Path) -> Result<(), Error> {
        let path = Baseline::path_in(folder);
        self.to_text()
            .map_err(io::Error::from)
            .and_then(|text| replace_file(&path, &text))
            .map_err(|error| Error::new(format!("Can't write {}: {error}", path.display())))
    }

    /// One finding per line and always in the same order, so Git can merge the file.
    fn to_text(&self) -> serde_json::Result<String> {
        let mut lines = Vec::new();
        for (fingerprint, count) in &self.accepted {
            let entry = Entry {
                path: fingerprint.path.clone(),
                check: fingerprint.check.clone(),
                message: fingerprint.message.clone(),
                code_hash: fingerprint.code_hash.clone(),
                count: *count,
            };
            lines.push(format!("\n    {}", serde_json::to_string(&entry)?));
        }
        let lines = lines.join(",");
        Ok(format!(
            "{{\n  \"version\": {VERSION},\n  \"findings\": [{lines}\n  ]\n}}\n"
        ))
    }
}

/// An error is the reason why the text can't be used.
fn parse(text: &str) -> Result<Baseline, String> {
    let found: VersionOnly = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if found.version != VERSION {
        return Err(format!(
            "it has format version {}, and this version of gate reads version {VERSION}. A newer gate \
             can read it",
            found.version
        ));
    }
    let file: BaselineFile = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let mut accepted: BTreeMap<Fingerprint, usize> = BTreeMap::new();
    for entry in file.findings {
        let fingerprint = Fingerprint {
            path: entry.path,
            check: entry.check,
            message: entry.message,
            code_hash: entry.code_hash,
        };
        // Two entries can be the same after a merge. Adding them up would accept
        // more than either branch did.
        let count = accepted.entry(fingerprint).or_default();
        *count = entry.count.max(*count);
    }
    Ok(Baseline { accepted })
}

fn unusable(path: &Path, reason: &str) -> Error {
    Error::new(format!(
        "The baseline {} can't be used. Get a good copy back from Git, or delete the file and \
         run `gate baseline write`, which accepts everything that's found then. The reason: \
         {reason}",
        path.display()
    ))
}

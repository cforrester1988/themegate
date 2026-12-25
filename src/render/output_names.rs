//! Names the HTML files of a run: a folder for each template, with its sections, its layout and
//! the sections of that layout.

use std::collections::BTreeSet;

use crate::core::page::PartKind;
use crate::core::page::PlacedPart;
use crate::core::report::fingerprint::hash;

/// In bytes. Linux, macOS and Windows allow 255, and `.html` or a number can follow.
const LONGEST_NAME: usize = 200;

/// Gives each part of the pages a path that no other one has.
#[derive(Default)]
pub struct OutputNames {
    /// In small letters, because `Main` and `main` are the same file on Windows and macOS.
    taken: BTreeSet<String>,
}

impl OutputNames {
    /// Such as `templates/index.json/sections/header-group/logo.html`. `language` is nothing for
    /// the usual one.
    pub fn name_for(&mut self, part: &PlacedPart, language: Option<&str>) -> String {
        let mut path = path_of(part);
        if let Some(language) = language {
            path = format!("languages/{}/{path}", file_name_for(language));
        }
        let mut name = format!("{path}.html");
        let mut number = 1;
        while !self.taken.insert(name.to_lowercase()) {
            number += 1;
            name = format!("{path}-{number}.html");
        }
        name
    }
}

/// Without `.html`.
fn path_of(part: &PlacedPart) -> String {
    let file = part.file.trim_end_matches(".liquid");
    let name = part.name.as_deref();
    let (path, name) = match (&part.page, part.kind) {
        (None, _) | (_, PartKind::UnusedSection) => (format!("unused/{file}"), None),
        // With its `.liquid`, so that it's beside the folder of its page.
        (Some(page), PartKind::Template) => (page.clone(), None),
        (Some(page), PartKind::Section) if *page == part.file => (page.clone(), name),
        // A layout, or a section by itself, or one of a group such as `header-group.json`.
        (Some(page), _) => match file.strip_suffix(".json") {
            Some(group) => (format!("{page}/{group}"), name),
            None => (format!("{page}/{file}"), None),
        },
    };
    let folders = path.split('/').chain(name);
    let mut names: Vec<String> = folders.map(file_name_for).collect();
    // In a folder of its own, so that the usual pages are easy to tell from the others.
    if let Some(state) = part.state {
        names.splice(..0, ["states".to_string(), state.name.to_string()]);
    }
    names.join("/")
}

/// A name that is allowed for a file or folder, and never leads out of the folder it's in.
fn file_name_for(text: &str) -> String {
    let name = encoded(text);
    if name.trim_start_matches('.').is_empty() {
        return name.replace('.', "%2E");
    }
    if name.len() <= LONGEST_NAME {
        return name;
    }
    let start = &name[..LONGEST_NAME - 17];
    format!("{start}-{}", hash(text))
}

/// Writes what isn't allowed in file names everywhere as `%2F` and so on.
fn encoded(text: &str) -> String {
    let mut result = String::new();
    for letter in text.chars() {
        if letter.is_ascii_alphanumeric() || "-_.".contains(letter) {
            result.push(letter);
        } else {
            let mut bytes = [0; 4];
            for byte in letter.encode_utf8(&mut bytes).bytes() {
                result.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::file_name_for;

    #[test]
    fn odd_names_stay_in_their_folder_and_are_short_enough() {
        assert_eq!(file_name_for(".."), "%2E%2E");
        assert_eq!(file_name_for("../a"), "..%2Fa");
        let (long, other) = ("é".repeat(120), "é".repeat(121));
        assert_eq!(file_name_for(&long).len(), 200);
        assert_ne!(file_name_for(&long), file_name_for(&other));
    }
}

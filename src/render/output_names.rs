//! Names the HTML files of a run: a folder for each template, with its sections, its layout and
//! the sections of that layout.

use std::collections::BTreeSet;

use crate::core::page::PartKind;
use crate::core::page::PlacedPart;

/// Gives each part of the pages a path that no other one has.
#[derive(Default)]
pub struct OutputNames {
    /// In small letters, because `Main` and `main` are the same file on Windows and macOS.
    taken: BTreeSet<String>,
}

impl OutputNames {
    /// Such as `templates/index.json/sections/header-group/logo.html`.
    pub fn name_for(&mut self, part: &PlacedPart) -> String {
        let path = path_of(part);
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
    match name {
        Some(name) => format!("{}/{}", encoded(&path, "/"), encoded(name, "")),
        None => encoded(&path, "/"),
    }
}

/// Writes what isn't allowed in file names everywhere as `%2F` and so on. `kept` are more
/// letters that stay.
fn encoded(text: &str, kept: &str) -> String {
    let mut result = String::new();
    for letter in text.chars() {
        if letter.is_ascii_alphanumeric() || "-_.".contains(letter) || kept.contains(letter) {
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

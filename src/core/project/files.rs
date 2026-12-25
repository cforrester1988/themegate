//! Finds the theme's Liquid files, JSON templates and section groups on disk, also those
//! the config ignores: an ignored Liquid file can still pass a value to another one.

use std::fs;
use std::io;
use std::path::Path;

use crate::core::report::problem::Problem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Layout,
    Template,
    Section,
    Block,
    Snippet,
}

#[derive(Clone, Debug)]
pub struct LiquidPath {
    /// Relative to the theme's root, such as `snippets/price.liquid`.
    pub path: String,
    /// What other files call it, such as `price`.
    pub name: String,
    pub kind: FileKind,
}

/// Templates can be one folder deeper, as in `templates/customers`. Shopify
/// doesn't use a file that is deeper in any of the other folders.
const FOLDERS: [(&str, FileKind); 7] = [
    ("layout", FileKind::Layout),
    ("templates", FileKind::Template),
    ("templates/customers", FileKind::Template),
    ("templates/metaobject", FileKind::Template),
    ("sections", FileKind::Section),
    ("blocks", FileKind::Block),
    ("snippets", FileKind::Snippet),
];

/// The folders where nothing but Shopify's rules and the reading of settings and texts looks.
const OTHER_FOLDERS: [&str; 3] = ["assets", "config", "locales"];

/// Every folder of a theme in which a check opens files. `--watch` looks in the same ones, so a
/// folder that is added above is watched too.
pub fn theme_folders() -> Vec<&'static str> {
    let folders = FOLDERS.iter().map(|(folder, _)| *folder);
    folders.chain(OTHER_FOLDERS).collect()
}

/// The problem says which folder can't be read.
pub fn list_liquid_files(theme_root: &Path) -> Result<Vec<LiquidPath>, Problem> {
    let mut files = Vec::new();
    for (folder, _) in FOLDERS {
        let names = file_names(&theme_root.join(folder))
            .map_err(|error| Problem::unreadable(folder, &error.to_string()))?;
        for name in names {
            files.extend(liquid_path(&format!("{folder}/{name}")));
        }
    }
    Ok(files)
}

/// The paths of the JSON templates and section groups, which hold the settings of sections.
pub fn list_json_files(theme_root: &Path) -> Result<Vec<String>, Problem> {
    let mut paths = Vec::new();
    for (folder, kind) in FOLDERS {
        if !matches!(kind, FileKind::Template | FileKind::Section) {
            continue;
        }
        let names = file_names(&theme_root.join(folder))
            .map_err(|error| Problem::unreadable(folder, &error.to_string()))?;
        let names = names.iter();
        let names = names.filter(|name| name.ends_with(".json") && !name.starts_with('.'));
        paths.extend(names.map(|name| format!("{folder}/{name}")));
    }
    Ok(paths)
}

/// Nothing when the path isn't that of a Liquid file which Shopify uses.
pub fn liquid_path(path: &str) -> Option<LiquidPath> {
    let (folder, file_name) = path.rsplit_once('/')?;
    let (_, kind) = FOLDERS.iter().find(|(name, _)| *name == folder)?;
    let name = file_name.strip_suffix(".liquid")?;
    // Shopify's checks skip hidden files too.
    if name.starts_with('.') {
        return None;
    }
    Some(LiquidPath {
        path: path.to_string(),
        name: name.to_string(),
        kind: *kind,
    })
}

/// The text of one of the theme's files, or why it can't be read. Broken
/// characters are replaced, as Shopify's library does.
pub fn read_text(theme_root: &Path, path: &str) -> Result<String, String> {
    let bytes = fs::read(theme_root.join(path)).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => "the file is missing".to_string(),
        _ => error.to_string(),
    })?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// The names in a folder, sorted. A folder that doesn't exist has none.
pub fn file_names(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut names = Vec::new();
    for entry in entries {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

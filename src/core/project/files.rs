//! Lists the theme's Liquid files. Our checks need all of them, also those the
//! config ignores: an ignored file can still pass a value to another one.

use std::fs;
use std::io;
use std::path::Path;

use crate::core::error::Error;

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

pub fn list_liquid_files(theme_root: &Path) -> Result<Vec<LiquidPath>, Error> {
    let mut files = Vec::new();
    for (folder, _) in FOLDERS {
        let names = file_names(&theme_root.join(folder))
            .map_err(|error| Error::new(format!("The folder {folder} can't be read: {error}")))?;
        for name in names {
            files.extend(liquid_path(&format!("{folder}/{name}")));
        }
    }
    Ok(files)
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

/// The names in a folder, sorted. A folder that doesn't exist has none.
fn file_names(folder: &Path) -> io::Result<Vec<String>> {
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

//! Tells whether a folder holds a theme.

pub mod files;

use std::fs;
use std::path::{Path, PathBuf};

use crate::core::error::Error;

/// The folders that Shopify's CLI looks for to recognise a theme.
const THEME_FOLDERS: [&str; 3] = ["config", "layout", "templates"];

/// The absolute path of a folder that is worth checking. That is a theme, or a
/// folder with a config, whose `root` can point to a theme somewhere else.
/// Any other folder is refused before all the files in it are searched.
pub fn find_folder(path: &Path) -> Result<PathBuf, Error> {
    let folder = match fs::canonicalize(path) {
        Ok(folder) if folder.is_dir() => folder,
        _ => {
            return Err(Error::new(format!(
                "There's no folder at {}",
                path.display()
            )));
        }
    };
    if !folder.join(".theme-check.yml").exists() {
        expect_theme(&folder, &folder)?;
    }
    Ok(folder)
}

/// An error that says what `folder` is instead, unless there's a theme at
/// `theme_root`, which is the folder itself or where its config's `root` points.
pub fn expect_theme(folder: &Path, theme_root: &Path) -> Result<(), Error> {
    if THEME_FOLDERS
        .iter()
        .all(|name| theme_root.join(name).is_dir())
    {
        return Ok(());
    }
    if has_app_file(folder) || has_app_file(theme_root) {
        return Err(Error::new(format!(
            "{} belongs to a Shopify app. gate checks themes; apps aren't supported yet",
            folder.display()
        )));
    }
    Err(Error::new(format!(
        "{} isn't a theme: a theme has the folders config, layout and templates",
        theme_root.display()
    )))
}

/// Whether the folder holds an app's or an extension's own file. An app can have
/// several, such as `shopify.app.staging.toml`.
fn has_app_file(folder: &Path) -> bool {
    let Ok(entries) = fs::read_dir(folder) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_app = name.starts_with("shopify.app.") || name.starts_with("shopify.extension.");
        is_app && name.ends_with(".toml")
    })
}

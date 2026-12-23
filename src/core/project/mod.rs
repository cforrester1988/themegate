//! Finds the theme that a command was pointed at.

use std::fs;
use std::path::{Path, PathBuf};

use crate::core::error::Error;
use crate::core::shopify::config;
use crate::core::shopify::config::ThemeConfig;

/// The folders that Shopify's CLI looks for to recognise a theme.
const THEME_FOLDERS: [&str; 3] = ["config", "layout", "templates"];

pub struct Theme {
    /// The folder the command was pointed at, as an absolute path.
    pub folder: PathBuf,
    pub config: ThemeConfig,
}

pub fn find_theme(path: &Path) -> Result<Theme, Error> {
    let folder = match fs::canonicalize(path) {
        Ok(folder) if folder.is_dir() => folder,
        _ => {
            return Err(Error::new(format!(
                "There's no folder at {}",
                path.display()
            )));
        }
    };

    let config = config::read_config(&folder)?;
    if has_theme_folders(&config.theme_root) {
        return Ok(Theme { folder, config });
    }
    if has_app_file(&folder) {
        return Err(Error::new(format!(
            "{} belongs to a Shopify app. gate checks themes; apps aren't supported yet",
            folder.display()
        )));
    }
    Err(Error::new(format!(
        "{} isn't a theme: a theme has the folders config, layout and templates",
        config.theme_root.display()
    )))
}

fn has_theme_folders(root: &Path) -> bool {
    THEME_FOLDERS.iter().all(|name| root.join(name).is_dir())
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

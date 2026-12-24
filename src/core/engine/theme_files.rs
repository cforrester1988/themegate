//! Collects what the engine needs from a theme's folder: its Liquid, its assets and its
//! texts. The engine itself never reads a file (AR8).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;
use serde_json::Map;

use super::Shared;
use super::store::Store;
use super::translations::read_translations;
use super::translations::unreadable;
use crate::core::objects::list::ObjectList;
use crate::core::project::files::file_names;
use crate::core::project::files::list_liquid_files;
use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

/// By the asset's name. Nothing for one that Liquid makes, such as `theme.css.liquid`,
/// because its text isn't known.
pub type Assets = BTreeMap<String, Option<String>>;

/// The assets whose text can be put into a page.
const PRINTABLE: [&str; 3] = [".svg", ".js", ".css"];

/// The part of an entry in Shopify's `tags.json` that is needed here.
#[derive(Deserialize)]
struct Tag {
    name: String,
}

/// `list_folder` is the one with Shopify's list, and `list` what it says.
pub fn read_theme(
    theme_root: &Path,
    list_folder: &Path,
    list: &ObjectList,
    data: Store,
) -> Result<Shared, Problem> {
    let mut files = BTreeMap::new();
    for file in list_liquid_files(theme_root)? {
        let text =
            read_text(theme_root, &file.path).map_err(|reason| unreadable(&file.path, &reason))?;
        files.insert(file.path, text);
    }
    let assets =
        read_assets(theme_root).map_err(|error| unreadable("assets", &error.to_string()))?;
    Ok(Shared {
        translations: read_translations(theme_root, list_folder, &files)?,
        files,
        assets,
        data,
        settings: Map::new(),
        theme_blocks: BTreeMap::new(),
        shopify_filters: list.filter_names(),
        shopify_tags: read_tag_names(&list_folder.join("tags.json"))?,
    })
}

fn read_tag_names(file: &Path) -> Result<Vec<String>, Problem> {
    let cannot = |reason: String| {
        let message = format!("{} can't be read: {reason}", file.display());
        Problem::new(ProblemCode::NoObjectList, message)
    };
    let text = fs::read_to_string(file).map_err(|error| cannot(error.to_string()))?;
    let tags: Vec<Tag> = serde_json::from_str(&text).map_err(|error| cannot(error.to_string()))?;
    Ok(tags.into_iter().map(|tag| tag.name).collect())
}

fn read_assets(theme_root: &Path) -> io::Result<Assets> {
    let folder = theme_root.join("assets");
    let mut assets = Assets::new();
    for name in file_names(&folder)? {
        if let Some(made) = name.strip_suffix(".liquid") {
            assets.insert(made.to_string(), None);
        } else if PRINTABLE.iter().any(|ending| name.ends_with(ending)) {
            let text = fs::read(folder.join(&name))?;
            assets.insert(name, Some(String::from_utf8_lossy(&text).into_owned()));
        } else {
            // Only the name of the others is needed.
            assets.insert(name, Some(String::new()));
        }
    }
    Ok(assets)
}

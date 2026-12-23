//! Reads the files in which Shopify describes its objects and filters. Its library
//! adds the names that the files leave out, such as the filter `t`.

use std::fs;
use std::path::Path;

use serde_json::Map;
use serde_json::Value;
use theme_check::docset::ThemeDocset;

pub struct Docset {
    pub objects: Vec<Value>,
    pub filters: Vec<Value>,
}

/// `folder` holds `objects.json` and `filters.json`. That's Shopify's saved copy, or
/// a downloaded one for the tests.
pub fn read_docset(folder: &Path) -> Result<Docset, String> {
    let objects = read_entries(&folder.join("objects.json"))?;
    let filters = read_entries(&folder.join("filters.json"))?;
    Ok(complete(objects, filters))
}

pub fn complete(objects: Vec<Value>, filters: Vec<Value>) -> Docset {
    let docset = ThemeDocset::augmented(filters, objects, Vec::new(), Map::new());
    Docset {
        objects: docset.objects,
        filters: docset.filters,
    }
}

fn read_entries(file: &Path) -> Result<Vec<Value>, String> {
    let text = fs::read_to_string(file)
        .map_err(|error| format!("{} can't be read: {error}", file.display()))?;
    let entries: Vec<Value> = serde_json::from_str(&text)
        .map_err(|error| format!("{} isn't a list in JSON: {error}", file.display()))?;
    if entries.is_empty() {
        return Err(format!("{} is empty", file.display()));
    }
    Ok(entries)
}

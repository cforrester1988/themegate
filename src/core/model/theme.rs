//! What our checks know about a theme, put together from all of its files.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use crate::core::error::Error;
use crate::core::model::meanings::find_meanings;
use crate::core::model::setting_reads::SettingRead;
use crate::core::model::setting_reads::find_setting_reads;
use crate::core::model::settings::Settings;
#[cfg(test)]
use crate::core::project::files::liquid_path;
use crate::core::project::files::list_liquid_files;
use crate::core::report::Place;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::liquid_file::read_liquid_file;
use crate::core::shopify::schema::Schema;
use crate::core::shopify::schema::Setting;
use crate::core::shopify::schema::read_theme_settings;
use crate::core::shopify::silencing::SilencedRange;
use crate::core::shopify::source_text::SourceText;

const SETTINGS_SCHEMA: &str = "config/settings_schema.json";

pub struct ThemeModel {
    pub settings: Settings,
    pub setting_reads: Vec<SettingRead>,
    /// By path, where the comments in a file silence a check.
    silenced: HashMap<String, Vec<SilencedRange>>,
    pub broken_schemas: Vec<BrokenSchema>,
    /// Code that can leave reads unchecked, though none of Shopify's rules reports it.
    pub unnoticed_code: Vec<Place>,
}

/// A schema that can't be read, so the settings in it are unknown.
pub struct BrokenSchema {
    pub path: String,
    pub reason: String,
    /// Whether only the file itself uses the settings. All files use the theme's.
    pub is_for_one_file: bool,
}

impl ThemeModel {
    pub fn is_silenced(&self, check: &str, place: &Place) -> bool {
        let ranges = self.silenced.get(&place.path);
        ranges.is_some_and(|ranges| ranges.iter().any(|range| range.covers(check, place)))
    }
}

/// Fails when a Liquid file can't be read, because any file can change what the
/// others mean: it can render them and pass its own values.
pub fn read_theme(theme_root: &Path) -> Result<ThemeModel, Error> {
    let mut files = Vec::new();
    for file in list_liquid_files(theme_root)? {
        let text = read_text(theme_root, &file.path)
            .map_err(|reason| Error::new(format!("{} can't be read: {reason}", file.path)))?;
        files.push(read_liquid_file(file, text));
    }

    Ok(build_model(files, read_settings_schema(theme_root)))
}

/// `theme_settings` holds the reason when they can't be read.
fn build_model(files: Vec<LiquidFile>, theme_settings: Result<Vec<Setting>, String>) -> ThemeModel {
    let mut broken_schemas: Vec<BrokenSchema> = files.iter().filter_map(broken_schema_of).collect();
    if let Err(reason) = &theme_settings {
        broken_schemas.push(BrokenSchema {
            path: SETTINGS_SCHEMA.to_string(),
            reason: reason.clone(),
            is_for_one_file: false,
        });
    }

    let settings = Settings::new(theme_settings.ok(), &files);
    let mut setting_reads = Vec::new();
    let mut unnoticed_code = Vec::new();
    for (file, meanings) in files.iter().zip(find_meanings(&files)) {
        setting_reads.extend(find_setting_reads(file, &meanings, &settings));
        for span in &file.unnoticed_code {
            unnoticed_code.push(file.source.place(span.start, span.end));
        }
    }
    let silenced = files
        .into_iter()
        .map(|file| (file.source.path, file.silenced));
    ThemeModel {
        settings,
        setting_reads,
        silenced: silenced.collect(),
        broken_schemas,
        unnoticed_code,
    }
}

fn read_settings_schema(theme_root: &Path) -> Result<Vec<Setting>, String> {
    let text = read_text(theme_root, SETTINGS_SCHEMA)?;
    read_theme_settings(&SourceText::new(SETTINGS_SCHEMA, text))
}

/// Replaces broken characters, as Shopify's library does.
fn read_text(theme_root: &Path, path: &str) -> Result<String, String> {
    let bytes = fs::read(theme_root.join(path)).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => "the file is missing".to_string(),
        _ => error.to_string(),
    })?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn broken_schema_of(file: &LiquidFile) -> Option<BrokenSchema> {
    match &file.schema {
        // A file with a syntax error doesn't stop the run from being finished:
        // one of Shopify's rules reports the error.
        Schema::Unreadable(reason) if !file.has_syntax_error => Some(BrokenSchema {
            path: file.source.path.clone(),
            reason: reason.clone(),
            is_for_one_file: true,
        }),
        _ => None,
    }
}

/// A theme for the tests of our checks, from pairs of a path and a text.
#[cfg(test)]
pub fn theme_of(texts: &[(&str, &str)]) -> ThemeModel {
    let mut files = Vec::new();
    let mut theme_settings = Err("the file is missing".to_string());
    for (path, text) in texts {
        if *path == SETTINGS_SCHEMA {
            theme_settings = read_theme_settings(&SourceText::new(path, text.to_string()));
        } else {
            files.push(read_liquid_file(
                liquid_path(path).unwrap(),
                text.to_string(),
            ));
        }
    }
    build_model(files, theme_settings)
}

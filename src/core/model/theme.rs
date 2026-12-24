//! What our checks know about a theme or an app's extension, put together from all of
//! its files.

use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;

#[cfg(test)]
use crate::core::model::definitions::Definitions;
use crate::core::model::json_reads::add_json_reads;
use crate::core::model::json_reads::add_unread_json;
use crate::core::model::meanings::find_meanings;
use crate::core::model::setting_reads::SettingRead;
use crate::core::model::setting_reads::find_setting_reads;
use crate::core::model::settings::Settings;
use crate::core::model::typing::context::Context;
#[cfg(test)]
use crate::core::model::typing::test_themes::reference_objects;
use crate::core::model::typing::theme_types::ThemeTypes;
use crate::core::model::typing::theme_types::TypeSources;
use crate::core::model::typing::theme_types::find_placed_reads;
#[cfg(test)]
use crate::core::project::files::liquid_path;
use crate::core::project::files::list_json_files;
use crate::core::project::files::list_liquid_files;
use crate::core::project::files::read_text;
use crate::core::report::Place;
use crate::core::report::problem::Problem;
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
    /// Nothing when no check that uses types is on, or Shopify's object list is missing.
    pub types: Option<ThemeTypes>,
    /// By path, where the comments in a file silence a check.
    silenced: HashMap<String, Vec<SilencedRange>>,
    pub broken_schemas: Vec<BrokenSchema>,
    /// Code that Shopify's parser can't read, so it can leave reads unchecked,
    /// and that no finding mentions.
    pub unread_code: Vec<Place>,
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
///
/// `reported_files` are those whose syntax error is among the findings already. Types are
/// only worked out when there are `sources` for them, because it takes time.
pub fn read_theme(
    theme_root: &Path,
    reported_files: &HashSet<String>,
    sources: Option<TypeSources>,
) -> Result<ThemeModel, Problem> {
    let theme_settings = Some(read_settings_schema(theme_root));
    read_model(theme_root, theme_settings, reported_files, sources)
}

/// The same for a theme app extension.
pub fn read_extension(
    root: &Path,
    reported_files: &HashSet<String>,
    sources: Option<TypeSources>,
) -> Result<ThemeModel, Problem> {
    read_model(root, None, reported_files, sources)
}

fn read_model(
    theme_root: &Path,
    theme_settings: Option<Result<Vec<Setting>, String>>,
    reported_files: &HashSet<String>,
    sources: Option<TypeSources>,
) -> Result<ThemeModel, Problem> {
    let files = read_liquid_files(theme_root)?;
    let has_types = sources.is_some();
    let mut model = build_model(files, theme_settings, reported_files, sources);
    if has_types {
        for path in list_json_files(theme_root)? {
            match read_text(theme_root, &path) {
                Ok(text) => add_json_reads(&mut model, &SourceText::new(&path, text)),
                // Unlike a Liquid file it can't change what the others mean. The part that
                // runs Shopify's rules has reported it, unless the config ignores it.
                Err(_) => add_unread_json(&mut model, &SourceText::new(&path, String::new())),
            }
        }
    }
    Ok(model)
}

pub fn read_liquid_files(theme_root: &Path) -> Result<Vec<LiquidFile>, Problem> {
    let mut files = Vec::new();
    for file in list_liquid_files(theme_root)? {
        let text = read_text(theme_root, &file.path)
            .map_err(|reason| Problem::unreadable(&file.path, &reason))?;
        files.push(read_liquid_file(file, text));
    }
    Ok(files)
}

/// `theme_settings` holds the reason when they can't be read, and nothing for an extension.
fn build_model(
    files: Vec<LiquidFile>,
    theme_settings: Option<Result<Vec<Setting>, String>>,
    reported_files: &HashSet<String>,
    sources: Option<TypeSources>,
) -> ThemeModel {
    let mut broken_schemas = Vec::new();
    if let Some(Err(reason)) = &theme_settings {
        broken_schemas.push(BrokenSchema {
            path: SETTINGS_SCHEMA.to_string(),
            reason: reason.clone(),
            is_for_one_file: false,
        });
    }

    let settings = match theme_settings {
        Some(theme_settings) => Settings::new(theme_settings.ok(), &files),
        None => Settings::of_extension(&files),
    };
    let mut setting_reads = Vec::new();
    let mut types = sources.map(ThemeTypes::new);
    let mut unread_code = Vec::new();
    for (file, meanings) in files.iter().zip(find_meanings(&files)) {
        setting_reads.extend(find_setting_reads(file, &meanings, &settings));
        if let Some(types) = &mut types {
            types.reads.extend(find_placed_reads(&Context {
                file,
                meanings: &meanings,
                settings: &settings,
                objects: &types.objects,
                definitions: &types.definitions,
            }));
        }
        // Such a finding already says that the file needs a look.
        let error_is_reported =
            file.syntax_error.is_some() && reported_files.contains(&file.source.path);
        if !error_is_reported {
            broken_schemas.extend(broken_schema_of(file));
            if let Some(span) = &file.syntax_error {
                unread_code.push(file.source.place(span.start, span.end));
            }
        }
        for span in &file.unread_code {
            unread_code.push(file.source.place(span.start, span.end));
        }
    }
    let silenced = files
        .into_iter()
        .map(|file| (file.source.path, file.silenced));
    ThemeModel {
        settings,
        setting_reads,
        types,
        silenced: silenced.collect(),
        broken_schemas,
        unread_code,
    }
}

pub fn read_settings_schema(theme_root: &Path) -> Result<Vec<Setting>, String> {
    let text = read_text(theme_root, SETTINGS_SCHEMA)?;
    read_theme_settings(&SourceText::new(SETTINGS_SCHEMA, text))
}

fn broken_schema_of(file: &LiquidFile) -> Option<BrokenSchema> {
    match &file.schema {
        Schema::Unreadable(reason) => Some(BrokenSchema {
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
    let (files, theme_settings) = files_of(texts);
    build_model(files, Some(theme_settings), &HashSet::new(), None)
}

/// The same for a theme app extension, with the types of all names.
#[cfg(test)]
pub fn extension_of(texts: &[(&str, &str)]) -> ThemeModel {
    let (files, _) = files_of(texts);
    let sources = TypeSources {
        objects: reference_objects(),
        definitions: Definitions::default(),
    };
    build_model(files, None, &HashSet::new(), Some(sources))
}

/// The same with the types of all names.
#[cfg(test)]
pub fn typed_theme_of(texts: &[(&str, &str)]) -> ThemeModel {
    theme_with_definitions(texts, Definitions::default())
}

/// The same with definitions of metafields.
#[cfg(test)]
pub fn theme_with_definitions(texts: &[(&str, &str)], definitions: Definitions) -> ThemeModel {
    let (files, theme_settings) = files_of(texts);
    let sources = TypeSources {
        objects: reference_objects(),
        definitions,
    };
    let mut model = build_model(files, Some(theme_settings), &HashSet::new(), Some(sources));
    for (path, text) in texts {
        if path.ends_with(".json") && *path != SETTINGS_SCHEMA {
            add_json_reads(&mut model, &SourceText::new(path, text.to_string()));
        }
    }
    model
}

/// The same files before the model is made from them.
#[cfg(test)]
pub fn files_of(texts: &[(&str, &str)]) -> (Vec<LiquidFile>, Result<Vec<Setting>, String>) {
    let mut files = Vec::new();
    let mut theme_settings = Err("the file is missing".to_string());
    for (path, text) in texts {
        if *path == SETTINGS_SCHEMA {
            theme_settings = read_theme_settings(&SourceText::new(path, text.to_string()));
        } else if path.ends_with(".liquid") {
            files.push(read_liquid_file(
                liquid_path(path).unwrap(),
                text.to_string(),
            ));
        }
    }
    (files, theme_settings)
}

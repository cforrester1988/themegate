//! What our checks know about a theme or an app's extension, put together from all of
//! its files.

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

use crate::core::model::code_in_settings::CodeInSetting;
use crate::core::model::code_in_settings::SETTINGS_DATA;
use crate::core::model::code_in_settings::find_code_in_settings;
use crate::core::model::code_in_settings::schemas_of;
#[cfg(test)]
use crate::core::model::definitions::Definitions;
use crate::core::model::json_reads::JsonFile;
use crate::core::model::json_reads::add_json_reads;
use crate::core::model::meanings::Meanings;
use crate::core::model::meanings::find_meanings;
use crate::core::model::meanings::names_outside_files;
use crate::core::model::metaobject_pages::MetaobjectPages;
use crate::core::model::metaobject_pages::metaobject_in_template;
use crate::core::model::metaobject_pages::type_of_template;
use crate::core::model::setting_reads::SettingRead;
use crate::core::model::setting_reads::find_setting_reads;
use crate::core::model::settings::Settings;
use crate::core::model::template_names::TemplateNames;
use crate::core::model::template_names::find_template_names;
use crate::core::model::typing::callers::follow_files;
use crate::core::model::typing::context::Context;
#[cfg(test)]
use crate::core::model::typing::test_themes::reference_objects;
use crate::core::model::typing::theme_types::ThemeTypes;
use crate::core::model::typing::theme_types::TypeSources;
use crate::core::model::typing::theme_types::find_placed_uses;
use crate::core::model::typing::unclear_arguments::unclear_arguments;
use crate::core::project::files::file_names;
#[cfg(test)]
use crate::core::project::files::liquid_path;
use crate::core::project::files::list_json_files;
use crate::core::project::files::list_liquid_files;
use crate::core::project::files::read_text;
use crate::core::report::Place;
use crate::core::report::problem::Problem;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::liquid_file::read_liquid_file;
use crate::core::shopify::schema::NamedMetaobject;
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
    let mut json_files = Vec::new();
    let mut config_files = Vec::new();
    if sources.is_some() {
        json_files = read_json_files(theme_root)?;
        config_files = read_config_files(theme_root);
    }
    Ok(build_model(
        files,
        &json_files,
        &config_files,
        theme_settings,
        reported_files,
        sources,
    ))
}

fn read_json_files(theme_root: &Path) -> Result<Vec<JsonFile>, Problem> {
    let paths = list_json_files(theme_root)?.into_iter();
    Ok(paths
        .map(|path| read_json_file(theme_root, &path))
        .collect())
}

/// Other files that can have code for a setting. A new theme or an extension has none of them.
fn read_config_files(theme_root: &Path) -> Vec<JsonFile> {
    let mut paths = vec![SETTINGS_DATA.to_string(), SETTINGS_SCHEMA.to_string()];
    match file_names(&theme_root.join("locales")) {
        Ok(names) => {
            // The texts behind a default such as `t:custom_liquid.example`.
            let names = names.iter();
            let names = names.filter(|name| name.ends_with(".default.schema.json"));
            paths.extend(names.map(|name| format!("locales/{name}")));
        }
        // Then this is a file that can't be opened.
        Err(_) => paths.push("locales".to_string()),
    }
    let is_missing = |path: &String| matches!(theme_root.join(path).try_exists(), Ok(false));
    paths.retain(|path| !is_missing(path));
    let paths = paths.iter();
    paths.map(|path| read_json_file(theme_root, path)).collect()
}

fn read_json_file(theme_root: &Path, path: &str) -> JsonFile {
    let text = read_text(theme_root, path);
    JsonFile {
        // One that can't be opened only leaves some reads unchecked. The part that runs
        // Shopify's rules has reported it, unless the config ignores it.
        can_be_opened: text.is_ok(),
        source: SourceText::new(path, text.unwrap_or_default()),
    }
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
/// The JSON files and those from `read_config_files` are only used for types.
fn build_model(
    files: Vec<LiquidFile>,
    json_files: &[JsonFile],
    config_files: &[JsonFile],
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
    let pages = MetaobjectPages::find(&files, json_files);
    let mut unread_code = Vec::new();
    let all_meanings = find_meanings(&files);
    if let Some(types) = &mut types {
        let schemas = schemas_of(&files);
        let places_with_settings: Vec<&JsonFile> = json_files
            .iter()
            .chain(config_files)
            .chain(&schemas)
            .collect();
        let settings_with_code = find_code_in_settings(&places_with_settings);
        let code = settings_with_code.as_ref().map(|settings_by_file| {
            let mut code = Vec::new();
            for (in_file, file) in settings_by_file.iter().zip(&places_with_settings) {
                for setting in in_file {
                    let json = &file.source;
                    code.push(CodeInSetting { setting, json });
                }
            }
            code
        });
        add_uses(types, &files, &all_meanings, &settings, &pages, code);
    }
    for (file, meanings) in files.iter().zip(&all_meanings) {
        setting_reads.extend(find_setting_reads(file, meanings, &settings));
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
    if let Some(types) = &mut types {
        for json in json_files {
            add_json_reads(types, json, &settings);
        }
        types.named_metaobjects = settings.named_metaobjects();
        let templates = files.iter().map(|file| &file.source);
        let templates = templates.chain(json_files.iter().map(|json| &json.source));
        types
            .named_metaobjects
            .extend(templates.filter_map(metaobject_of_template));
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

/// What the files do with values, each with what the others pass to it. `code` can render
/// snippets too, and it's nothing when some of it can't be read.
fn add_uses(
    types: &mut ThemeTypes,
    files: &[LiquidFile],
    all_meanings: &[Meanings],
    settings: &Settings,
    pages: &MetaobjectPages,
    code: Option<Vec<CodeInSetting>>,
) {
    let template_names = find_template_names(files);
    let mut contexts = Vec::new();
    for (index, file) in files.iter().enumerate() {
        contexts.push(Context {
            file,
            in_setting: None,
            meanings: &all_meanings[index],
            template_names: &template_names[index],
            settings,
            objects: &types.objects,
            definitions: &types.definitions,
            metaobject: pages.metaobject_in(file),
            names_given: Rc::default(),
            is_rendered: false,
            passed: BTreeMap::new(),
        });
    }
    let knows_all_callers = code.is_some();
    let code = code.unwrap_or_default();
    let meanings: Vec<Meanings> = code
        .iter()
        .map(|code| names_outside_files(&code.setting.liquid, files, all_meanings))
        .collect();
    for (code, meanings) in code.iter().zip(&meanings) {
        contexts.push(Context {
            file: &code.setting.liquid,
            in_setting: Some(*code),
            meanings,
            template_names: &TemplateNames::None,
            settings,
            objects: &types.objects,
            definitions: &types.definitions,
            metaobject: metaobject_in_template(&code.json.path),
            names_given: Rc::default(),
            is_rendered: false,
            passed: BTreeMap::new(),
        });
    }
    let followed = follow_files(&mut contexts, knows_all_callers);
    // What the code in settings reads itself is left to `add_json_reads`.
    for (followed, context) in followed.into_iter().zip(&contexts).take(files.len()) {
        let uses = find_placed_uses(followed, context);
        types
            .unclear_arguments
            .extend(unclear_arguments(&uses, context));
        types.reads.extend(uses.reads);
        types.comparisons.extend(uses.comparisons);
        types.loops.extend(uses.loops);
    }
    let unclear = &mut types.unclear_arguments;
    unclear.sort_by(|a, b| (&a.path, a.start).cmp(&(&b.path, b.start)));
    // One value can go to a parameter of two files, or be read twice.
    unclear.dedup();
}

/// The type in the name of a metaobject template. The file as a whole is about it.
fn metaobject_of_template(template: &SourceText) -> Option<NamedMetaobject> {
    Some(NamedMetaobject {
        name: type_of_template(&template.path)?,
        place: template.place(0, 0),
    })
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
    build_model(files, &[], &[], Some(theme_settings), &HashSet::new(), None)
}

/// The same for a theme app extension, with the types of all names.
#[cfg(test)]
pub fn extension_of(texts: &[(&str, &str)]) -> ThemeModel {
    let (files, _) = files_of(texts);
    let sources = TypeSources {
        objects: reference_objects(),
        definitions: Definitions::default(),
    };
    build_model(files, &[], &[], None, &HashSet::new(), Some(sources))
}

/// The same with the types of all names.
#[cfg(test)]
pub fn typed_theme_of(texts: &[(&str, &str)]) -> ThemeModel {
    theme_with_definitions(texts, Definitions::default())
}

/// The same with definitions of metafields and metaobjects.
#[cfg(test)]
pub fn theme_with_definitions(texts: &[(&str, &str)], definitions: Definitions) -> ThemeModel {
    let (files, theme_settings) = files_of(texts);
    let sources = TypeSources {
        objects: reference_objects(),
        definitions,
    };
    let mut json_files = Vec::new();
    let mut config_files = Vec::new();
    for (path, text) in texts.iter().filter(|(path, _)| path.ends_with(".json")) {
        let is_config = path.starts_with("config/") || path.starts_with("locales/");
        let same_kind = if is_config {
            &mut config_files
        } else {
            &mut json_files
        };
        same_kind.push(JsonFile {
            source: SourceText::new(path, text.to_string()),
            can_be_opened: true,
        });
    }
    let reported_files = HashSet::new();
    build_model(
        files,
        &json_files,
        &config_files,
        Some(theme_settings),
        &reported_files,
        Some(sources),
    )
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

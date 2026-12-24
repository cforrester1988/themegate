//! Reads the texts that the filter `t` prints: those of the theme's `locales` folder and
//! of its sections, and Shopify's own.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::core::project::files::file_names;
use crate::core::project::files::read_text;
use crate::core::project::schema_text::schema_text;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonProperty;
use crate::core::shopify::json_text::JsonValue;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;

/// Texts by key, such as `products.price.sale`. One with several forms has a key for
/// each, such as `cart.items.one`.
pub type Texts = BTreeMap<String, String>;

#[derive(Default, Serialize)]
pub struct Translations {
    /// By language, such as `en` or `pt-BR`.
    pub by_language: BTreeMap<String, Texts>,
    /// Shopify publishes its own texts only in English.
    pub shopifys: Texts,
}

impl Translations {
    /// Leaves out what pages in this language can't show. A region such as `fr-CA` also takes
    /// texts from its language.
    pub fn keep_only(&mut self, language: &str) {
        let without_region = language.split('-').next();
        self.by_language
            .retain(|name, _| name == language || Some(name.as_str()) == without_region);
    }
}

/// `list_folder` has Shopify's texts beside its list of objects, and `files` is the
/// theme's Liquid by path.
pub fn read_translations(
    theme_root: &Path,
    list_folder: &Path,
    files: &BTreeMap<String, String>,
) -> Result<Translations, Problem> {
    let mut translations = Translations {
        by_language: BTreeMap::new(),
        shopifys: read_shopifys_texts(&list_folder.join("shopify_system_translations.json"))?,
    };
    for (path, text) in files {
        if path.starts_with("sections/") && text.contains("\"locales\"") {
            add_texts_of_section(path, text, &mut translations)?;
        }
    }
    // After the sections, because a merchant's changes to their texts are saved here.
    for file_name in locale_files(theme_root)? {
        // Those of the theme editor are named like `en.default.schema.json`.
        if !file_name.ends_with(".json") || file_name.ends_with(".schema.json") {
            continue;
        }
        let locale = read_locale(theme_root, &file_name)?;
        let language = file_name.trim_end_matches(".json");
        let language = language.trim_end_matches(".default").to_string();
        let texts = translations.by_language.entry(language).or_default();
        add_texts("", &locale, texts);
    }
    Ok(translations)
}

fn read_shopifys_texts(file: &Path) -> Result<Texts, Problem> {
    let cannot = |reason: String| {
        let message = format!("{} can't be read: {reason}", file.display());
        Problem::new(ProblemCode::NoObjectList, message)
    };
    let text = fs::read_to_string(file).map_err(|error| cannot(error.to_string()))?;
    serde_json::from_str(&text).map_err(|error| cannot(error.to_string()))
}

fn locale_files(theme_root: &Path) -> Result<Vec<String>, Problem> {
    file_names(&theme_root.join("locales"))
        .map_err(|error| unreadable("locales", &error.to_string()))
}

fn read_locale(theme_root: &Path, file_name: &str) -> Result<JsonValue, Problem> {
    let path = format!("locales/{file_name}");
    let text = read_text(theme_root, &path).map_err(|reason| unreadable(&path, &reason))?;
    read(&path, text)
}

fn read(path: &str, text: String) -> Result<JsonValue, Problem> {
    read_json(&SourceText::new(path, text))
        .map_err(|(line, message)| unreadable(path, &format!("line {line}: {message}")))
}

/// A file or folder without which nothing can be rendered. `path` is the one in the theme.
pub fn unreadable(path: &str, reason: &str) -> Problem {
    let message = format!("{path} can't be read, so nothing was rendered: {reason}");
    Problem {
        path: Some(path.to_string()),
        ..Problem::new(ProblemCode::UnreadableFile, message)
    }
}

/// The language that the theme is written in, from the name of its default file, such as
/// `fr.default.json`. Nothing when the theme has none.
/// <https://shopify.dev/docs/storefronts/themes/architecture/locales/storefront-locale-files#the-default-locale-file>
pub fn default_language(theme_root: &Path) -> Result<Option<String>, Problem> {
    let names = locale_files(theme_root)?;
    let mut languages = names
        .iter()
        .filter_map(|name| name.strip_suffix(".default.json"));
    Ok(languages.next().map(str::to_string))
}

/// The texts of the theme editor, which a schema names like `t:names.title`. They're in the
/// language that the theme has as its default.
pub fn read_editor_texts(theme_root: &Path) -> Result<Texts, Problem> {
    let mut texts = Texts::new();
    for name in locale_files(theme_root)? {
        if name.ends_with(".default.schema.json") {
            add_texts("", &read_locale(theme_root, &name)?, &mut texts);
        }
    }
    Ok(texts)
}

/// Adds every text inside `value`, with the names on the way to it as its key.
fn add_texts(key: &str, value: &JsonValue, texts: &mut Texts) {
    match &value.content {
        JsonContent::Text(text) => {
            texts.insert(key.to_string(), text.clone());
        }
        JsonContent::Object(properties) => {
            for JsonProperty { name, value, .. } in properties {
                let inner = if key.is_empty() {
                    name.clone()
                } else {
                    format!("{key}.{name}")
                };
                add_texts(&inner, value, texts);
            }
        }
        _ => {}
    }
}

/// A section can bring its own texts, which are read as `sections.<its name>.<key>`:
/// <https://shopify.dev/docs/storefronts/themes/architecture/sections/section-schema#locales>
fn add_texts_of_section(
    path: &str,
    section: &str,
    translations: &mut Translations,
) -> Result<(), Problem> {
    let Some(schema) = schema_text(section) else {
        return Ok(());
    };
    let name = path.trim_start_matches("sections/");
    let key = format!("sections.{}", name.trim_end_matches(".liquid"));
    let schema = read(path, schema)?;
    let Some(locales) = schema.get("locales") else {
        return Ok(());
    };
    for language in locales.properties() {
        let texts = translations.by_language.entry(language.name.clone());
        add_texts(&key, &language.value, texts.or_default());
    }
    Ok(())
}

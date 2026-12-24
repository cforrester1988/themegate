//! Reads the texts that the filter `t` prints: those of the theme's `locales` folder and
//! of its sections, and Shopify's own.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::core::error::Error;
use crate::core::project::files::file_names;
use crate::core::project::files::read_text;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonProperty;
use crate::core::shopify::json_text::JsonValue;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;

/// Texts by key, such as `products.price.sale`. One with several forms has a key for
/// each, such as `cart.items.one`.
type Texts = BTreeMap<String, String>;

#[derive(Default, Serialize)]
pub struct Translations {
    /// By language, such as `en` or `pt-BR`.
    pub by_language: BTreeMap<String, Texts>,
    /// Shopify publishes its own texts only in English.
    pub shopifys: Texts,
}

/// `list_folder` has Shopify's texts beside its list of objects, and `files` is the
/// theme's Liquid by path.
pub fn read_translations(
    theme_root: &Path,
    list_folder: &Path,
    files: &BTreeMap<String, String>,
) -> Result<Translations, Error> {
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
    let locales = file_names(&theme_root.join("locales"))
        .map_err(|error| Error::new(format!("The folder locales can't be read: {error}")))?;
    for file_name in locales {
        // Those of the theme editor are named like `en.default.schema.json`.
        if !file_name.ends_with(".json") || file_name.ends_with(".schema.json") {
            continue;
        }
        let path = format!("locales/{file_name}");
        let text = read_text(theme_root, &path)
            .map_err(|reason| Error::new(format!("{path} can't be read: {reason}")))?;
        let language = file_name.trim_end_matches(".json");
        let language = language.trim_end_matches(".default").to_string();
        let texts = translations.by_language.entry(language).or_default();
        add_texts("", &read(&path, text)?, texts);
    }
    Ok(translations)
}

fn read_shopifys_texts(file: &Path) -> Result<Texts, Error> {
    let cannot = |reason: String| Error::new(format!("{} can't be read: {reason}", file.display()));
    let text = fs::read_to_string(file).map_err(|error| cannot(error.to_string()))?;
    serde_json::from_str(&text).map_err(|error| cannot(error.to_string()))
}

fn read(path: &str, text: String) -> Result<JsonValue, Error> {
    read_json(&SourceText::new(path, text))
        .map_err(|(line, message)| Error::new(format!("{path}:{line}: {message}")))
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
) -> Result<(), Error> {
    let Some(schema) = schema_in(section) else {
        return Ok(());
    };
    let name = path.trim_start_matches("sections/");
    let key = format!("sections.{}", name.trim_end_matches(".liquid"));
    let schema = read(path, schema)?;
    let Some(locales) = property(&schema, "locales") else {
        return Ok(());
    };
    if let JsonContent::Object(languages) = &locales.content {
        for language in languages {
            let texts = translations.by_language.entry(language.name.clone());
            add_texts(&key, &language.value, texts.or_default());
        }
    }
    Ok(())
}

fn property<'a>(object: &'a JsonValue, name: &str) -> Option<&'a JsonValue> {
    let JsonContent::Object(properties) = &object.content else {
        return None;
    };
    let found = properties.iter().find(|property| property.name == name)?;
    Some(&found.value)
}

/// What stands between `{% schema %}` and `{% endschema %}`. The lines before it are
/// empty, so that a message about the JSON has the right line.
fn schema_in(section: &str) -> Option<String> {
    let is_schema = |(start, _): &(usize, &str)| {
        let tag = section[start + 2..].trim_start_matches('-').trim_start();
        tag.starts_with("schema")
    };
    let (tag, _) = section.match_indices("{%").find(is_schema)?;
    let start = tag + section[tag..].find("%}")? + 2;
    let end = start + section[start..].find("{%")?;
    let lines_before = section[..start].matches('\n').count();
    Some("\n".repeat(lines_before) + &section[start..end])
}

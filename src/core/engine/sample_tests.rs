//! The sample store, and how much of the reference themes can be rendered with it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::store::Store;
use super::store::sample::sample_store;
use super::tests::{engine, files, strict, temporary_folder};
use super::theme_files::read_theme;
use super::unknown_tests::reference_list;
use super::{Render, Rendered, Shared};
use crate::core::error::Error;

#[test]
fn a_themes_folder_gives_its_texts_and_assets() {
    let theme = temporary_folder().join("texts-and-assets");
    let schema = "{{ 'x' }}\n{%- schema -%}\n\
                  { \"locales\": { \"fr\": { \"title\": \"Titre\" } } }\n{% endschema %}";
    for (path, text) in [
        ("sections/slides.liquid", schema),
        ("assets/theme.css.liquid", "a { color: {{ 1 }} }"),
        ("assets/icon.svg", "<svg/>"),
        ("assets/photo.png", "not printed"),
        (
            "locales/en.default.json",
            "/* Made by Shopify */ { \"a\": { \"b\": \"Yes\" } }",
        ),
        ("locales/en.default.schema.json", "{ \"editor\": \"No\" }"),
        ("locales/fr.json", "{ \"a\": { \"b\": \"Oui\" } }"),
    ] {
        let file = theme.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let list = reference_list();
    let read = || read_theme(&theme, &list_folder(), &list, Store::empty());

    let shared = read().unwrap();
    let texts = json!({
        "en": { "a.b": "Yes" },
        "fr": { "a.b": "Oui", "sections.slides.title": "Titre" },
    });
    assert_eq!(json!(shared.translations.by_language), texts);
    let assets = json!({ "icon.svg": "<svg/>", "photo.png": "", "theme.css": null });
    assert_eq!(json!(shared.assets), assets);

    fs::write(
        theme.join("sections/slides.liquid"),
        schema.replace("}\n{%", "\n{%"),
    )
    .unwrap();
    let message = read().err().unwrap().message;
    assert!(
        message.starts_with("sections/slides.liquid can't be read") && message.contains("line 4: "),
        "{message}"
    );
}

#[test]
fn the_sample_store_fits_shopifys_list() {
    let store = sample_store(&reference_list()).map_err(|error| error.to_string());
    assert_eq!(store.err(), None);
}

/// So one render of a collection page shows the product cards in all these states.
#[test]
fn the_usual_collection_has_a_product_in_each_state() {
    let conditions = [
        "product.available == false",
        "product.has_only_default_variant",
        "product.compare_at_price > product.price",
        "product.featured_image == nil",
        "has_video",
        "product.description == ''",
        "product.title contains 'è' and product.title contains '\"' and product.title contains '&'",
    ];
    let counts: Vec<String> = conditions
        .iter()
        .map(|condition| {
            format!(
                "{{% assign found = 0 %}}{{% for product in collection.products %}}\
                 {{% assign has_video = product.media | where: 'media_type', 'external_video' | size %}}\
                 {{% if has_video == 0 %}}{{% assign has_video = false %}}{{% endif %}}\
                 {{% if {condition} %}}{{% assign found = found | plus: 1 %}}{{% endif %}}\
                 {{% endfor %}}{{{{ found }}}} "
            )
        })
        .collect();
    let mut shared = files(&[("sections/a.liquid", &counts.concat())]);
    shared.data = sample_store(&reference_list()).unwrap();
    let mut question = strict("sections/a", json!({}));
    let collection = shared.data.object("collection", "all-products").unwrap();
    question
        .globals
        .insert("collection".to_string(), collection);
    let results = engine().render_all(&shared, &[question]).unwrap();
    let rendered = results[0].as_ref().unwrap();
    assert_eq!(rendered.errors, []);
    assert_eq!(rendered.text, "1 5 1 1 1 1 1 ");
}

/// <https://shopify.dev/docs/api/liquid/objects/link#link-active>
#[test]
fn links_in_menus_know_the_page() {
    let text = "{% for link in linklists.main-menu.links %}{{ link.title }}: {{ link.current }} \
                {{ link.active }} {{ link.child_current }} {{ link.child_active }}\n{% endfor %}";
    let mut shared = files(&[("sections/a.liquid", text)]);
    shared.data = sample_store(&reference_list()).unwrap();
    let at = |path: &str| {
        let mut question = strict("sections/a", json!({}));
        let request = json!({ "path": path });
        question.globals.insert("request".to_string(), request);
        question
    };
    let questions = [at("/collections/summer?page=2"), at("/pages/contact/x")];
    let results = engine().render_all(&shared, &questions).unwrap();
    let texts: Vec<&str> = results
        .iter()
        .map(|result| result.as_ref().unwrap().text.as_str())
        .collect();
    // Every address contains that of the home page, `/`. The page doesn't say what
    // happens then.
    let home = "Home: false [unknown: whether a link to / is active] false false\n";
    let expected = [
        format!("{home}Catalog: false false true true\nContact: false false false false\n"),
        format!("{home}Catalog: false false false false\nContact: false true false false\n"),
    ];
    assert_eq!(texts, expected);
}

/// The share of snippets without an unknown value from a filter or tag. A theme gives its
/// snippets arguments that only it knows, so each parameter gets a value by its name or
/// type, or nothing.
#[test]
fn most_snippets_of_horizon_render_with_the_sample_store() {
    for theme in ["horizon", "dawn"] {
        let shared = read_reference_theme(theme);
        let questions = questions(&shared, &settings(theme));
        let results = engine().render_all(&shared, &questions).unwrap();
        let share = print_share(theme, &questions, &results);
        // Dawn's is only printed. Its snippets are fewer and larger.
        assert!(share >= 70 || theme == "dawn", "{theme}: {share}%");

        // Nothing depends on the time, on chance or on what was rendered before.
        let reversed: Vec<Render> = questions.into_iter().rev().collect();
        let again = engine().render_all(&shared, &reversed).unwrap();
        for (first, second) in results.iter().zip(again.iter().rev()) {
            assert_eq!(first.as_ref().ok(), second.as_ref().ok());
        }
    }
}

fn list_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs/data")
}

fn read_reference_theme(name: &str) -> Shared {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    let list = reference_list();
    let data = sample_store(&list).unwrap();
    read_theme(&folder.join(name), &list_folder(), &list, data).unwrap()
}

/// The theme's own settings as they are in its file, without types. Building `settings`
/// properly comes with the pages. Without any, they would hide the gaps behind them.
fn settings(theme: &str) -> Value {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    let text = fs::read_to_string(folder.join(theme).join("config/settings_data.json")).unwrap();
    // A comment is at the top of some.
    let start = text.find("\n{").unwrap_or(0);
    let file: Value = serde_json::from_str(&text[start..]).unwrap();
    match &file["current"] {
        Value::String(preset) => file["presets"][preset].clone(),
        settings => settings.clone(),
    }
}

fn questions(shared: &Shared, settings: &Value) -> Vec<Render> {
    let snippets = shared
        .files
        .iter()
        .filter(|(path, _)| path.starts_with("snippets/"));
    snippets
        .map(|(path, text)| Render {
            section: None,
            name: path.trim_end_matches(".liquid").to_string(),
            globals: Map::from_iter([("settings".to_string(), settings.clone())]),
            variables: arguments(shared, text),
            strict_names: false,
        })
        .collect()
}

/// What `{% doc %}` declares, as in `@param {product} [item] - ...`.
fn arguments(shared: &Shared, text: &str) -> Map<String, Value> {
    let mut arguments = Map::new();
    for parameter in text.split("@param {").skip(1) {
        let Some((kind, rest)) = parameter.split_once('}') else {
            continue;
        };
        let name = rest.trim_start().trim_start_matches('[');
        let end = name.find(|letter: char| !letter.is_alphanumeric() && letter != '_');
        let name = &name[..end.unwrap_or(name.len())];
        arguments.insert(name.to_string(), argument(shared, kind, name));
    }
    arguments
}

fn argument(shared: &Shared, kind: &str, name: &str) -> Value {
    let object = |kind: &str, handle: &str| shared.data.object(kind, handle).unwrap();
    for word in [kind, name] {
        match word {
            "product" | "product_resource" => return object("product", "linen-shirt"),
            "variant" => return object("variant", "linen-shirt-small-white"),
            "collection" => return object("collection", "summer"),
            "article" => return object("article", "journal/washing-linen"),
            "image" | "media" => return object("image", "linen-shirt-1.jpg"),
            _ if word == "color" || word.ends_with("_color") => return object("color", "sea"),
            _ => {}
        }
    }
    match kind {
        "string" => json!("text"),
        "number" => json!(1),
        "boolean" => json!(true),
        _ => Value::Null,
    }
}

/// Unknown values whose cause is the sample data, and not a filter or tag.
fn comes_from_data(cause: &str) -> bool {
    [
        "isn't in the data",
        "Shopify's list doesn't",
        "the data has no",
    ]
    .iter()
    .any(|text| cause.contains(text))
}

fn print_share(theme: &str, questions: &[Render], results: &[Result<Rendered, Error>]) -> usize {
    let mut causes: BTreeMap<&str, usize> = BTreeMap::new();
    let mut known = 0;
    let mut complete = 0;
    let mut undecided = 0;
    for (question, result) in questions.iter().zip(results) {
        let Ok(rendered) = result else {
            println!("{}: {}", question.name, result.as_ref().err().unwrap());
            continue;
        };
        for error in &rendered.errors {
            println!("{}: {error:?}", question.name);
        }
        let from_filters = |cause: &&str| !comes_from_data(cause);
        let all = rendered.unknown_values.iter();
        let own: Vec<&str> = all
            .map(|value| value.cause.as_str())
            .filter(from_filters)
            .collect();
        known += usize::from(own.is_empty());
        complete += usize::from(rendered.unknown_values.is_empty() && rendered.errors.is_empty());
        undecided += usize::from(!rendered.undecided_places.is_empty());
        for value in &rendered.unknown_values {
            *causes.entry(&value.cause).or_default() += 1;
        }
    }
    let count = questions.len();
    let share = known * 100 / count;
    println!("{theme}: {known} of {count} snippets ({share}%) without a gap in filters and tags,");
    println!(
        "{complete} without any unknown value or error, {undecided} with undecided conditions or loops"
    );
    let mut causes: Vec<_> = causes.into_iter().collect();
    causes.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
    for (cause, times) in causes.iter().take(45) {
        println!("  {times} {cause}");
    }
    share
}

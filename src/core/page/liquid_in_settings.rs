//! Liquid that stands in a setting, such as `{{ closest.product.title }}`. Shopify calls
//! this a dynamic source:
//! <https://shopify.dev/docs/storefronts/themes/architecture/settings/dynamic-sources>
//!
//! Ruby works out what it gives, because that can be another product on each turn of a loop.
//! Only a color of the theme's palette is always the same, and is filled in here.

use serde_json::Value;
use serde_json::json;

use crate::core::page::markers::unknown;

/// A color of the palette can stand for another one, and that for a third.
const MOST_STEPS: usize = 20;

/// The colors of the theme's `color_palette` setting.
#[derive(Default)]
pub struct Palette {
    /// The name of the setting. Empty without one.
    pub id: String,
    /// By name, in their order. Each is a color or a reference to another one.
    pub colors: Vec<(String, String)>,
}

impl Palette {
    /// Puts the color in place of `{{ settings.<palette>.<name> }}`.
    pub fn fill_in(&self, text: &str) -> String {
        let mut filled = text.to_string();
        for _ in 0..MOST_STEPS {
            let Some((before, path, after)) = first_output(&filled) else {
                break;
            };
            let name = path
                .strip_prefix("settings.")
                .and_then(|path| path.strip_prefix(&self.id)?.strip_prefix('.'));
            let color = self
                .colors
                .iter()
                .find(|(one, _)| Some(one.as_str()) == name);
            let Some((_, color)) = color else {
                break;
            };
            filled = format!("{before}{color}{after}");
        }
        filled
    }
}

pub fn has_liquid(text: &str) -> bool {
    text.contains("{{") || text.contains("{%")
}

/// What Ruby needs to work out the value (ruby/settings.rb). `place` is the file and line of
/// the setting, and `without_value` the value to use when the Liquid gives none.
pub fn liquid_value(
    setting_type: &str,
    text: &str,
    place: (&str, usize),
    without_value: Value,
) -> Value {
    let kind = match setting_type {
        "liquid" => "liquid",
        "text" | "inline_richtext" | "richtext" => "text",
        "url" => "address",
        "article" | "blog" | "collection" | "color" | "image_picker" | "metaobject" | "page"
        | "product" => "value",
        "article_list" | "collection_list" | "product_list" | "metaobject_list" => "list",
        _ => return unknown(format!("Liquid in a {setting_type} setting")),
    };
    if kind != "liquid" && !has_only_paths(text) {
        return unknown("Liquid in a setting that is more than the name of a value");
    }
    let is_single_output = first_output(text.trim())
        .is_some_and(|(before, _, after)| before.is_empty() && after.is_empty());
    if !["liquid", "text"].contains(&kind) && !is_single_output {
        return unknown(format!(
            "a {setting_type} setting with a text around its Liquid"
        ));
    }
    let text = if kind == "text" { text } else { text.trim() };
    let (file, line) = place;
    json!({
        "$liquid": text, "file": file, "line": line, "kind": kind, "without_value": without_value,
    })
}

/// The text that `liquid_value` was made of.
pub fn liquid_of(value: &Value) -> Option<&str> {
    value.get("$liquid")?.as_str()
}

/// The page allows only names of values, such as `product.title`, without filters.
fn has_only_paths(text: &str) -> bool {
    let is_part_of_path = |letter: char| letter.is_alphanumeric() || "_-.[]'\"?".contains(letter);
    let mut rest = text;
    while let Some((before, path, after)) = first_output(rest) {
        if before.contains("{%") || path.is_empty() || !path.chars().all(is_part_of_path) {
            return false;
        }
        rest = after;
    }
    !has_liquid(rest)
}

/// The text before the first `{{ }}`, what's in it, and the text after it.
fn first_output(text: &str) -> Option<(&str, &str, &str)> {
    let (before, rest) = text.split_once("{{")?;
    let (inner, after) = rest.split_once("}}")?;
    let inner = inner.trim_start_matches('-').trim_end_matches('-').trim();
    Some((before, inner, after))
}

//! Works out the value of a setting: the one that the template saves, or else the schema's
//! default, or else what Shopify documents for its type:
//! <https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings>
//!
//! A value that doesn't fit its type is unknown, because the page doesn't say what Shopify
//! does with one.

use std::collections::BTreeMap;

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::engine::store::Store;
use crate::core::engine::store::reference;
use crate::core::page::addresses;
use crate::core::page::colors::color_object;
use crate::core::page::fonts::font_object;
use crate::core::page::liquid_in_settings::Palette;
use crate::core::page::liquid_in_settings::has_liquid;
use crate::core::page::liquid_in_settings::liquid_value;
use crate::core::page::markers;
use crate::core::page::markers::nothing_chosen;
use crate::core::page::markers::unknown;
use crate::core::page::resources::kind_picked_by;
use crate::core::page::resources::pick;
use crate::core::page::schema::SettingDefinition;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonValue;

/// What the values of all settings depend on.
pub struct SettingValues {
    /// Gets a stand-in for each object that only the real store has.
    pub store: Store,
    /// The texts of the theme editor, which a default names like `t:names.title`.
    pub editor_texts: BTreeMap<String, String>,
    pub palette: Palette,
    /// The IDs of the theme's color schemes, in their order.
    pub color_schemes: Vec<String>,
}

/// The settings of one section or block.
#[derive(Clone, Default)]
pub struct ReadSettings {
    pub values: Map<String, Value>,
    /// The settings that pick an object, by its kind.
    pub resources: BTreeMap<String, Vec<String>>,
}

/// A value as a file has it. The file is named as in `Render`.
#[derive(Clone, Copy)]
struct Written<'a> {
    file: &'a str,
    value: &'a JsonValue,
}

impl SettingValues {
    /// `saved` is the object with the saved values, in the file `saved_in`. The schema is in
    /// `defined_in`.
    pub fn read_all(
        &mut self,
        definitions: &[SettingDefinition],
        defined_in: &str,
        saved: Option<&JsonValue>,
        saved_in: &str,
    ) -> ReadSettings {
        let mut read = ReadSettings::default();
        // What no definition takes the place of. No page says whether Liquid can read it.
        for saved in saved.map_or(&[][..], JsonValue::properties) {
            let cause = "a saved setting that the schema doesn't have";
            read.values.insert(saved.name.clone(), unknown(cause));
        }
        for definition in definitions {
            let saved = saved.and_then(|saved| saved.get(&definition.id));
            let saved = saved.map(|value| Written {
                file: saved_in,
                value,
            });
            let value = self.read(definition, defined_in, saved);
            read.values.insert(definition.id.clone(), value);
            if let Some(kind) = resource_of(definition) {
                let ids = read.resources.entry(kind).or_default();
                ids.push(definition.id.clone());
            }
        }
        read
    }

    fn read(
        &mut self,
        definition: &SettingDefinition,
        defined_in: &str,
        saved: Option<Written>,
    ) -> Value {
        if saved.is_some_and(|written| matches!(written.value.content, JsonContent::Null)) {
            // No page says whether the default counts then.
            return unknown("a setting that is saved as null");
        }
        let default = definition.default.as_ref().map(|value| Written {
            file: defined_in,
            value,
        });
        match saved.or(default) {
            None => self.without_value(definition),
            Some(written) => match &written.value.content {
                JsonContent::Text(text) => self.read_text(definition, defined_in, written, text),
                JsonContent::Boolean(value) if definition.setting_type == "checkbox" => {
                    json!(value)
                }
                JsonContent::Number(number)
                    if ["number", "range"].contains(&definition.setting_type.as_str()) =>
                {
                    json!(number)
                }
                JsonContent::List(items) if definition.setting_type.ends_with("_list") => {
                    self.read_list(definition, items)
                }
                _ => misfit(definition),
            },
        }
    }

    fn read_text(
        &mut self,
        definition: &SettingDefinition,
        defined_in: &str,
        written: Written,
        text: &str,
    ) -> Value {
        // Those of a preset are in a schema too, and maybe in that of another file.
        let is_in_schema = written.file == defined_in || !written.file.ends_with(".json");
        let text = match text.strip_prefix("t:") {
            Some(key) if is_in_schema => match self.editor_texts.get(key) {
                Some(text) => text.clone(),
                None => return unknown(format!("the theme editor's text {key}")),
            },
            // Such a setting can't read those of the theme (ruby/settings.rb).
            _ if definition.setting_type == "liquid" => text.to_string(),
            _ => self.palette.fill_in(text),
        };
        let setting_type = definition.setting_type.as_str();
        // An empty text means that nothing was entered. Two types are different: one of the
        // options can be the empty text, and a checkbox has no text at all, so it doesn't fit.
        if text.is_empty() && !["select", "radio", "checkbox"].contains(&setting_type) {
            return self.without_value(definition);
        }
        if has_liquid(&text) {
            let without_value = self.without_value(definition);
            let place = (written.file, written.value.line);
            return liquid_value(setting_type, &text, place, without_value);
        }
        self.read_plain_text(definition, &text)
    }

    /// `text` has no Liquid.
    fn read_plain_text(&mut self, definition: &SettingDefinition, text: &str) -> Value {
        let setting_type = definition.setting_type.as_str();
        match setting_type {
            "text" | "textarea" | "html" | "liquid" | "richtext" | "inline_richtext"
            | "color_background" => json!(text),
            "select" | "radio" if definition.options.iter().any(|option| option == text) => {
                json!(text)
            }
            "text_alignment" if ["left", "center", "right"].contains(&text) => json!(text),
            "color" => color_object(text).unwrap_or_else(|| misfit(definition)),
            "color_scheme" => self.color_scheme(definition, text),
            "font_picker" => font_object(text),
            "url" => addresses::url(text, &mut self.store),
            "video_url" => addresses::video_url(text),
            "video" => unknown("a chosen video"),
            _ => match kind_picked_by(setting_type) {
                Some(kind) if !is_list(setting_type) => pick(kind, text, &mut self.store),
                _ => misfit(definition),
            },
        }
    }

    /// What Shopify documents for a setting that has neither a saved value nor a default.
    fn without_value(&self, definition: &SettingDefinition) -> Value {
        let setting_type = definition.setting_type.as_str();
        match setting_type {
            "checkbox" => json!(false),
            "number" | "image_picker" | "url" | "video" | "video_url" => Value::Null,
            "text" | "textarea" | "html" | "richtext" | "inline_richtext" | "liquid" => {
                markers::empty_text()
            }
            "color_background" => json!(""),
            "select" | "radio" => match definition.options.first() {
                Some(first) => json!(first),
                None => misfit(definition),
            },
            "text_alignment" => json!("left"),
            "color_scheme" => self.color_scheme(definition, ""),
            "color" => nothing_chosen(setting_type),
            _ if kind_picked_by(setting_type).is_some() => nothing_chosen(setting_type),
            // `range` and `font_picker` need a default. gate may not know other types at all.
            _ => unknown(format!("a {setting_type} setting without a value")),
        }
    }

    /// "If no value was entered, or the value was invalid, then the default value is returned.
    /// If the default value is also invalid, then the first `color_scheme`".
    fn color_scheme(&self, definition: &SettingDefinition, id: &str) -> Value {
        let default = definition.default.as_ref().and_then(JsonValue::as_text);
        let is_scheme = |id: &&str| self.color_schemes.iter().any(|scheme| scheme == id);
        let first = self.color_schemes.first().map(String::as_str);
        let found = [Some(id), default].into_iter().flatten().find(is_scheme);
        match found.or(first) {
            Some(id) => reference(&scheme_id(id)),
            None => unknown("a color scheme in a theme without color schemes"),
        }
    }

    fn read_list(&mut self, definition: &SettingDefinition, items: &[JsonValue]) -> Value {
        let Some(kind) = kind_picked_by(&definition.setting_type) else {
            return misfit(definition);
        };
        if items.is_empty() {
            return self.without_value(definition);
        }
        let mut chosen = Vec::new();
        for item in items {
            match item.as_text() {
                Some(handle) => chosen.push(pick(kind, handle, &mut self.store)),
                None => return misfit(definition),
            }
        }
        // One unknown object makes the list unknown, as the items can't be compared then.
        let unknown = chosen.iter().find(|one| one.get("$unknown").is_some());
        match unknown {
            Some(unknown) => unknown.clone(),
            None => markers::chosen_list(chosen),
        }
    }
}

/// The name of a color scheme among the store's objects.
pub fn scheme_id(id: &str) -> String {
    format!("color_scheme/{id}")
}

fn misfit(definition: &SettingDefinition) -> Value {
    let setting_type = &definition.setting_type;
    unknown(format!(
        "a {setting_type} setting with a value of another kind"
    ))
}

fn is_list(setting_type: &str) -> bool {
    setting_type.ends_with("_list") && setting_type != "link_list"
}

/// What `closest` finds in such a setting, or nothing for a setting of another type.
fn resource_of(definition: &SettingDefinition) -> Option<String> {
    match definition.setting_type.as_str() {
        kind @ ("article" | "blog" | "collection" | "page" | "product") => Some(kind.to_string()),
        "metaobject" => {
            let metaobject_type = definition.metaobject_type.as_deref().unwrap_or_default();
            Some(format!("metaobject.{metaobject_type}"))
        }
        _ => None,
    }
}

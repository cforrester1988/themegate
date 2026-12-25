//! Reads what a schema says about rendering a section or a block: its settings with their
//! defaults, its own blocks, and the element around it.

use std::collections::BTreeMap;

use crate::core::engine::part::Element;
use crate::core::project::schema_text::schema_text;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonValue;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;

/// A setting as its schema defines it.
pub struct SettingDefinition {
    pub id: String,
    /// Such as `checkbox` or `color`.
    pub setting_type: String,
    pub default: Option<JsonValue>,
    /// The values to choose from, for the types that have them.
    pub options: Vec<String>,
    pub metaobject_type: Option<String>,
    /// The settings of each color scheme, for the type `color_scheme_group`.
    pub scheme_settings: Vec<SettingDefinition>,
}

pub struct PartSchema {
    pub settings: Vec<SettingDefinition>,
    /// The settings of the blocks that a section defines itself, by their type.
    pub own_blocks: BTreeMap<String, Vec<SettingDefinition>>,
    pub element: Option<Element>,
    /// The first way to add the section that the theme editor offers, with settings and blocks.
    pub preset: Option<JsonValue>,
    /// The same for `{% section %}`.
    pub default: Option<JsonValue>,
    pub enabled_on: Option<Places>,
    pub disabled_on: Option<Places>,
}

/// The kinds of templates and section groups that a section is made for, or not made for.
/// `*` stands for all of them.
pub struct Places {
    pub templates: Vec<String>,
    pub groups: Vec<String>,
}

/// `text` is that of a file in `sections` or `blocks`. One without a schema has no settings.
/// The error has the line and what's wrong there.
pub fn read_part_schema(path: &str, text: &str) -> Result<PartSchema, (usize, String)> {
    let Some(json) = schema_text(text) else {
        return Ok(PartSchema {
            settings: Vec::new(),
            own_blocks: BTreeMap::new(),
            element: Some(Element {
                tag: "div".to_string(),
                class: None,
            }),
            preset: None,
            default: None,
            enabled_on: None,
            disabled_on: None,
        });
    };
    let schema = read_json(&SourceText::new(path, json))?;
    if !matches!(schema.content, JsonContent::Object(_)) {
        return Err((schema.line, "the schema isn't an object".to_string()));
    }
    let mut own_blocks = BTreeMap::new();
    for block in schema.get("blocks").map_or(&[][..], JsonValue::items) {
        // A block that the section defines itself has to have a name.
        if let Some(block_type) = text_of(block, "type")
            && block.get("name").is_some()
        {
            own_blocks.insert(block_type, settings_of(block, "settings"));
        }
    }
    Ok(PartSchema {
        settings: settings_of(&schema, "settings"),
        own_blocks,
        element: element_of(&schema),
        preset: schema
            .get("presets")
            .and_then(|presets| presets.items().first().cloned()),
        default: schema.get("default").cloned(),
        enabled_on: schema.get("enabled_on").map(places_in),
        disabled_on: schema.get("disabled_on").map(places_in),
    })
}

/// <https://shopify.dev/docs/storefronts/themes/architecture/sections/section-schema#enabled_on>
fn places_in(written: &JsonValue) -> Places {
    let list = |name: &str| {
        let names = written.get(name).map_or(&[][..], JsonValue::items).iter();
        names
            .filter_map(|name| name.as_text().map(str::to_string))
            .collect()
    };
    Places {
        templates: list("templates"),
        groups: list("groups"),
    }
}

/// The settings in `config/settings_schema.json`, of all its groups together.
pub fn read_theme_schema(
    path: &str,
    text: String,
) -> Result<Vec<SettingDefinition>, (usize, String)> {
    let groups = read_json(&SourceText::new(path, text))?;
    let groups = groups.items().iter();
    Ok(groups
        .flat_map(|group| settings_of(group, "settings"))
        .collect())
}

/// <https://shopify.dev/docs/storefronts/themes/architecture/sections/section-schema#tag>
fn element_of(schema: &JsonValue) -> Option<Element> {
    let tag = match schema.get("tag") {
        Some(JsonValue {
            content: JsonContent::Null,
            ..
        }) => return None,
        Some(tag) => tag.as_text().unwrap_or("div"),
        None => "div",
    };
    Some(Element {
        tag: tag.to_string(),
        class: text_of(schema, "class").filter(|class| !class.is_empty()),
    })
}

/// Headers and paragraphs are in the list too, and are left out because they have no ID.
fn settings_of(owner: &JsonValue, name: &str) -> Vec<SettingDefinition> {
    let list = owner.get(name).map_or(&[][..], JsonValue::items);
    list.iter()
        .filter_map(|setting| {
            Some(SettingDefinition {
                id: text_of(setting, "id")?,
                setting_type: text_of(setting, "type")?,
                default: setting.get("default").cloned(),
                options: options_of(setting),
                metaobject_type: text_of(setting, "metaobject_type"),
                scheme_settings: settings_of(setting, "definition"),
            })
        })
        .collect()
}

fn options_of(setting: &JsonValue) -> Vec<String> {
    let options = setting.get("options").map_or(&[][..], JsonValue::items);
    options
        .iter()
        .filter_map(|option| text_of(option, "value"))
        .collect()
}

fn text_of(object: &JsonValue, name: &str) -> Option<String> {
    object.get(name)?.as_text().map(str::to_string)
}

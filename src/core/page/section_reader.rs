//! Reads sections with their blocks and settings, as JSON templates, section groups,
//! `settings_data.json` and presets have them. All four use the same format:
//! <https://shopify.dev/docs/storefronts/themes/architecture/templates/json-templates#section-data>

use serde_json::Value;
use serde_json::json;

use crate::core::engine::part::Part;
use crate::core::page::markers::unknown;
use crate::core::page::part_schemas::PartSchemas;
use crate::core::page::schema::PartSchema;
use crate::core::page::setting_values::ReadSettings;
use crate::core::page::setting_values::SettingValues;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonValue;

/// The sections that Shopify adds to a theme which doesn't have them.
const SHOPIFYS_SECTIONS: [&str; 2] = ["_blocks", "apps"];

/// One section of a template or a group.
pub enum Content {
    /// With its name there, such as `main`.
    Section(String, Box<Part>),
    /// Its schema can't be read.
    Unreadable,
    /// What it is. That's no mistake of the theme.
    LeftOut(String),
    /// Why the template or the group can't work on Shopify.
    Broken(String),
}

/// Reads the sections that one file has.
pub struct SectionReader<'a> {
    /// Such as `templates/index.json`. A Liquid file is named without its ending.
    pub path: &'a str,
    /// Starts the ID of each section, such as `template--1__`. The real one has a long
    /// number here.
    pub id_start: &'a str,
    /// What `section.location` says.
    pub location: Value,
    pub schemas: &'a PartSchemas,
    pub values: &'a mut SettingValues,
    /// Gets the parts of a section that can't be rendered.
    pub left_out: &'a mut Vec<String>,
}

impl SectionReader<'_> {
    /// All sections of a template or a group, in the order of the page. `file` is all that's
    /// in the file. The error says what's wrong with it.
    pub fn in_order(&mut self, file: &JsonValue) -> Result<Vec<Content>, String> {
        let sections = file.get("sections").ok_or("it has no `sections`")?;
        if !matches!(sections.content, JsonContent::Object(_)) {
            return Err("its `sections` isn't an object".to_string());
        }
        let order = file.get("order").ok_or("it has no `order`")?;
        let names = names_in(order).ok_or("its `order` isn't a list of names")?;
        let mut placed = Vec::new();
        let mut index0 = 0;
        let mut follows_hidden = false;
        for name in names {
            let Some(section) = sections.get(name) else {
                return Err(format!(
                    "its `order` has the section {name}, which isn't in `sections`"
                ));
            };
            if is_hidden(section) {
                follows_hidden = true;
                continue;
            }
            let mut content = self.section(name, section);
            if let Content::Section(_, part) = &mut content {
                add_index(part, index0, follows_hidden);
            }
            index0 += 1;
            placed.push(content);
        }
        Ok(placed)
    }

    fn section(&mut self, name: &str, section: &JsonValue) -> Content {
        let Some(section_type) = section.get("type").and_then(JsonValue::as_text) else {
            return Content::Broken(format!("the section {name} has no `type`"));
        };
        let file = format!("sections/{section_type}");
        let Some(schema) = self.schemas.get(&file) else {
            if self.schemas.is_broken(&file) {
                return Content::Unreadable;
            }
            if SHOPIFYS_SECTIONS.contains(&section_type) {
                return Content::LeftOut(format!("Shopify's own section {section_type}"));
            }
            return Content::Broken(format!(
                "the section {name} needs the file {file}.liquid, which isn't there"
            ));
        };
        let part = self.with_schema(name, &file, schema, Some(section));
        Content::Section(name.to_string(), Box::new(part))
    }

    /// The section with this file and schema. `written` has its settings and blocks, and
    /// without it they're those of the schema.
    pub fn with_schema(
        &mut self,
        name: &str,
        file: &str,
        schema: &PartSchema,
        written: Option<&JsonValue>,
    ) -> Part {
        let custom_css = written.and_then(|written| written.get("custom_css"));
        if custom_css.is_some_and(|css| !css.items().is_empty()) {
            self.left_out
                .push("custom CSS from the theme editor".to_string());
        }
        let saved = written.and_then(|written| written.get("settings"));
        let settings = self
            .values
            .read_all(&schema.settings, file, saved, self.path);
        let mut part = Part {
            name: format!("{}{name}", self.id_start),
            file: Some(file.to_string()),
            element: schema.element.clone(),
            settings: settings.values,
            resources: settings.resources,
            ..Part::default()
        };
        part.properties
            .insert("location".to_string(), self.location.clone());
        if let Some(written) = written {
            self.add_blocks(&mut part, written, file);
        }
        part
    }

    /// `written` is the section or block in the file that `part` was made from, and `section`
    /// the file of the section around it.
    fn add_blocks(&mut self, part: &mut Part, written: &JsonValue, section: &str) {
        let order = written.get("block_order");
        let order = order.filter(|order| !matches!(order.content, JsonContent::Null));
        let mut placed = Vec::new();
        for (name, block) in blocks_in(written) {
            let is_static = block.get("static").is_some_and(JsonValue::is_true);
            // A hidden one isn't in `section.blocks` either. The Liquid can still ask for one
            // that it places itself, and gets nothing.
            if is_hidden(block) && !is_static {
                continue;
            }
            let read = self.block(&name, block, section);
            if is_static {
                part.static_blocks.insert(name, read);
            } else {
                placed.push(read);
            }
        }
        // Without an order, they're in that of the file.
        if let Some(order) = order {
            let Some(names) = names_in(order) else {
                let reason = "blocks whose `block_order` isn't a list of names";
                self.left_out.push(reason.to_string());
                return;
            };
            placed.retain(|block| names.contains(&block.name.as_str()));
            placed.sort_by_key(|block| names.iter().position(|name| *name == block.name));
        }
        part.blocks = placed;
    }

    fn block(&mut self, name: &str, written: &JsonValue, section: &str) -> Part {
        let written_type = written.get("type").and_then(JsonValue::as_text);
        let block_type = written_type.unwrap_or_default();
        let saved = written.get("settings");
        let own = self.schemas.get(section);
        let own = own.and_then(|section| section.own_blocks.get(block_type));
        let file = format!("blocks/{block_type}");
        let mut part = Part {
            name: name.to_string(),
            hidden: is_hidden(written),
            ..Part::default()
        };
        let mut settings = ReadSettings::default();
        if let Some(definitions) = own {
            settings = self.values.read_all(definitions, section, saved, self.path);
        } else if let Some(schema) = self.schemas.get(&file) {
            settings = self
                .values
                .read_all(&schema.settings, &file, saved, self.path);
            part.element = schema.element.clone();
            part.file = Some(file);
        }
        part.settings = settings.values;
        part.resources = settings.resources;
        // A section finds the blocks of all apps under this name.
        let of_app = block_type.strip_prefix("shopify://apps/");
        let read_as = if of_app.is_some() { "@app" } else { block_type };
        part.cause_without_file = match of_app {
            Some(name) => format!("the app block {}", name_of_app_block(name)),
            None => format!("the block {block_type}"),
        };
        part.properties.insert("type".to_string(), json!(read_as));
        // "No value is returned outside the theme editor."
        let attributes = "shopify_attributes".to_string();
        part.properties.insert(attributes, Value::Null);
        self.add_blocks(&mut part, written, section);
        part
    }
}

/// `reviews/blocks/stars/0190a7b2-...` ends with a number that says nothing to people.
fn name_of_app_block(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    match parts[..] {
        [app, "blocks", block, ..] => format!("{app}/{block}"),
        _ => path.to_string(),
    }
}

/// The blocks with their names. In a preset they can be a list, where they have none.
fn blocks_in(written: &JsonValue) -> Vec<(String, &JsonValue)> {
    let Some(blocks) = written.get("blocks") else {
        return Vec::new();
    };
    let named = blocks.properties().iter();
    let named = named.map(|block| (block.name.clone(), &block.value));
    let listed = blocks.items().iter().enumerate();
    let listed = listed.map(|(index, block)| {
        // A block that the Liquid places has to have its ID there.
        let id = block.get("id").and_then(JsonValue::as_text);
        let name = id.map_or_else(|| format!("block-{}", index + 1), str::to_string);
        (name, block)
    });
    named.chain(listed).collect()
}

/// Nothing when it's anything else than a list of texts.
fn names_in(order: &JsonValue) -> Option<Vec<&str>> {
    match &order.content {
        JsonContent::List(items) => items.iter().map(JsonValue::as_text).collect(),
        _ => None,
    }
}

pub fn is_hidden(part: &JsonValue) -> bool {
    part.get("disabled").is_some_and(JsonValue::is_true)
}

/// Whether a hidden section before this one counts isn't documented.
fn add_index(part: &mut Part, index0: usize, follows_hidden: bool) {
    let known = |index: usize| -> Value {
        if follows_hidden {
            unknown("the index of a section after a hidden one")
        } else {
            json!(index)
        }
    };
    let index = known(index0 + 1);
    part.properties.insert("index".to_string(), index);
    part.properties.insert("index0".to_string(), known(index0));
}

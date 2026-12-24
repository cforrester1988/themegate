//! Reads the settings that a schema defines. Shopify accepts comments and
//! trailing commas in a schema, and so does the JSON reader of its library.

use theme_check::ast::LiquidRawTag;
use theme_check::json::JsonNode;
use theme_check::json::ObjectNode;
use theme_check::json::to_json_node;

use crate::core::report::Place;
use crate::core::report::Position;
use crate::core::shopify::source_text::SourceText;

/// A setting as a schema defines it.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    pub id: String,
    /// Such as `checkbox` or `color`.
    pub type_name: String,
    /// The type of the section's own block that has this setting.
    pub block_type: Option<String>,
    /// Only for a setting that picks metaobjects.
    pub metaobject_type: Option<MetaobjectType>,
    pub path: String,
    /// Where the ID is written.
    pub position: Position,
}

/// The type of metaobject that a file names.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaobjectType {
    pub name: String,
    pub place: Place,
}

/// What the `{% schema %}` tag of a section or block says about settings.
#[derive(Debug, PartialEq)]
pub enum Schema {
    /// The file has no such tag.
    Missing,
    /// Why it can't be used.
    Unreadable(String),
    Read {
        settings: Vec<Setting>,
        blocks: SchemaBlocks,
        /// Whether the theme editor can add the section to a template.
        has_presets: bool,
    },
}

/// The blocks that a section accepts.
#[derive(Debug, PartialEq)]
pub enum SchemaBlocks {
    /// Only blocks that the section defines itself.
    Own {
        /// Without `@app`, which stands for the blocks of apps.
        types: Vec<String>,
        /// Those of all types together.
        settings: Vec<Setting>,
    },
    /// Also blocks from the theme's `blocks` folder.
    Shared,
}

pub fn read_schema(tags: &[&LiquidRawTag], source: &SourceText) -> Schema {
    let schema = match tags {
        [] => return Schema::Missing,
        [tag] => parse_schema(tag, source),
        _ => Err("it has more than one schema".to_string()),
    };
    schema.unwrap_or_else(Schema::Unreadable)
}

fn parse_schema(tag: &LiquidRawTag, source: &SourceText) -> Result<Schema, String> {
    let json = JsonText {
        source,
        start: tag.start_tag.end,
        end: tag.end_tag.start,
    };
    let root = json.parse()?;
    let schema = root.as_object().ok_or("the schema isn't an object")?;
    Ok(Schema::Read {
        settings: json.settings_of(schema, None)?,
        blocks: json.blocks_of(schema)?,
        has_presets: match value_of(schema, "presets") {
            Some(JsonNode::Array(presets)) => !presets.children.is_empty(),
            Some(_) => true,
            None => false,
        },
    })
}

/// The settings in `config/settings_schema.json`, or why they can't be read.
pub fn read_theme_settings(source: &SourceText) -> Result<Vec<Setting>, String> {
    let json = JsonText {
        source,
        start: 0,
        end: source.text.len(),
    };
    let root = json.parse()?;
    let groups = root.as_array().ok_or("it isn't a list")?;
    let mut settings = Vec::new();
    for group in &groups.children {
        let group = group
            .as_object()
            .ok_or("it holds something that isn't a group of settings")?;
        settings.extend(json.settings_of(group, None)?);
    }
    Ok(settings)
}

/// The part of a file that is JSON.
struct JsonText<'a> {
    source: &'a SourceText,
    start: usize,
    end: usize,
}

impl JsonText<'_> {
    fn parse(&self) -> Result<JsonNode<'_>, String> {
        let text = self.source.text.get(self.start..self.end).unwrap_or("");
        to_json_node(text).map_err(|failed| {
            // These say more than what the reader stumbled over because of them.
            if text.trim().is_empty() {
                return "it's empty".to_string();
            }
            if text.starts_with('\u{feff}') {
                return "it starts with a byte order mark. Save it as UTF-8 without one"
                    .to_string();
            }
            let conflict = format!("\n{text}").find("\n<<<<<<< ");
            let line_of = |offset| self.source.position(self.start + offset).line;
            match (conflict, failed.errors.first()) {
                (Some(offset), _) => {
                    format!("line {}: a merge conflict isn't resolved", line_of(offset))
                }
                (None, Some(first)) => {
                    format!("line {}: {}", line_of(first.offset), first.error.message())
                }
                (None, None) => "it isn't valid JSON".to_string(),
            }
        })
    }

    /// The blocks a section accepts. Theme blocks use only `settings`.
    fn blocks_of(&self, schema: &ObjectNode) -> Result<SchemaBlocks, String> {
        let Some(blocks) = value_of(schema, "blocks") else {
            return Ok(SchemaBlocks::Own {
                types: Vec::new(),
                settings: Vec::new(),
            });
        };
        let blocks = blocks.as_array().ok_or("`blocks` isn't a list")?;
        let mut types = Vec::new();
        let mut settings = Vec::new();
        for block in &blocks.children {
            let block = block
                .as_object()
                .ok_or("`blocks` holds something that isn't a block")?;
            let block_type = text_of(block, "type").ok_or("a block has no `type`")?;
            // A block that the section defines itself has to have a name.
            let is_own = value_of(block, "name").is_some();
            // `@app` stands for the blocks of apps, which bring their own Liquid.
            if !is_own && block_type != "@app" {
                return Ok(SchemaBlocks::Shared);
            }
            if block_type != "@app" {
                types.push(block_type.clone());
            }
            settings.extend(self.settings_of(block, Some(block_type))?);
        }
        Ok(SchemaBlocks::Own { types, settings })
    }

    /// The settings in the `settings` list of a schema, a block or a group.
    fn settings_of(
        &self,
        owner: &ObjectNode,
        block_type: Option<String>,
    ) -> Result<Vec<Setting>, String> {
        let Some(list) = value_of(owner, "settings") else {
            return Ok(Vec::new());
        };
        let list = list.as_array().ok_or("`settings` isn't a list")?;
        let mut settings = Vec::new();
        for item in &list.children {
            let item = item
                .as_object()
                .ok_or("`settings` holds something that isn't a setting")?;
            // Headers and paragraphs are in the list too, without an ID.
            let (Some(id), Some(id_node)) = (text_of(item, "id"), value_of(item, "id")) else {
                continue;
            };
            let type_name = text_of(item, "type").unwrap_or_default();
            let picks_metaobjects = matches!(type_name.as_str(), "metaobject" | "metaobject_list");
            settings.push(Setting {
                id,
                metaobject_type: picks_metaobjects
                    .then(|| self.metaobject_type_of(item))
                    .flatten(),
                type_name,
                block_type: block_type.clone(),
                path: self.source.path.clone(),
                position: self.source.position(self.start + id_node.span().start),
            });
        }
        Ok(settings)
    }

    fn metaobject_type_of(&self, setting: &ObjectNode) -> Option<MetaobjectType> {
        let name = text_of(setting, "metaobject_type").filter(|name| !name.is_empty())?;
        let span = value_of(setting, "metaobject_type")?.span();
        // Without the quotes.
        let (start, end) = (self.start + span.start + 1, self.start + span.end - 1);
        Some(MetaobjectType {
            name,
            place: self.source.place(start, end),
        })
    }
}

/// The value with this name. When a name is there twice, JSON uses the last one.
pub fn value_of<'a>(object: &'a ObjectNode<'a>, name: &str) -> Option<&'a JsonNode<'a>> {
    let property = object
        .children
        .iter()
        .rfind(|child| child.key.value == name);
    property.map(|property| &property.value)
}

pub fn text_of(object: &ObjectNode, name: &str) -> Option<String> {
    let literal = value_of(object, name)?.as_literal()?;
    literal.value.as_str().map(str::to_string)
}

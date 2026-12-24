//! Reads JSON and keeps the line of each value, for messages about files that people
//! write by hand. Comments and trailing commas are fine, as in Shopify's own files.

use serde_json::Number;
use theme_check::json::JsonNode;
use theme_check::json::Lit;
use theme_check::json::to_json_node;

use crate::core::shopify::source_text::SourceText;

#[derive(Clone, Debug)]
pub struct JsonValue {
    pub line: usize,
    pub content: JsonContent,
}

#[derive(Clone, Debug)]
pub enum JsonContent {
    Null,
    Boolean(bool),
    Number(Number),
    Text(String),
    List(Vec<JsonValue>),
    /// In the order of the file.
    Object(Vec<JsonProperty>),
}

#[derive(Clone, Debug)]
pub struct JsonProperty {
    pub name: String,
    /// Where the name is.
    pub line: usize,
    pub value: JsonValue,
}

impl JsonValue {
    /// The value with this name in an object. When a name is there twice, JSON uses the last.
    pub fn get(&self, name: &str) -> Option<&JsonValue> {
        let found = self.properties().iter().rfind(|one| one.name == name)?;
        Some(&found.value)
    }

    /// Nothing for a value that isn't a text.
    pub fn as_text(&self) -> Option<&str> {
        match &self.content {
            JsonContent::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Those of an object. Any other value has none.
    pub fn properties(&self) -> &[JsonProperty] {
        match &self.content {
            JsonContent::Object(properties) => properties,
            _ => &[],
        }
    }

    /// Those of a list. Any other value has none.
    pub fn items(&self) -> &[JsonValue] {
        match &self.content {
            JsonContent::List(items) => items,
            _ => &[],
        }
    }

    pub fn is_true(&self) -> bool {
        matches!(self.content, JsonContent::Boolean(true))
    }
}

/// The error has the line and what's wrong there.
pub fn read_json(source: &SourceText) -> Result<JsonValue, (usize, String)> {
    let root = to_json_node(&source.text).map_err(|failed| match failed.errors.first() {
        Some(first) => (
            source.position(first.offset).line,
            first.error.message().to_string(),
        ),
        None => (1, "it isn't valid JSON".to_string()),
    })?;
    Ok(to_value(&root, source))
}

fn to_value(node: &JsonNode, source: &SourceText) -> JsonValue {
    let span = node.span();
    let content = match node {
        JsonNode::Array(list) => {
            let items = list.children.iter();
            JsonContent::List(items.map(|item| to_value(item, source)).collect())
        }
        JsonNode::Object(object) => {
            let properties = object.children.iter().map(|property| JsonProperty {
                name: property.key.value.to_string(),
                line: source.position(property.key.span.start).line,
                value: to_value(&property.value, source),
            });
            JsonContent::Object(properties.collect())
        }
        JsonNode::Literal(literal) => match &literal.value {
            Lit::Null => JsonContent::Null,
            Lit::Bool(value) => JsonContent::Boolean(*value),
            Lit::Str(text) => JsonContent::Text(text.to_string()),
            // The library turns 1.0 into 1, which Liquid prints differently.
            Lit::Num(_) => {
                let written = &source.text[span.start..span.end];
                serde_json::from_str(written).map_or_else(
                    |_| JsonContent::Text(written.to_string()),
                    JsonContent::Number,
                )
            }
        },
    };
    JsonValue {
        line: source.position(span.start).line,
        content,
    }
}

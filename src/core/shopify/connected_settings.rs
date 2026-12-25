//! Finds the settings whose value holds Liquid. The theme editor connects a setting to a
//! metafield by writing `{{ product.metafields.custom.size.value }}` as its value, and a "Custom
//! Liquid" section holds a whole piece of code.
//! <https://shopify.dev/docs/storefronts/themes/architecture/settings/dynamic-sources>

use theme_check::ast::Span;
use theme_check::json::JsonNode;
use theme_check::json::to_json_node;

use crate::core::project::files::FileKind;
use crate::core::project::files::LiquidPath;
use crate::core::report::Place;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::liquid_file::read_liquid_file;
use crate::core::shopify::schema::text_of;
use crate::core::shopify::schema::value_of;
use crate::core::shopify::source_text::SourceText;

/// The value of one setting, read as if it were a file of its own.
pub struct ConnectedSetting {
    pub liquid: LiquidFile,
    /// The value in the JSON, with its quotes.
    span: Span,
    /// Whether the JSON writes it as it is, without a `\"` or the like.
    is_literal: bool,
}

/// Where a file with JSON has values of settings.
#[derive(Clone, Copy, PartialEq)]
pub enum ValuesIn {
    /// Below each `settings`. In a schema, where that's a list of definitions, it's their
    /// defaults.
    Settings,
    /// Every text can be one.
    WholeFile,
}

impl ConnectedSetting {
    /// Where a part of the Liquid is in the JSON.
    pub fn place(&self, start: usize, end: usize, json: &SourceText) -> Place {
        if !self.is_literal {
            return json.place(self.span.start, self.span.end);
        }
        let first = self.span.start + 1;
        json.place(first + start, first + end)
    }
}

/// Only those that mention one of the words. Nothing when the JSON can't be read.
pub fn find_connected_settings(
    json: &SourceText,
    values_in: ValuesIn,
    words: &[&str],
) -> Option<Vec<ConnectedSetting>> {
    let mentions_one = |text: &str| words.iter().any(|word| text.contains(word));
    let mut found = Vec::new();
    if mentions_one(&json.text) {
        let root = to_json_node(&json.text).ok()?;
        let mut values = Vec::new();
        add_texts(&root, values_in == ValuesIn::WholeFile, &mut values);
        for (text, span) in values {
            if mentions_one(&text) {
                found.push(read_setting(text, span, json));
            }
        }
    }
    Some(found)
}

/// Every text that is the value of a setting, or is somewhere inside one.
fn add_texts(node: &JsonNode, is_in_settings: bool, texts: &mut Vec<(String, Span)>) {
    match node {
        JsonNode::Object(object) => {
            for child in &object.children {
                let is_settings = child.key.value == "settings";
                match &child.value {
                    JsonNode::Array(definitions) if is_settings && !is_in_settings => {
                        for definition in &definitions.children {
                            add_default(definition, texts);
                        }
                    }
                    value => add_texts(value, is_in_settings || is_settings, texts),
                }
            }
        }
        JsonNode::Array(array) => {
            for item in &array.children {
                add_texts(item, is_in_settings, texts);
            }
        }
        JsonNode::Literal(literal) => {
            if let Some(text) = literal.value.as_str()
                && is_in_settings
            {
                texts.push((text.to_string(), literal.span));
            }
        }
    }
}

/// Only the default of a `liquid` setting is code. The others can't hold a tag.
fn add_default(definition: &JsonNode, texts: &mut Vec<(String, Span)>) {
    if let Some(definition) = definition.as_object()
        && text_of(definition, "type").as_deref() == Some("liquid")
        && let Some(default) = value_of(definition, "default")
    {
        add_texts(default, true, texts);
    }
}

fn read_setting(text: String, span: Span, json: &SourceText) -> ConnectedSetting {
    let written = json.text.get(span.start..span.end).unwrap_or("");
    // A section group's values have the same names as a template's: those of the page.
    let path = LiquidPath {
        path: json.path.clone(),
        name: String::new(),
        kind: FileKind::Template,
    };
    ConnectedSetting {
        is_literal: written == format!("\"{text}\""),
        span,
        liquid: read_liquid_file(path, text),
    }
}

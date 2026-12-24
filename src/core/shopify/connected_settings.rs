//! Finds the settings in a JSON template or section group whose value holds Liquid. The
//! theme editor connects a setting to a metafield by writing
//! `{{ product.metafields.custom.size.value }}` as its value.
//! <https://shopify.dev/docs/storefronts/themes/architecture/settings/dynamic-sources>

use theme_check::ast::Span;
use theme_check::json::JsonNode;
use theme_check::json::to_json_node;

use crate::core::project::files::FileKind;
use crate::core::project::files::LiquidPath;
use crate::core::report::Place;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::liquid_file::read_liquid_file;
use crate::core::shopify::source_text::SourceText;

/// The value of one setting, read as if it were a file of its own.
pub struct ConnectedSetting {
    pub liquid: LiquidFile,
    /// The value in the JSON, with its quotes.
    span: Span,
    /// Whether the JSON writes it as it is, without a `\"` or the like.
    is_literal: bool,
}

impl ConnectedSetting {
    /// Where a part of the Liquid is in the JSON.
    pub fn place(&self, part: Span, json: &SourceText) -> Place {
        if !self.is_literal {
            return json.place(self.span.start, self.span.end);
        }
        let start = self.span.start + 1;
        json.place(start + part.start, start + part.end)
    }
}

/// Only those that mention one of the words. Nothing when the JSON can't be read.
pub fn find_connected_settings(json: &SourceText, words: &[&str]) -> Option<Vec<ConnectedSetting>> {
    let mentions_one = |text: &str| words.iter().any(|word| text.contains(word));
    let mut found = Vec::new();
    if mentions_one(&json.text) {
        let root = to_json_node(&json.text).ok()?;
        let mut values = Vec::new();
        add_texts(&root, false, &mut values);
        for (text, span) in values {
            if mentions_one(&text) {
                found.push(read_setting(text, span, json));
            }
        }
    }
    Some(found)
}

/// Every text that is somewhere below a `settings`.
fn add_texts(node: &JsonNode, is_in_settings: bool, texts: &mut Vec<(String, Span)>) {
    match node {
        JsonNode::Object(object) => {
            for child in &object.children {
                let is_in_settings = is_in_settings || child.key.value == "settings";
                add_texts(&child.value, is_in_settings, texts);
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

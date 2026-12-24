//! A section or a block with everything that ruby/page_parts.rb needs to print it.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Map;
use serde_json::Value;

#[derive(Clone, Default, Serialize)]
pub struct Part {
    /// What the template calls it, such as `main`. Its ID is made from this.
    pub name: String,
    /// Such as `blocks/text`. Nothing for a block that has no file of its own in the theme:
    /// those that a section defines itself, and those of apps.
    pub file: Option<String>,
    /// Why nothing can be printed for a block without a file.
    pub cause_without_file: String,
    /// Hidden in the theme editor.
    pub hidden: bool,
    /// Nothing when the schema has `"tag": null`, and for a block without a file.
    pub element: Option<Element>,
    /// What Liquid reads from `section` or `block`, beside the ID, the settings and the blocks.
    pub properties: Map<String, Value>,
    pub settings: Map<String, Value>,
    /// The settings that pick an object, by its kind: `product` has `["featured"]`.
    pub resources: BTreeMap<String, Vec<String>>,
    /// The blocks that a merchant has put in, in their order.
    pub blocks: Vec<Part>,
    /// The blocks that the Liquid places, by their ID there. Only those that the template has.
    pub static_blocks: BTreeMap<String, Part>,
}

/// The HTML element that Shopify puts around it.
#[derive(Clone, Serialize)]
pub struct Element {
    pub tag: String,
    /// Beside Shopify's own class.
    pub class: Option<String>,
}

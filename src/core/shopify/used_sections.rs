//! Finds the sections that a JSON template or section group is made of.

use theme_check::json::to_json_node;

use crate::core::shopify::schema::text_of;
use crate::core::shopify::schema::value_of;
use crate::core::shopify::source_text::SourceText;

/// Their names, such as `main-product`. Nothing when the JSON can't be read.
pub fn used_sections(json: &SourceText) -> Option<Vec<String>> {
    let root = to_json_node(&json.text).ok()?;
    let mut names = Vec::new();
    if let Some(sections) = value_of(root.as_object()?, "sections") {
        for section in &sections.as_object()?.children {
            // A template for one market leaves out the type of a section that its parent has.
            names.extend(text_of(section.value.as_object()?, "type"));
        }
    }
    Some(names)
}

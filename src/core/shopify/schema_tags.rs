//! Finds the JSON in the `{% schema %}` tags of a file, as Shopify's parser reads it. One in a
//! `{% comment %}` doesn't count.

use theme_check::ast::Document;
use theme_check::ast::LiquidRawTag;
use theme_check::ast::NodeRef;
use theme_check::ast::Span;
use theme_check::ast::visit_liquid;

use crate::core::project::schema_text::find_schema_text;
use crate::core::project::schema_text::part_on_its_lines;
use crate::core::shopify::liquid_file::does_not_run;

/// Where the JSON of a schema tag is.
pub fn json_of(tag: &LiquidRawTag) -> Span {
    Span::new(tag.start_tag.end, tag.end_tag.start)
}

/// The JSON of a section's or block's schema, on the lines that it has in the file. Of several,
/// it's the first. Nothing in a file without one.
pub fn schema_text(file: &str) -> Option<String> {
    let Ok(document) = liquid_parser::parse_liquid(file) else {
        // The rest of the file can still be fine for Shopify's own Liquid.
        return find_schema_text(file);
    };
    let json = first_json(&document)?;
    Some(part_on_its_lines(file, json.start, json.end))
}

fn first_json(document: &Document) -> Option<Span> {
    let mut first = None;
    visit_liquid(NodeRef::Document(document), |node, parents, is_exit| {
        let is_text = parents.iter().any(|parent| does_not_run(*parent));
        if let NodeRef::LiquidRawTag(tag) = node
            && tag.name == "schema"
            && !(is_exit || is_text)
            && first.is_none()
        {
            first = Some(json_of(tag));
        }
    });
    first
}

#[cfg(test)]
mod tests {
    use super::schema_text;

    #[test]
    fn only_a_schema_that_runs_is_taken() {
        let real = "{% schema %}{ \"a\": 1 }{% endschema %}";
        let other = "{% schema %}{ \"b\": 2 }{% endschema %}";
        for before in [
            format!("{{% comment %}}{other}{{% endcomment %}}\n"),
            format!("{{% raw %}}{other}{{% endraw %}}\n"),
            "{%- comment -%}{% schema %}{%- endcomment -%}\n".to_string(),
            // Shopify's parser refuses this HTML, and its Liquid is read all the same.
            "<div></span>\n".to_string(),
        ] {
            let found = schema_text(&format!("{before}{real}"));
            assert_eq!(found.as_deref(), Some("\n{ \"a\": 1 }"), "{before}");
        }
        let commented_out = format!("{{% comment %}}{other}{{% endcomment %}}");
        assert_eq!(schema_text(&commented_out), None);
        // Nothing says what a file that can't be parsed means.
        let found = schema_text(&format!("{{% endif %}}{real}"));
        assert_eq!(found.as_deref(), Some("{ \"a\": 1 }"));
    }
}

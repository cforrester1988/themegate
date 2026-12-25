//! Renders what a page has beside the sections of its JSON template: layouts, section groups,
//! Liquid templates, and the sections that no page has.

use std::collections::BTreeMap;

use super::PartKind;
use super::tests::{read, render};
use crate::core::engine::Rendered;

const HEADER_GROUP: &str = r#"{ "type": "header", "name": "Header",
    "sections": {
      "bar": { "type": "bar", "settings": { "text": "Free shipping" } },
      "off": { "type": "bar", "disabled": true } },
    "order": ["bar", "off"] }"#;
const BAR: &str = "{{ section.settings.text }} {{ section.location }} {{ section.index }} \
    {{ template.name }} {{ product.title }}\
    {% schema %}{ \"settings\": [{ \"type\": \"text\", \"id\": \"text\", \"default\": \"Hello\" }],\
    \"default\": { \"settings\": { \"text\": \"By default\" } } }{% endschema %}";
const EMPTY: &str = r#"{ "sections": {}, "order": [] }"#;

/// Every part in its usual state with the place that a user sees, and what it prints.
fn render_by_place(name: &str, files: &[(&str, &str)]) -> BTreeMap<String, Rendered> {
    let pages = read(name, files);
    let parts = pages.parts.iter().zip(render(name, files));
    let usual = parts.filter(|(part, _)| part.state.is_none());
    usual
        .map(|(part, rendered)| (part.place(), rendered))
        .collect()
}

/// The folder of a test stays, so each test that expects a file to be missing has its own.
fn texts(rendered: &BTreeMap<String, Rendered>) -> Vec<(&str, &str)> {
    let texts = rendered.iter();
    texts
        .map(|(place, rendered)| (place.as_str(), rendered.text.as_str()))
        .collect()
}

/// <https://shopify.dev/docs/storefronts/themes/architecture/section-groups> and
/// <https://shopify.dev/docs/storefronts/themes/architecture/sections#statically-render-a-section>
#[test]
fn a_layout_and_its_sections_are_rendered_for_each_kind_of_page() {
    let layout = "{% sections 'header-group' %}{{ content_for_layout }}{% render 'end' %}";
    let product = r#"{ "wrapper": "div#a.b[data-c=d]", "sections": {}, "order": [] }"#;
    let files = [
        ("layout/theme.liquid", layout),
        ("snippets/end.liquid", "{% liquid\n section 'bar' \n%}"),
        ("sections/header-group.json", HEADER_GROUP),
        ("sections/bar.liquid", BAR),
        ("templates/index.json", EMPTY),
        ("templates/product.gift.json", EMPTY),
        ("templates/product.json", product),
    ];
    let rendered = render_by_place("layout", &files);
    let group = |inner: &str| {
        format!(
            "<div id=\"shopify-section-sections--1__bar\" class=\"shopify-section\">{inner}</div>"
        )
    };
    let alone = |inner: &str| {
        format!("<div id=\"shopify-section-bar\" class=\"shopify-section\">{inner}</div>")
    };
    let layout = |inner: &str| {
        format!("<!-- sections/header-group.json -->{inner}<!-- sections/bar.liquid -->")
    };
    let expected = [
        (
            "layout/theme.liquid on templates/index.json",
            layout("<!-- templates/index.json -->"),
        ),
        (
            "layout/theme.liquid on templates/product.json",
            layout("<div id=\"a\" class=\"b\" data-c=\"d\"><!-- templates/product.json --></div>"),
        ),
        (
            "sections/bar.liquid (static) on templates/index.json",
            alone("By default static  index "),
        ),
        (
            "sections/bar.liquid (static) on templates/product.json",
            alone("By default static  product Linen shirt"),
        ),
        (
            "sections/header-group.json (bar) on templates/index.json",
            group("Free shipping header 1 index "),
        ),
        (
            "sections/header-group.json (bar) on templates/product.json",
            group("Free shipping header 1 product Linen shirt"),
        ),
    ];
    let expected: Vec<(&str, &str)> = expected
        .iter()
        .map(|(place, text)| (*place, text.as_str()))
        .collect();
    assert_eq!(texts(&rendered), expected);
}

#[test]
fn a_static_section_has_its_settings_from_settings_data() {
    let data = r#"{ "current": { "sections": { "bar": { "type": "bar",
        "settings": { "text": "Saved" } }, "off": { "type": "off", "disabled": true } } } }"#;
    let files = [
        ("config/settings_data.json", data),
        ("sections/bar.liquid", BAR),
        (
            "templates/cart.liquid",
            "{% layout none %}{% section 'bar' %}{% section 'off' %}",
        ),
        ("sections/off.liquid", "off"),
    ];
    let rendered = render_by_place("static", &files);
    // Hidden in the theme editor, so no page has it.
    let hidden = "sections/off.liquid (static) on templates/cart.liquid";
    assert!(!rendered.contains_key(hidden));
    let text = &rendered["sections/bar.liquid (static) on templates/cart.liquid"].text;
    assert!(text.contains(">Saved static  cart <"), "{text}");
}

/// The layouts are from <https://shopify.dev/docs/api/liquid/tags/layout> and
/// <https://shopify.dev/docs/storefronts/themes/architecture/templates/json-templates#schema>.
#[test]
fn a_template_chooses_its_layout_and_its_page_has_the_right_object() {
    let theme = "{{ content_for_layout }}";
    let files = [
        ("layout/theme.liquid", theme),
        ("layout/other.liquid", theme),
        (
            "templates/list-collections.liquid",
            "{% layout 'other' %}{% paginate collections by 2 %}{% for one in collections %}\
             {{ one.handle }} {% endfor %}{% endpaginate %}{{ request.path }}",
        ),
        (
            "templates/gift_card.liquid",
            "{% layout none %}{{ gift_card.balance }}",
        ),
        ("templates/robots.txt.liquid", "{{ robots.default_groups }}"),
        (
            "templates/article.liquid",
            "{% comment %}{% layout none %}{% endcomment %}{{ article.title }} {{ blog.handle }}",
        ),
        (
            "templates/404.json",
            r#"{ "layout": "other", "sections": {}, "order": [] }"#,
        ),
        (
            "templates/password.json",
            r#"{ "layout": false, "sections": {}, "order": [] }"#,
        ),
    ];
    let rendered = render_by_place("layouts", &files);
    let unknown = "[unknown: the robots of a page]";
    let expected = [
        (
            "layout/other.liquid on templates/404.json",
            "<!-- templates/404.json -->",
        ),
        (
            "layout/other.liquid on templates/list-collections.liquid",
            "<!-- templates/list-collections.liquid -->",
        ),
        (
            "layout/theme.liquid on templates/article.liquid",
            "<!-- templates/article.liquid -->",
        ),
        // These two choose another one with a tag. `gate render` drops them once it knows from
        // the engine that the tag ran.
        (
            "layout/theme.liquid on templates/gift_card.liquid",
            "<!-- templates/gift_card.liquid -->",
        ),
        (
            "layout/theme.liquid on templates/list-collections.liquid",
            "<!-- templates/list-collections.liquid -->",
        ),
        ("templates/article.liquid", "Washing linen journal"),
        ("templates/gift_card.liquid", "2500"),
        (
            "templates/list-collections.liquid",
            "all-products coming-soon /collections",
        ),
        ("templates/robots.txt.liquid", unknown),
    ];
    assert_eq!(texts(&rendered), expected);
}

/// The sections inside aren't there, so nothing may look into the text.
#[test]
fn what_is_rendered_apart_is_unknown_as_a_value() {
    for layout in [
        "{{ content_for_layout | strip }}",
        "{% assign a = content_for_layout | append: 'b' %}{{ a }}",
        "{% capture a %}{{ content_for_layout }}{% endcapture %}{{ a }}",
        "{% capture a %}{% section 'bar' %}{% endcapture %}{{ a | size }}",
        "{% section 'bar', a: 1 %}",
        "{% section content_for_layout %}",
        "{% if content_for_layout contains 'x' %}{% endif %}",
    ] {
        let files = [
            ("layout/theme.liquid", layout),
            ("sections/bar.liquid", BAR),
            ("templates/index.json", EMPTY),
        ];
        let rendered = render("apart", &files).remove(0);
        assert_eq!(rendered.unknown_values.len(), 1, "{layout}: {rendered:?}");
        assert!(!rendered.text.contains("<!--"), "{layout}: {rendered:?}");
    }
}

#[test]
fn a_wrapper_in_another_form_than_documented_is_unknown() {
    for wrapper in [
        "span",
        "div.a.b",
        "div[a]",
        "div[a=\\\"b\\\"]",
        "div[a=b",
        "#a",
        "",
    ] {
        let template = format!(r#"{{ "wrapper": "{wrapper}", "sections": {{}}, "order": [] }}"#);
        let files = [
            ("layout/theme.liquid", "{{ content_for_layout }}"),
            ("templates/index.json", template.as_str()),
        ];
        let rendered = render("wrapper", &files).remove(0);
        assert_eq!(rendered.unknown_values.len(), 1, "{wrapper}: {rendered:?}");
    }
}

#[test]
fn a_section_that_no_page_has_is_rendered_from_its_preset() {
    let text = "{{ section.settings.text }}|{{ section.location }}|{{ product.title }}|\
                {% content_for 'blocks' %}";
    let section = |schema: &str| {
        format!(
            "{text}{{% schema %}}{{ \"blocks\": [{{ \"type\": \"@theme\" }}], \"settings\": \
             [{{ \"type\": \"text\", \"id\": \"text\", \"default\": \"Default\" }}], {schema} }}\
             {{% endschema %}}"
        )
    };
    let block = "{{ block.settings.word }}{% content_for 'blocks' %}{% schema %}\
        { \"tag\": null, \"blocks\": [{ \"type\": \"@theme\" }], \
          \"settings\": [{ \"type\": \"text\", \"id\": \"word\" }] }{% endschema %}";
    let listed = section(
        r#""presets": [{ "name": "First", "settings": { "text": "Preset" }, "blocks": [
            { "type": "word", "settings": { "word": "a" }, "blocks": [
              { "type": "word", "settings": { "word": "b" } }] },
            { "type": "gone" },
            { "type": "word", "settings": { "word": "c" } }] },
          { "name": "Second" }]"#,
    );
    let named = section(
        r#""enabled_on": { "templates": ["product"] }, "presets": [{ "name": "First",
          "blocks": { "x": { "type": "word", "settings": { "word": "x" } },
            "y": { "type": "word", "settings": { "word": "y" } } },
          "block_order": ["y", "x"] }]"#,
    );
    let in_footer = section(r#""enabled_on": { "groups": ["footer"] }, "presets": [{}]"#);
    let without = section(r#""name": "Without""#);
    let files = [
        ("sections/listed.liquid", listed.as_str()),
        ("sections/named.liquid", named.as_str()),
        ("sections/in-footer.liquid", in_footer.as_str()),
        ("sections/without.liquid", without.as_str()),
        ("blocks/word.liquid", block),
    ];
    let pages = read("unused", &files);
    let is_unused = pages.parts.iter().map(|part| part.kind);
    assert!(is_unused.clone().count() == 4);
    assert!(
        is_unused
            .into_iter()
            .all(|kind| kind == PartKind::UnusedSection)
    );

    let rendered = render_by_place("unused", &files);
    let element = |name: &str, inner: &str| {
        format!(
            "<div id=\"shopify-section-template--1__{name}\" class=\"shopify-section\">{inner}</div>"
        )
    };
    let unknown = |cause: &str| format!("[unknown: {cause} a section without a page]");
    let expected = [
        (
            "sections/in-footer.liquid (preset)",
            element("in-footer", "Default|footer||"),
        ),
        (
            "sections/listed.liquid (preset)",
            element("listed", "Preset|template||ab[unknown: the block gone]c"),
        ),
        (
            "sections/named.liquid (preset)",
            element("named", "Default|template|Linen shirt|yx"),
        ),
        // Only its author knows which page it's for.
        (
            "sections/without.liquid (no preset)",
            element(
                "without",
                &format!(
                    "Default|{}|{}|",
                    unknown("section.location of"),
                    unknown("product in")
                ),
            ),
        ),
    ];
    let expected: Vec<(&str, &str)> = expected
        .iter()
        .map(|(place, text)| (*place, text.as_str()))
        .collect();
    assert_eq!(texts(&rendered), expected);
}

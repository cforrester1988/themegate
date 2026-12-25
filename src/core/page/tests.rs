//! Renders small themes and compares the HTML with what Shopify documents.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::{PageChoice, ThemePages, read_pages};
use crate::core::engine::Rendered;
use crate::core::engine::store::sample::sample_store;
use crate::core::engine::tests::{engine, temporary_folder};
use crate::core::engine::translations::default_language;
use crate::core::engine::unknown_tests::reference_list;

const SETTINGS: &str = r##"[
  { "name": "theme_info" },
  { "settings": [
    { "type": "header", "content": "Colors" },
    { "type": "color_palette", "id": "colors", "default": { "ink": "#111111", "sea": "#334fb4" } },
    { "type": "color", "id": "accent", "default": "{{ settings.colors.sea }}" },
    { "type": "text", "id": "name", "default": "from the schema" },
    { "type": "color_scheme_group", "id": "schemes", "definition": [
      { "type": "color", "id": "text", "default": "#121212" },
      { "type": "color", "id": "background", "default": "#ffffff" }
    ] }
  ] }
]"##;
const DATA: &str = r##"{
  "current": "Calm",
  "presets": { "Calm": {
    "name": "from the preset",
    "colors": { "ink": "{{ settings.colors.sea }}" },
    "schemes": { "dark": { "settings": { "text": "#eeeeee" } }, "light": { "settings": {} } }
  } }
}"##;

pub fn write_theme(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let theme = temporary_folder().join(name);
    let settings = [
        ("layout/theme.liquid", ""),
        ("config/settings_schema.json", SETTINGS),
        ("config/settings_data.json", DATA),
    ];
    for (path, text) in settings.iter().chain(files) {
        let file = theme.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    theme
}

pub fn read(name: &str, files: &[(&str, &str)]) -> ThemePages {
    let list = reference_list();
    let list_folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs/data");
    let store = sample_store(&list).unwrap();
    let theme = write_theme(name, files);
    let language = default_language(&theme).map_err(|problem| problem.message);
    let wanted = PageChoice {
        language: &language.unwrap().unwrap_or("en".to_string()),
        states: true,
        skips_unchanged: true,
        strict_names: false,
    };
    read_pages(&theme, &list_folder, &list, store, &wanted)
        .map_err(|problem| problem.message)
        .unwrap()
}

pub fn render(name: &str, files: &[(&str, &str)]) -> Vec<Rendered> {
    let pages = read(name, files);
    assert_eq!(pages.problems, []);
    let renders: Vec<_> = pages.parts.iter().map(|one| one.render.clone()).collect();
    let results = engine().render_all(&pages.shared, &renders).unwrap();
    results.into_iter().map(Result::unwrap).collect()
}

/// Renders a section with these settings in its schema, and `text` as its Liquid.
fn render_settings(name: &str, settings: &str, saved: &str, text: &str) -> Rendered {
    let section = format!("{text}{{% schema %}}{{ \"settings\": {settings} }}{{% endschema %}}");
    let template = format!(
        r#"{{ "sections": {{ "a": {{ "type": "a", "settings": {saved} }} }}, "order": ["a"] }}"#
    );
    let files = [
        ("sections/a.liquid", section.as_str()),
        ("templates/product.json", template.as_str()),
    ];
    render(name, &files).remove(0)
}

fn causes(rendered: &Rendered) -> Vec<&str> {
    let values = rendered.unknown_values.iter();
    values.map(|value| value.cause.as_str()).collect()
}

/// The wrappers, the nesting, the order and what each file can read are from
/// <https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks>.
#[test]
fn a_section_prints_its_blocks_inside_their_elements() {
    let section = r#"{{ section.index }}/{{ section.location }}|
{%- content_for 'block', type: 'price', id: 'price', label: 'Now' -%}
{%- content_for 'block', type: 'price', id: 'hidden' -%}
{%- content_for 'block', type: 'price', id: 'changed' -%}
{%- content_for 'blocks' -%}
{% schema %}{ "tag": "aside", "class": "wide", "blocks": [{ "type": "@theme" }] }{% endschema %}"#;
    let group = r#"{{ block.settings.title }}[{% content_for 'blocks' %}]
{%- schema -%}{ "class": "group", "settings": [
  { "type": "text", "id": "title", "default": "Group" }] }{% endschema %}"#;
    let price = r#"{{ label }}{{ secret }}{{ block.settings.size }}
{%- schema -%}{ "tag": null, "settings": [
  { "type": "range", "id": "size", "default": 5 }] }{% endschema %}"#;
    let template = r#"/* Written by the theme editor */
{ "sections": {
    "off": { "type": "a", "disabled": true },
    "main": { "type": "a",
      "blocks": {
        "second": { "type": "group" },
        "first": { "type": "group", "settings": { "title": "Outer" },
          "blocks": {
            "inner": { "type": "group", "settings": { "title": "Inner" } },
            "off": { "type": "group", "disabled": true } },
          "block_order": ["off", "inner"] },
        "hidden": { "type": "price", "static": true, "disabled": true },
        "changed": { "type": "price", "static": true, "settings": { "size": 7 } } },
      "block_order": ["first", "second"] },
    "unused": { "type": "a" } },
  "order": ["main", "off"] }"#;
    let files = [
        ("sections/a.liquid", section),
        ("blocks/group.liquid", group),
        ("blocks/price.liquid", price),
        ("templates/index.json", template),
    ];
    let rendered = render("blocks", &files).remove(0);
    let id = "template--1__main";
    let block = |name: &str, inner: &str| {
        format!(
            "<div id=\"shopify-block-{id}__{name}\" class=\"shopify-block group\">{inner}</div>"
        )
    };
    let inner = block("first__inner", "Inner[]");
    let expected = format!(
        "<aside id=\"shopify-section-{id}\" class=\"shopify-section wide\">1/template|Now57\
         {}{}</aside>",
        block("first", &format!("Outer[{inner}]")),
        block("second", "Group[]")
    );
    assert_eq!(rendered.text, expected);
    assert_eq!(rendered.errors, []);
    assert_eq!(rendered.unknown_values, []);
}

/// Those that a merchant has hidden aren't there. Whether the ones that the Liquid places
/// are, no page says.
#[test]
fn a_loop_over_blocks_has_only_those_that_show() {
    let text =
        "<{{ section.blocks.size }}{% for block in section.blocks %} {{ block.id }}{% endfor %}>";
    let template = |more: &str| {
        format!(
            r#"{{ "sections": {{ "a": {{ "type": "a", "blocks": {{ "x": {{ "type": "x", "disabled": true }},
            "y": {{ "type": "x" }}{more} }}, "block_order": ["x", "y"] }} }}, "order": ["a"] }}"#
        )
    };
    let (without, with) = (
        template(""),
        template(r#", "z": { "type": "x", "static": true }"#),
    );
    let files = [
        ("sections/a.liquid", text),
        ("templates/cart.json", without.as_str()),
        ("templates/index.json", with.as_str()),
    ];
    let rendered = render("hidden-blocks", &files);
    let expected = "<1 template--1__a__y>";
    assert!(rendered[0].text.contains(expected), "{}", rendered[0].text);
    assert_eq!(causes(&rendered[0]), Vec::<&str>::new());
    assert_eq!(
        causes(&rendered[1]),
        ["section.blocks beside static blocks"]
    );
}

/// The blocks after it still print, and an app block before it hides nothing.
#[test]
fn a_block_that_cannot_be_parsed_has_the_mistake_itself() {
    let template = r#"{ "sections": { "a": { "type": "a", "blocks": {
        "app": { "type": "shopify://apps/reviews/blocks/stars/1" },
        "bad": { "type": "bad" }, "good": { "type": "good" } } } }, "order": ["a"] }"#;
    let files = [
        ("sections/a.liquid", "\n{% content_for 'blocks' %}"),
        ("blocks/bad.liquid", "\n\n{% if %}{% endif %}"),
        ("blocks/good.liquid", "still here"),
        ("templates/index.json", template),
    ];
    let rendered = render("bad-block", &files).remove(0);
    let places: Vec<_> = rendered
        .errors
        .iter()
        .map(|one| (one.name.as_str(), one.line))
        .collect();
    assert_eq!(places, [("blocks/bad", Some(3))]);
    assert!(rendered.text.contains("still here"), "{}", rendered.text);
}

/// <https://shopify.dev/docs/storefronts/themes/architecture/locales/storefront-locale-files#the-default-locale-file>
#[test]
fn the_default_locale_file_sets_the_language() {
    for (file, language) in [("fr.default.json", "fr"), ("en-GB.default.json", "en-GB")] {
        let locale = format!("locales/{file}");
        let files = [
            (locale.as_str(), r#"{ "a": "Oui" }"#),
            (
                "sections/a.liquid",
                "<{{ 'a' | t }} {{ request.locale.iso_code }}>{{ 'b' | t }}",
            ),
            (
                "templates/index.json",
                r#"{ "sections": { "a": { "type": "a" } }, "order": ["a"] }"#,
            ),
        ];
        let rendered = render(language, &files).remove(0);
        let expected = format!("<Oui {language}>");
        assert!(rendered.text.contains(&expected), "{}", rendered.text);
        let messages: Vec<_> = rendered
            .errors
            .iter()
            .map(|one| one.message.clone())
            .collect();
        assert_eq!(messages, [format!("missing translation b in {language}")]);
    }
}

/// The order in which `closest` looks is described at
/// <https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks/dynamic-sources>.
#[test]
fn closest_and_dynamic_sources_find_the_nearest_product() {
    let title = r#"{{ block.settings.text }}={{ closest.product.title }};
{%- schema -%}{ "tag": null, "settings": [{ "type": "text", "id": "text" }] }{% endschema %}"#;
    let card = r#"{% content_for 'blocks' %}
{%- schema -%}{ "tag": null, "settings": [{ "type": "product", "id": "product" }] }{% endschema %}"#;
    let list = r#"{% for product in collections.summer.products %}
{%- content_for 'block', type: 'title', id: 'in-loop', closest.product: product -%}{% endfor -%}
{%- content_for 'blocks' -%}{% schema %}{ "tag": null }{% endschema %}"#;
    let text = r#""settings": { "text": "<{{ closest.product.title }}>" }"#;
    let picked = r#""settings": { "product": "wool-blanket" }"#;
    let from_page = r#""settings": { "product": "{{ closest.product }}" }"#;
    let inner =
        format!(r#""blocks": {{ "t": {{ "type": "title", {text} }} }}, "block_order": ["t"]"#);
    let template = format!(
        r#"{{ "sections": {{ "list": {{ "type": "list", "blocks": {{
          "in-loop": {{ "type": "title", "static": true, {text} }},
          "page": {{ "type": "title", {text} }},
          "picked": {{ "type": "card", {picked}, {inner} }},
          "empty": {{ "type": "card", {inner} }},
          "same": {{ "type": "card", {from_page}, {inner} }}
        }}, "block_order": ["page", "picked", "empty", "same"] }} }}, "order": ["list"] }}"#
    );
    let files = [
        ("sections/list.liquid", list),
        ("blocks/title.liquid", title),
        ("blocks/card.liquid", card),
        ("templates/product.json", template.as_str()),
        ("templates/product.gift.json", template.as_str()),
    ];
    // The second product template shows the same product. Between them are the other states.
    let results = render("closest", &files);
    for rendered in [&results[0], &results[4]] {
        let expected = [
            "<Linen shirt>=Linen shirt;",
            "<Straw hat>=Straw hat;",
            "<Linen shirt>=Linen shirt;",
            "<Wool blanket>=Wool blanket;",
            // A setting without a product hides the one further out.
            "<>=;",
            "<Linen shirt>=Linen shirt;",
        ];
        assert_eq!(rendered.text, expected.concat());
        assert_eq!(rendered.errors, []);
        assert_eq!(rendered.unknown_values, []);
    }
}

#[test]
fn the_themes_settings_come_from_the_preset_and_the_schema() {
    let text = "{{ settings.name }} {{ settings.accent }} {{ settings.accent.hue }} \
                {{ settings.colors.ink }}{% for color in settings.colors %} {{ color }}{% endfor %} \
                {% for scheme in settings.schemes %}{{ scheme }}:{{ scheme.settings.text }}/\
                {{ scheme.settings.background }} {% endfor %}\
                {{ section.settings.wrong }} {{ section.settings.unset.settings.text }}";
    let settings = r#"[
        { "type": "color_scheme", "id": "wrong", "default": "light" },
        { "type": "color_scheme", "id": "unset" }]"#;
    let rendered = render_settings("theme-settings", settings, r#"{ "wrong": "gone" }"#, text);
    let expected = "from the preset #334fb4 227 #334fb4 #334fb4 #334fb4 dark:#eeeeee/#ffffff \
                    light:#121212/#ffffff light #eeeeee";
    assert!(rendered.text.contains(expected), "{}", rendered.text);
    assert_eq!(rendered.unknown_values, []);
}

/// Each with what the page on input settings says about a setting without a value.
#[test]
fn settings_without_a_value_have_the_documented_one() {
    let cases = [
        ("checkbox", "false"),
        ("number", "nil"),
        ("text", "blank"),
        ("textarea", "blank"),
        ("html", "blank"),
        ("richtext", "empty"),
        ("inline_richtext", "blank"),
        ("liquid", "blank"),
        ("color_background", "''"),
        ("text_alignment", "'left'"),
        ("select", "'first'"),
        ("radio", "'first'"),
        ("image_picker", "nil"),
        ("url", "nil"),
        ("video", "nil"),
        ("video_url", "nil"),
        ("color", "blank"),
        ("article", "blank"),
        ("article_list", "blank"),
        ("blog", "blank"),
        ("collection", "blank"),
        ("collection_list", "blank"),
        ("link_list", "blank"),
        ("metaobject", "blank"),
        ("metaobject_list", "blank"),
        ("page", "blank"),
        ("product", "blank"),
        ("product_list", "blank"),
    ];
    let settings: Vec<_> = cases
        .iter()
        .map(|(setting_type, _)| {
            let options = json!([{ "value": "first" }, { "value": "second" }]);
            json!({ "type": setting_type, "id": setting_type, "options": options })
        })
        .collect();
    let checks: String = cases
        .iter()
        .map(|(setting_type, expected)| {
            format!(
                "{{% unless section.settings.{setting_type} == {expected} %}}{setting_type} \
                 {{% endunless %}}"
            )
        })
        .collect();
    let text = format!("<{checks}{{{{ section.settings.product }}}}>");
    let rendered = render_settings("no-values", &json!(settings).to_string(), "{}", &text);
    assert!(rendered.text.contains("<>"), "{}", rendered.text);
    assert_eq!(rendered.unknown_values, []);

    // A range and a font need a default, and nothing says what this is as a condition.
    let settings = r#"[{ "type": "range", "id": "range" }, { "type": "product", "id": "product" },
            { "type": "text", "id": "text" }]"#;
    let text = "{{ section.settings.range }}{% if section.settings.product %}yes{% endif %}\
                {% if section.settings.text and section.settings.text != '' %}yes{% endif %}";
    let rendered = render_settings("no-default", settings, "{}", text);
    assert_eq!(
        causes(&rendered),
        [
            "a range setting without a value",
            "what a product setting without a value is, outside of a comparison with blank",
            "whether a text setting without a value equals ''",
        ]
    );
    assert_eq!(rendered.undecided_places.len(), 1);
}

#[test]
fn settings_that_pick_something_get_the_object() {
    let settings = r#"[
        { "type": "product", "id": "sample" }, { "type": "collection", "id": "real" },
        { "type": "product_list", "id": "list" }, { "type": "image_picker", "id": "image" },
        { "type": "url", "id": "link" }, { "type": "url", "id": "path" },
        { "type": "video_url", "id": "video" }, { "type": "font_picker", "id": "font" },
        { "type": "link_list", "id": "menu", "default": "main-menu" }]"#;
    let saved = r#"{
        "sample": "clay-mug", "real": "sale", "list": ["clay-mug", "gone"],
        "image": "shopify://shop_images/hero.jpg", "link": "shopify://collections/sale",
        "path": "/pages/about#top", "video": "https://www.youtube.com/watch?v=_9VUPq3SxOc",
        "font": "assistant_i7" }"#;
    let text = "{% assign s = section.settings %}<\
        {{ s.sample }} {{ s.sample.title }} {{ all_products[s.sample].title }}|\
        {{ s.real }} {{ s.real.url }} {{ s.real.products.size }} {{ collections.size }}|\
        {{ s.list.count }}{% for product in s.list %} {{ product.handle }}{% endfor %}|\
        {{ s.image }}|\
        {{ s.link }} {{ s.link.type }} {{ s.link.object.handle }}|\
        {{ s.path }} {{ s.path.type }}|{{ s.video }} {{ s.video.type }} {{ s.video.id }}|\
        {{ s.font.family }} {{ s.font.style }} {{ s.font.weight }}|{{ s.menu.title }}>";
    let rendered = render_settings("picked", settings, saved, text);
    let expected = "<clay-mug Clay mug Clay mug|sale /collections/sale 2 4|2 clay-mug gone|\
        files/hero.jpg|/collections/sale collection_link sale|/pages/about#top relative_link|\
        https://www.youtube.com/watch?v=_9VUPq3SxOc youtube _9VUPq3SxOc|\
        Assistant italic 700|Main menu>";
    assert!(rendered.text.contains(expected), "{}", rendered.text);
    assert_eq!(rendered.errors, []);
    assert_eq!(rendered.unknown_values, []);
}

#[test]
fn a_value_that_does_not_fit_its_setting_is_unknown() {
    let settings = r#"[
        { "type": "checkbox", "id": "a" }, { "type": "color", "id": "b" },
        { "type": "select", "id": "c", "options": [{ "value": "x" }] },
        { "type": "text", "id": "d" }, { "type": "text", "id": "e", "default": "t:gone" },
        { "type": "metaobject", "id": "f" }, { "type": "new_type", "id": "g" },
        { "type": "textarea", "id": "h" }, { "type": "text", "id": "i", "default": "x" }]"#;
    let saved = r#"{ "a": "yes", "b": "red", "c": "y", "d": "{{ product.title | upcase }}",
        "f": "author", "h": "{{ product.title }}", "i": null, "old": 1 }"#;
    let ids = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "old"];
    let text = ids.map(|id| format!("{{{{ section.settings.{id} }}}}"));
    let rendered = render_settings("misfits", settings, saved, &text.concat());
    assert_eq!(
        causes(&rendered),
        [
            "a checkbox setting with a value of another kind",
            "a color setting with a value of another kind",
            "a select setting with a value of another kind",
            "Liquid in a setting that is more than the name of a value",
            "the theme editor's text gone",
            "a chosen metaobject",
            "a new_type setting without a value",
            "Liquid in a textarea setting",
            "a setting that is saved as null",
            "a saved setting that the schema doesn't have",
        ]
    );
}

#[test]
fn a_snippet_knows_when_there_is_no_block() {
    let text = "{% render 'a' %}{% for block in section.blocks %}{% render 'a' %}{% endfor %}";
    let template = |blocks: &str| {
        format!(
            r#"{{ "sections": {{ "a": {{ "type": "a", "blocks": {blocks} }} }}, "order": ["a"] }}"#
        )
    };
    let (without, with) = (template("{}"), template(r#"{ "b": { "type": "b" } }"#));
    let files = [
        ("sections/a.liquid", text),
        ("snippets/a.liquid", "<{{ block.type }}>"),
        ("templates/cart.json", without.as_str()),
        ("templates/index.json", with.as_str()),
    ];
    let rendered = render("no-block", &files);
    assert!(rendered[0].text.contains("<>"), "{}", rendered[0].text);
    assert_eq!(causes(&rendered[0]), Vec::<&str>::new());
    assert_eq!(causes(&rendered[1]), ["block isn't in the data"]);
}

/// Shopify's page only shows it for sections and blocks.
#[test]
fn liquid_in_a_setting_of_the_theme_is_unknown() {
    let files = [
        (
            "config/settings_data.json",
            r#"{ "current": { "name": "{{ shop.name }}" } }"#,
        ),
        ("sections/a.liquid", "{{ settings.name }}"),
        (
            "templates/index.json",
            r#"{ "sections": { "a": { "type": "a" } }, "order": ["a"] }"#,
        ),
    ];
    let rendered = render("theme-liquid", &files).remove(0);
    assert_eq!(
        causes(&rendered),
        ["Liquid in a setting of the theme itself"]
    );
}

/// The rule of ruby/partly_known.rb for the values that only pages have.
#[test]
fn what_is_not_documented_about_a_settings_value_is_unknown() {
    let values = [
        ("section.settings", "what all settings together are"),
        ("closest", "what closest is by itself"),
        (
            "settings.colors",
            "what a color palette is, outside of a loop",
        ),
        (
            "section.settings.product",
            "what a product setting without a value is, outside of a comparison with blank",
        ),
    ];
    let settings = r#"[{ "type": "product", "id": "product" }]"#;
    for filter in ["size", "first", "json", "upcase"] {
        let text = values.map(|(value, _)| format!("{{{{ {value} | {filter} }}}}"));
        let rendered = render_settings("undocumented", settings, "{}", &text.concat());
        assert_eq!(
            causes(&rendered),
            values.map(|(_, cause)| cause),
            "{filter}"
        );
    }
}

/// `[unknown: ...]` in an output leaves it unknown, and so does an error because of one.
#[test]
fn output_tags_are_counted() {
    let settings = r#"[{ "type": "range", "id": "no" }]"#;
    let text = "{% for i in (1..3) %}{{ i }}{% endfor %}{% liquid\necho 'a'\n%}{{ gone }}\
                {% assign a = section.settings.no %}{{ a }}{{ a | plus: 1 }}{{ 1 | divided_by: 0 }}";
    let rendered = render_settings("counted", settings, "{}", text);
    assert_eq!((rendered.outputs.known, rendered.outputs.unknown), (6, 2));
    assert_eq!(rendered.errors.len(), 1);
}

/// Such a setting is read again behind an undecided condition, and has to stay the same list.
#[test]
fn a_list_from_a_setting_is_paginated_behind_an_undecided_condition_too() {
    let text = "{% if content_for_header %}{% paginate section.settings.list.products by 2 %}\
        {{ section.settings.list.products.size }}{% endpaginate %}{% endif %}";
    let rendered = render_settings(
        "paginate-setting",
        r#"[{ "type": "collection", "id": "list" }]"#,
        r#"{ "list": "all-products" }"#,
        text,
    );
    assert!(rendered.text.contains(">2<"), "{}", rendered.text);
}

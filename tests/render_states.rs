//! Runs `gate render` on small themes with mistakes that only some products, pages or languages
//! show, and with data of the theme's own.

mod common;

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use serde_json::Value;
use serde_json::json;

use common::render_report;
use common::small_themes::theme;

/// A page with one section, which has the name of the page.
fn page(section: &str) -> String {
    format!(r#"{{ "sections": {{ "main": {{ "type": "{section}" }} }}, "order": ["main"] }}"#)
}

/// The line of each mistake, with its places.
fn found(name: &str, theme: &Path, options: &[&str]) -> Vec<(u64, String)> {
    let (_, report) = render_report(name, theme, options);
    assert_eq!(report["finished"], true, "{report}");
    let findings = report["findings"].as_array().unwrap().iter();
    findings
        .map(|finding| {
            let places = finding["seenIn"].as_array().unwrap().iter();
            let places: Vec<&str> = places.map(|place| place.as_str().unwrap()).collect();
            let line = finding["start"]["line"].as_u64().unwrap();
            (line, places.join(", "))
        })
        .collect()
}

/// `{{ 1 | divided_by: 0 }}` on a line of its own for each condition.
fn mistakes_if(conditions: &[&str]) -> String {
    let lines = conditions.iter().map(|condition| {
        format!("{{% if {condition} %}}{{{{ 1 | divided_by: 0 }}}}{{% endif %}}\n")
    });
    lines.collect()
}

#[test]
fn a_mistake_is_reported_once_with_the_state_it_needs() {
    let product = mistakes_if(&[
        "product.available == false",
        "product.has_only_default_variant and product.featured_image",
        "product.media.size == 0",
        "product",
    ]);
    let collection = mistakes_if(&["collection.products.size == 0"]);
    let search = mistakes_if(&[
        "search.performed and search.results_count == 0",
        "search.performed == false",
    ]);
    let header = mistakes_if(&["cart.empty?"]);
    let templates = ["product", "collection", "cart", "search"].map(page);
    let theme = theme(
        "render-states",
        &[
            ("sections/product.liquid", &product),
            ("sections/collection.liquid", &collection),
            ("sections/cart.liquid", "{{ cart.item_count }}"),
            ("sections/search.liquid", &search),
            ("sections/header.liquid", &header),
            (
                "layout/theme.liquid",
                "{% section 'header' %}{{ content_for_layout }}",
            ),
            ("templates/product.json", &templates[0]),
            ("templates/collection.json", &templates[1]),
            ("templates/cart.json", &templates[2]),
            ("templates/search.json", &templates[3]),
        ],
    );
    let expected = [
        (
            1,
            "templates/collection.json (main) with an empty collection",
        ),
        // The header shows the cart on every page, and only the cart page is also empty.
        (
            1,
            "sections/header.liquid (static) on templates/cart.json with an empty cart",
        ),
        (1, "templates/product.json (main) with a sold-out product"),
        (
            2,
            "templates/product.json (main) with a product that has one variant",
        ),
        (
            3,
            "templates/product.json (main) with a product without a picture",
        ),
        // Every product shows this one.
        (4, "templates/product.json (main)"),
        (1, "templates/search.json (main) without results"),
        (2, "templates/search.json (main) before a search"),
    ];
    let expected = expected.map(|(line, place)| (line, place.to_string()));
    assert_eq!(found("render-states", &theme, &[]), expected);
}

/// The French file lacks the text of the button, and a mistake is on the page in any language.
fn theme_in_two_languages(name: &str, extra_files: &[(&str, &str)]) -> PathBuf {
    let page = page("card");
    let files = [
        (
            "sections/card.liquid",
            "{{ 'button' | t }}\n{{ 1 | divided_by: 0 }}\n\
             {{ request.locale.iso_code }} {{ shop.published_locales.size }}\n\
             {{- localization.available_languages.size }} {{ request.locale.root_url }}",
        ),
        ("templates/index.json", &page),
        ("locales/en.default.json", r#"{ "button": "Buy" }"#),
        ("locales/fr.json", "{}"),
    ];
    theme(name, &[&files, extra_files].concat())
}

const TWO_LANGUAGES: &str = r#"{ "globals": { "shop": { "published_locales": [
    { "iso_code": "fr", "root_url": "/fr" },
    { "iso_code": "de" },
    { "iso_code": "en", "primary": true, "root_url": "/" }
] } } }"#;

#[test]
fn a_missing_translation_is_found_in_each_language_that_is_rendered() {
    let usual = (2, "templates/index.json (main)".to_string());
    let in_french = |line| (line, "templates/index.json (main), in fr".to_string());

    let theme = theme_in_two_languages("render-one-language", &[]);
    assert_eq!(
        found("render-one-language", &theme, &[]),
        std::slice::from_ref(&usual)
    );
    assert_eq!(
        found("render-one-language", &theme, &["--language", "fr"]),
        [in_french(1), in_french(2)]
    );
    let options = ["--language", "de"];
    let (code, report) = render_report("render-one-language", &theme, &options);
    assert_eq!(code, Some(2));
    assert_eq!(report["problems"][0]["code"], "wrong-options");

    let data = [("tests/store/shop.json", TWO_LANGUAGES)];
    let theme = theme_in_two_languages("render-two-languages", &data);
    assert_eq!(
        found("render-two-languages", &theme, &[]),
        [in_french(1), usual]
    );
    let (folder, report) = html_of("render-two-languages", &theme);
    assert_eq!(report["rendered"]["languages"], json!(["en", "fr"]));
    let left_out = "the language de, which the theme has no file for";
    assert_eq!(report["rendered"]["leftOut"], json!({ left_out: 1 }));
    // French is rendered as the only language of a shop.
    let page = "templates/index.json/main.html";
    let read = |path: &str| fs::read_to_string(folder.join(path)).unwrap();
    assert!(read(page).contains("en 33 /<"), "{}", read(page));
    let french = read(&format!("languages/fr/{page}"));
    assert!(french.contains("fr 11 /<"), "{french}");
}

/// Renders into a new folder.
fn html_of(name: &str, theme: &Path) -> (PathBuf, Value) {
    let folder = theme.with_file_name(format!("{name}-html"));
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    let options = ["--output", folder.to_str().unwrap()];
    let (_, report) = render_report(name, theme, &options);
    assert_eq!(report["finished"], true, "{report}");
    (folder, report)
}

#[test]
fn a_theme_adds_objects_and_changes_those_of_the_sample_store() {
    let data = r#"{
        "product": {
            "linen-shirt": { "title": "Our shirt" },
            "gift-box": { "$handle": "clay-mug", "title": "Gift box" },
            "bare": { "title": "Bare" }
        },
        "collection": { "all-products": { "products": [
            { "$handle": "gift-box" }, { "$handle": "bare" },
            { "$handle": "straw-hat", "available": false }
        ] } },
        "globals": { "shop": { "name": "Our shop" } }
    }"#;
    let product = "<{{ product.title }} {{ product.vendor }}, {{ shop.name }} {{ shop.currency }}>";
    let collection = "<{% for product in collection.products %}{{ product.title }} \
        {{ product.url }} {{ product.available }}; {% endfor %}{{ all_products['straw-hat'].available }}>";
    let theme = theme(
        "render-own-data",
        &[
            ("sections/product.liquid", product),
            ("sections/collection.liquid", collection),
            ("templates/product.json", &page("product")),
            ("templates/collection.json", &page("collection")),
            ("tests/store/data.json", data),
        ],
    );
    let (folder, _) = html_of("render-own-data", &theme);
    for (page, expected) in [
        ("product", "<Our shirt Sample maker, Our shop USD>"),
        (
            "collection",
            "<Gift box /products/gift-box true; \
             Bare [unknown: product.url isn't in the data] \
             [unknown: product.available isn't in the data]; \
             Straw hat /products/straw-hat false; true>",
        ),
    ] {
        let file = folder.join(format!("templates/{page}.json/main.html"));
        let html = fs::read_to_string(file).unwrap();
        assert!(html.contains(expected), "{html}");
    }
}

#[test]
fn a_mistake_in_a_themes_data_ends_the_run_with_its_line() {
    let data = "{\n\"product\": {\n\"linen-shirt\": { \"titel\": \"Shirt\" },\n\
        \"new\": { \"collections\": [{ \"$handle\": \"sale\" }] }\n},\n\
        \"globals\": { \"product\": {}, \"shop\": {}, \"theme\": 5,\n\
        \"current_page\": 2, \"cart\": null },\n\
        \"collection\": { \"summer\": null }\n}";
    let other = r#"{ "product": { "new": {} } }"#;
    let files = [
        ("tests/store/a.json", data),
        ("tests/store/b.json", other),
        // Only the JSON files are read.
        ("tests/store/notes.md", "{"),
    ];
    let theme = theme("render-broken-data", &files);
    let (code, report) = render_report("render-broken-data", &theme, &[]);
    assert_eq!(code, Some(2));
    assert_eq!(report["finished"], false);
    let problem = &report["problems"][0];
    assert_eq!(problem["code"], "bad-data");
    assert_eq!(problem["path"], "tests/store/a.json");
    let message = problem["message"].as_str().unwrap();
    for line in [
        "tests/store/a.json:3: `product` has no property `titel`",
        "tests/store/a.json:4: the data has no `collection/sale`",
        "tests/store/a.json:6: `product` can't be set for all pages.",
        "tests/store/a.json:6: this has to be an object of the type `theme`, not a number",
        "tests/store/a.json:7: `current_page` can't be set for all pages.",
        "tests/store/a.json:7: `cart` is there in every shop, so it can't be null",
        "tests/store/a.json:8: the collection `summer` has to be an object, not null",
        "tests/store/b.json:1: there is another product `new`",
    ] {
        assert!(message.contains(line), "{message}");
    }
}

/// A layout with sections, and pages with a sold-out product and an empty cart.
#[test]
fn a_section_that_only_one_state_has_is_rendered_there() {
    let mistake = "{{ 1 | divided_by: 0 }}";
    let theme = theme(
        "render-only-in-state",
        &[
            (
                "layout/theme.liquid",
                "{% if cart.empty? %}{% section 'free-shipping' %}{% endif %}\n\
                 {% section 'breadcrumbs' %}{{ content_for_layout }}",
            ),
            ("sections/free-shipping.liquid", mistake),
            // It doesn't say `product`.
            (
                "sections/breadcrumbs.liquid",
                "{% unless all_products[handle].available or handle == blank %}\n\
                 {{ 1 | divided_by: 0 }}{% endunless %}",
            ),
            ("sections/notify-me.liquid", mistake),
            (
                "templates/product.liquid",
                "{% unless product.available %}{% section 'notify-me' %}{% endunless %}",
            ),
            (
                "templates/cart.liquid",
                "{% if cart.empty? %}{% layout 'gone' %}{% endif %}",
            ),
            ("templates/search.liquid", "{{ search.terms }}"),
        ],
    );
    let (code, report) = render_report("render-only-in-state", &theme, &[]);
    assert_eq!(code, Some(2));
    let problems = report["problems"].as_array().unwrap().iter();
    let problems: Vec<&str> = problems
        .map(|one| one["message"].as_str().unwrap())
        .collect();
    let missing = "templates/cart.liquid with an empty cart asks for layout/gone.liquid, \
        which isn't there";
    assert_eq!(problems, [missing]);

    fs::write(theme.join("templates/cart.liquid"), "{{ cart.item_count }}").unwrap();
    let expected = [
        (
            2,
            "sections/breadcrumbs.liquid (static) on templates/product.liquid with a sold-out product",
        ),
        (
            1,
            "sections/free-shipping.liquid (static) on templates/cart.liquid with an empty cart",
        ),
        (
            1,
            "sections/notify-me.liquid (static) on templates/product.liquid with a sold-out product",
        ),
    ];
    let expected = expected.map(|(line, place)| (line, place.to_string()));
    assert_eq!(found("render-only-in-state", &theme, &[]), expected);
}

/// Lists these languages, with the first as the main one.
fn data_with_languages(codes: &[&str]) -> String {
    let locales = codes.iter().map(|code| {
        let is_main = *code == codes[0];
        json!({ "iso_code": code, "primary": is_main })
    });
    let locales: Vec<Value> = locales.collect();
    json!({ "globals": { "shop": { "published_locales": locales } } }).to_string()
}

#[test]
fn a_region_uses_the_texts_of_its_language_and_a_theme_without_texts_needs_none() {
    let data = data_with_languages(&["en", "fr-CA"]);
    let template = "{% layout 'theme' %}{% layout none %}\
        {{ 'button' | t }}";
    let name = "render-region";
    let files = [
        ("templates/search.liquid", template),
        ("locales/en.default.json", r#"{ "button": "Buy" }"#),
        ("locales/fr.json", r#"{ "button": "Acheter" }"#),
        ("tests/store/shop.json", data.as_str()),
    ];
    let theme_with_texts = theme(name, &files);
    let (folder, report) = html_of(name, &theme_with_texts);
    assert_eq!(report["rendered"]["languages"], json!(["en", "fr-CA"]));
    // It's the same in every state and language, so it's told once.
    let left_out = "the layout of templates/search.liquid, because more than one `layout` tag ran";
    assert_eq!(report["rendered"]["leftOut"], json!({ left_out: 1 }));
    let page = folder.join("languages/fr-CA/templates/search.liquid.html");
    assert_eq!(fs::read_to_string(page).unwrap(), "Acheter");
    let french = render_report(name, &theme_with_texts, &["--language", "fr-CA"]).1;
    assert_eq!(french["finished"], true, "{french}");

    let name = "render-without-texts";
    let data = data_with_languages(&["en"]);
    let files = [
        ("templates/search.liquid", "{{ search.terms }}"),
        ("tests/store/shop.json", data.as_str()),
    ];
    let (_, report) = html_of(name, &theme(name, &files));
    assert_eq!(report["rendered"]["languages"], json!(["en"]));
    assert_eq!(report["rendered"]["leftOut"], json!({}));
}

#[test]
fn a_state_shows_the_data_of_the_theme_and_is_left_out_when_its_name_is_wrong() {
    let data = json!({
        "product": {
            "clay-mug": { "variants": [{ "title": "Small" }, { "title": "Large" }] },
            "cotton-scarf": { "title": "Our scarf" },
        },
        "globals": { "cart": { "currency": { "iso_code": "EUR" } } },
    });
    let name = "render-states-own-data";
    let files = [
        ("templates/product.liquid", "{{ product.title }}"),
        (
            "templates/cart.liquid",
            "{{ cart.currency.iso_code }} {{ cart.item_count }} {{ cart.empty? }}",
        ),
        ("tests/store/data.json", &data.to_string()),
    ];
    let (folder, report) = html_of(name, &theme(name, &files));
    let left_out = "templates/product.liquid with a product that has one variant, because the \
        theme's own data makes `product/clay-mug` another one";
    assert_eq!(report["rendered"]["leftOut"], json!({ left_out: 1 }));
    let read = |path: &str| fs::read_to_string(folder.join(path)).unwrap();
    let cart = read("states/empty-cart/templates/cart.liquid.html");
    assert_eq!(cart, "EUR 0 true");
    let product = read("states/sold-out/templates/product.liquid.html");
    assert_eq!(product, "Our scarf");
}

/// Both the settings and the texts of a section come from its schema.
#[test]
fn a_schema_in_a_comment_is_not_the_sections_own() {
    let schema = |default: &str| {
        format!(
            r#"{{% schema %}}{{ "settings": [{{ "type": "text", "id": "text",
            "default": "{default}" }}], "locales": {{ "en": {{ "title": "{default}" }} }}
            }}{{% endschema %}}"#
        )
    };
    let section = format!(
        "{{% comment %}}{}{{% endcomment %}}<{{{{ section.settings.text }}}} \
         {{{{ 'sections.card.title' | t }}}}>{}",
        schema("old"),
        schema("new")
    );
    let name = "render-schema-in-comment";
    let files = [
        ("sections/card.liquid", section.as_str()),
        ("templates/index.json", &page("card")),
        ("locales/en.default.json", "{}"),
    ];
    let (folder, _) = html_of(name, &theme(name, &files));
    let html = fs::read_to_string(folder.join("templates/index.json/main.html")).unwrap();
    assert!(html.contains("<new new>"), "{html}");
}

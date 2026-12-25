//! Runs `gate render` on small themes with mistakes that only some products, pages or languages
//! show.

mod common;

use std::path::Path;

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

//! Shopify's filters and tags, each with the cases of its documentation page. The data is
//! our own, so the names and numbers differ from the page.

use std::collections::BTreeMap;

use serde_json::json;

use super::store::Store;
use super::tests::{engine, files, strict};
use super::unknown_tests::reference_list;
use super::{Rendered, Shared};
use crate::core::shopify::source_text::SourceText;

const DATA: &str = r##"{
    "product": {
        "shirt": {
            "id": 1, "title": "Shirt", "price": 1000, "featured_image": { "$handle": "shirt" }
        },
        "plain": { "title": "Plain" },
        "mug": {
            "id": 7, "title": "Mug", "handle": "mug", "description": "",
            "published_at": "2024-04-22 11:55:58 -0400", "created_at": "2024-04-22 11:55:56 -0400",
            "vendor": "A \"good\" maker", "type": "", "tags": ["blue"],
            "price": 5600, "price_min": 5600, "price_max": 5600, "available": false,
            "price_varies": false, "compare_at_price": null, "compare_at_price_min": 0,
            "compare_at_price_max": 0, "compare_at_price_varies": false,
            "has_only_default_variant": true,
            "variants": [{
                "id": 8, "title": "Default Title", "sku": "", "requires_shipping": true,
                "taxable": true, "featured_image": null, "available": false, "price": 5600,
                "weight": 0, "compare_at_price": null, "inventory_management": "shopify",
                "barcode": null, "requires_selling_plan": false,
                "quantity_rule": { "min": 1, "max": null, "increment": 1 }
            }],
            "images": [], "featured_image": null, "options": ["Title"], "media": [],
            "requires_selling_plan": false, "selling_plan_groups": [], "content": ""
        }
    },
    "image": {
        "partial": { "src": null, "width": null, "height": 100, "alt": "Partial" },
        "shirt": {
            "src": "files/shirt.jpg", "width": 4500, "height": 3000, "alt": "",
            "presentation": { "focal_point": { "x": 50, "y": 50 } }
        },
        "header": {
            "src": "files/header.png", "width": 3000, "height": 1500, "alt": "Header",
            "presentation": { "focal_point": { "x": 1.9231, "y": 9.7917 } }
        }
    },
    "country": { "canada": { "name": "Canada", "iso_code": "CA" } },
    "color": {
        "partial": { "red": null, "green": 79, "blue": 180, "alpha": 1.0 },
        "blue": { "red": 51, "green": 79, "blue": 180, "alpha": 1.0 },
        "glass": { "red": 51, "green": 79, "blue": 180, "alpha": 0.5 }
    },
    "font": {
        "assistant": {
            "family": "Assistant", "style": "normal", "weight": 400, "system?": false,
            "variants": [
                { "$handle": "assistant" }, { "$handle": "assistant-bold" },
                { "family": "Assistant", "style": "italic", "weight": 400, "system?": false }
            ]
        },
        "assistant-bold": {
            "family": "Assistant", "style": "normal", "weight": 700, "system?": false,
            "variants": [{ "$handle": "assistant" }, { "$handle": "assistant-bold" }]
        },
        "two-words": {
            "family": "\"DM Sans\"", "style": "normal", "weight": 400, "system?": false,
            "variants": null
        },
        "arial": { "family": "Arial", "style": "normal", "weight": 400, "system?": true }
    },
    "globals": {
        "shop": { "money_format": "${{amount}}", "money_with_currency_format": "${{amount}} CAD" },
        "request": { "host": "shop.example", "locale": { "iso_code": "en" } }
    }
}"##;

const IMAGE: &str = "//shop.example/cdn/shop/files/shirt.jpg";

/// Renders each text on its own, with `shirt` as `product`.
fn render_each(texts: &[&str], change: impl Fn(&mut Shared)) -> Vec<Rendered> {
    let names: Vec<String> = (0..texts.len()).map(|i| format!("sections/{i}")).collect();
    let mut shared = files(&[]);
    for (name, text) in names.iter().zip(texts) {
        shared
            .files
            .insert(format!("{name}.liquid"), text.to_string());
    }
    let data = SourceText::new("data.json", DATA.to_string());
    shared.data = Store::read(&[data], &reference_list()).unwrap();
    shared.shopify_filters = reference_list().filter_names();
    let assets = [
        (
            "icon.svg",
            Some("<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
        ),
        ("base.css", Some("a {}")),
        ("made.css", None),
        ("photo.png", Some("")),
    ];
    for (name, text) in assets {
        let text = text.map(ToString::to_string);
        shared.assets.insert(name.to_string(), text);
    }
    for (name, size) in [("big.js", 15 * 1024), ("nearly.js", 15_000)] {
        shared
            .assets
            .insert(name.to_string(), Some("a".repeat(size)));
    }
    change(&mut shared);
    let object = |kind, handle| shared.data.object(kind, handle).unwrap();
    let questions: Vec<_> = names
        .iter()
        .map(|name| {
            let mut question = strict(name, json!({}));
            question.globals = serde_json::Map::from_iter([
                ("product".to_string(), object("product", "shirt")),
                ("plain".to_string(), object("product", "plain")),
                ("mug".to_string(), object("product", "mug")),
                ("header".to_string(), object("image", "header")),
                ("canada".to_string(), object("country", "canada")),
                ("third".to_string(), json!({ "index0": 2 })),
                ("fourth".to_string(), json!({ "index0": 3 })),
                ("blue".to_string(), object("color", "blue")),
                ("glass".to_string(), object("color", "glass")),
                ("partial".to_string(), object("image", "partial")),
                ("partial_color".to_string(), object("color", "partial")),
                ("font".to_string(), object("font", "assistant")),
                ("two_words".to_string(), object("font", "two-words")),
                ("arial".to_string(), object("font", "arial")),
            ]);
            question
        })
        .collect();
    let results = engine().render_all(&shared, &questions).unwrap();
    results.into_iter().map(Result::unwrap).collect()
}

/// Each case is a text and what Shopify prints for it.
pub fn assert_prints(cases: &[(&str, String)]) {
    let texts: Vec<&str> = cases.iter().map(|(text, _)| *text).collect();
    for (rendered, (text, expected)) in render_each(&texts, |_| {}).iter().zip(cases) {
        assert_eq!(rendered.text, *expected, "{text}");
        assert_eq!(rendered.errors, [], "{text}");
        assert_eq!(rendered.unknown_values, [], "{text}");
    }
}

/// Each case is a text and the cause of its unknown value.
pub fn assert_unknown(cases: &[(&str, &str)]) {
    let texts: Vec<&str> = cases.iter().map(|(text, _)| *text).collect();
    for (rendered, (text, cause)) in render_each(&texts, |_| {}).iter().zip(cases) {
        let causes: Vec<&str> = rendered
            .unknown_values
            .iter()
            .map(|value| value.cause.as_str())
            .collect();
        assert_eq!(causes, [*cause], "{text}");
        assert!(rendered.text.contains("[unknown: "), "{text}");
        assert_eq!(rendered.errors, [], "{text}");
    }
}

/// Each case is a text and the message of its error.
pub fn assert_errors(cases: &[(&str, &str)]) {
    let texts: Vec<&str> = cases.iter().map(|(text, _)| *text).collect();
    for (rendered, (text, message)) in render_each(&texts, |_| {}).iter().zip(cases) {
        let messages: Vec<&str> = rendered
            .errors
            .iter()
            .map(|error| error.message.as_str())
            .collect();
        assert_eq!(messages, [*message], "{text}");
    }
}

#[test]
fn prices_handles_and_styles() {
    let text = |text: &str| text.to_string();
    assert_prints(&[
        // https://shopify.dev/docs/api/liquid/filters/money
        ("{{ product.price | money }}", text("$10.00")),
        // https://shopify.dev/docs/api/ajax/reference/cart has a comma from 1000 on.
        (
            "{{ 1905 | money }} {{ 100100 | money }} {{ 123456789 | money }}",
            text("$19.05 $1,001.00 $1,234,567.89"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/money_with_currency
        (
            "{{ product.price | money_with_currency }} {{ 100100 | money_with_currency }}",
            text("$10.00 CAD $1,001.00 CAD"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/money_without_currency
        (
            "{{ product.price | money_without_currency }} {{ 100100 | money_without_currency }}",
            text("10.00 1,001.00"),
        ),
        // https://shopify.dev/docs/api/liquid/objects/color#color-referencing-color-settings-directly
        ("{{ blue }}", text("#334fb4")),
        // https://shopify.dev/docs/api/liquid/filters/handleize
        (
            "{{ 'Health potion' | handleize }} {{ 'Health potion' | handle }}",
            text("health-potion health-potion"),
        ),
        // https://shopify.dev/docs/api/liquid/basics#creating-and-modifying-handles
        ("{{ ' Black  & white, 2' | handle }}", text("black-white-2")),
        // https://shopify.dev/docs/api/liquid/tags/style
        (
            "{% style %}\n  a { color: {{ '#121212' }}; }\n{% endstyle %}",
            text("<style data-shopify>\n  a { color: #121212; }\n</style>"),
        ),
    ]);
    assert_unknown(&[
        ("{{ -100 | money }}", "money with a price below 0"),
        ("{{ glass }}", "what a transparent color prints"),
        (
            "{{ partial_color }}",
            "color.red, which is nothing in the data",
        ),
        ("{{ nil | money }}", "money with nothing"),
        ("{{ '10' | money }}", "money with string"),
        (
            "{{ product | money_with_currency }}",
            "money_with_currency with product",
        ),
        (
            "{{ 1.5 | money_without_currency }}",
            "money_without_currency with float",
        ),
        (
            "{{ \"It's\" | handle }}",
            "handleize with special characters",
        ),
        ("{{ 'Café' | handle }}", "handleize with special characters"),
        (
            "{{ 'Why?' | handle }}",
            "handleize with special characters at the end",
        ),
        // https://shopify.dev/docs/api/liquid/filters/date#date-format
        (
            "{{ '2024-04-14' | date: format: 'abbreviated_date' }}",
            "date with the format abbreviated_date",
        ),
    ]);
}

/// <https://shopify.dev/docs/api/liquid/filters/time_tag>
/// The page's example with `abbreviated_date` can't match, because it shows only one date in
/// that format.
#[test]
fn tags_for_times() {
    let tag = |datetime: &str| format!("<time datetime=\"{datetime}\">April 14, 2022</time>");
    let time = "{{ '2022-04-14 16:56:02 -0400' | time_tag:";
    let cases = [
        ("'%B %d, %Y' }}", tag("2022-04-14T20:56:02Z")),
        ("'%B %d, %Y', datetime: '%Y-%m-%d' }}", tag("2022-04-14")),
    ];
    let cases = cases.map(|(options, expected)| (format!("{time} {options}"), expected));
    let cases: Vec<(&str, String)> = cases
        .iter()
        .map(|(text, expected)| (text.as_str(), expected.clone()))
        .collect();
    assert_prints(&cases);

    let options = "time_tag with these options";
    let no_zone = "time_tag with a time without a time zone";
    assert_unknown(&[
        (
            "{{ '2022-04-14 16:56:02 -0400' | time_tag: format: 'abbreviated_date' }}",
            "date with the format abbreviated_date",
        ),
        ("{{ '2022-04-14 16:56:02 -0400' | time_tag }}", options),
        ("{{ '2022-04-14 16:56:02 -0400' | time_tag: 5 }}", options),
        (
            "{{ '2022-04-14 16:56:02 -0400' | time_tag: '%Y', class: 'a' }}",
            options,
        ),
        (
            "{{ '2022-04-14 16:56:02 -0400' | time_tag: '%Y', datetime: '%H' }}",
            "the time zone of time_tag's datetime",
        ),
        (
            "{{ '2022-04-14 16:56:02 -0400' | time_tag: '<b>%Y</b>' }}",
            "time_tag with special characters",
        ),
        ("{{ '2022-04-14' | time_tag: '%Y' }}", no_zone),
        (
            "{{ '2022-14-14 99:56:02 -0400' | time_tag: '%Y' }}",
            no_zone,
        ),
        ("{{ 1650000000 | time_tag: '%Y' }}", no_zone),
        ("{{ nil | time_tag: '%Y' }}", no_zone),
        ("{{ product | time_tag: '%Y' }}", no_zone),
    ]);
}

/// Shopify's version of an asset comes from its content, and the number of a theme from
/// the store, so those two can't match the page.
#[test]
fn assets() {
    let base = "//shop.example/cdn/shop/t/1/assets/base.css?v=1";
    let link = |attributes: &str| {
        format!(
            "<link href=\"{base}\" rel=\"stylesheet\" type=\"text/css\" media=\"{attributes} />"
        )
    };
    assert_prints(&[
        // https://shopify.dev/docs/api/liquid/filters/asset_url
        ("{{ 'base.css' | asset_url }}", base.to_string()),
        // https://shopify.dev/docs/api/liquid/filters/inline_asset_content
        // The page shows quotes around it. They can't be printed, because the filter is
        // for putting an SVG into the page.
        (
            "{{ 'icon.svg' | inline_asset_content }}",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_string(),
        ),
        // https://shopify.dev/docs/api/liquid/filters/stylesheet_tag
        (
            "{{ 'base.css' | asset_url | stylesheet_tag }}",
            link("all\""),
        ),
        (
            "{{ 'base.css' | asset_url | stylesheet_tag: preload: true }}",
            link("all\""),
        ),
        (
            "{{ 'base.css' | asset_url | stylesheet_tag: fetchpriority: 'high', rel: 'x' }}",
            link("all\" fetchpriority=\"high\""),
        ),
    ]);
    assert_errors(&[
        (
            "{{ 'photo.png' | inline_asset_content }}",
            "inline_asset_content needs an SVG, JS or CSS file, and photo.png is none",
        ),
        (
            "{{ 'big.js' | inline_asset_content }}",
            "big.js is too large. inline_asset_content takes less than 15 KB",
        ),
    ]);
    assert_unknown(&[
        (
            "{{ 'missing.js' | asset_url }}",
            "the asset missing.js, which isn't in the theme",
        ),
        (
            "{{ 'made.css' | inline_asset_content }}",
            "the asset made.css, which is made with Liquid",
        ),
        (
            "{{ 'nearly.js' | inline_asset_content }}",
            "whether nearly.js is too large",
        ),
    ]);
}

/// <https://shopify.dev/docs/api/liquid/filters/image_url>
/// The version comes from the time of the upload, so it can't match the page.
#[test]
fn addresses_of_images() {
    let address = |parameters: &str| format!("{IMAGE}?{parameters}");
    assert_prints(&[
        (
            "{{ product | image_url: width: 450 }}",
            address("v=1&width=450"),
        ),
        (
            "{{ product.featured_image | image_url: height: 450 }}",
            address("height=450&v=1"),
        ),
        (
            "{{ product | image_url: width: 400, height: 400, crop: 'bottom' }}",
            address("crop=bottom&height=400&v=1&width=400"),
        ),
        (
            "{{ product | image_url: crop: 'region', crop_left: 32, crop_top: 32, \
             crop_width: 512, crop_height: 512 }}",
            address("crop=region&crop_height=512&crop_left=32&crop_top=32&crop_width=512&v=1"),
        ),
        (
            "{{ product | image_url: width: 450, format: 'pjpg' }}",
            address("format=pjpg&v=1&width=450"),
        ),
        (
            "{{ product | image_url: width: 400, height: 400, pad_color: '000' }}",
            address("height=400&pad_color=000&v=1&width=400"),
        ),
        (
            "{{ product | image_url: width: 450, quality: 80 }}",
            address("quality=80&v=1&width=450"),
        ),
    ]);
    assert_errors(&[
        (
            "{{ 5 | image_url: width: 100 }}",
            "image_url needs an image, not integer",
        ),
        (
            "{{ nil | image_url: width: 100 }}",
            "image_url needs an image, not nothing",
        ),
    ]);
    assert_unknown(&[
        (
            "{{ product | image_url: width: 5000 }}",
            "image_url with a width larger than the picture",
        ),
        (
            "{{ product | image_url: width: 6000 }}",
            "image_url with width: integer",
        ),
        (
            "{{ product | image_url: width: 400, crop: 'middle' }}",
            "image_url with crop: middle",
        ),
        // The page calls this an error, but Dawn and Horizon rely on it.
        (
            "{{ product | image_url }}",
            "image_url without a width or a height",
        ),
        // The page allows it, but the text alone doesn't tell the size of the picture.
        (
            "{{ product.featured_image.src | image_url: width: 400 }}",
            "image_url with a text",
        ),
        // A picture without these can only come from the data, so the theme isn't blamed.
        (
            "{{ partial | image_url: width: 400 }}",
            "image.width, which is nothing in the data",
        ),
        (
            "{{ partial | image_url: height: 50 }}",
            "image.src, which is nothing in the data",
        ),
        ("{{ partial }}", "image.src, which is nothing in the data"),
        (
            "{{ plain | image_url: width: 400 }}",
            "product.featured_image isn't in the data",
        ),
    ]);
}

/// <https://shopify.dev/docs/api/liquid/filters/image_tag>
#[test]
fn tags_for_images() {
    let at = |width: usize| format!("{IMAGE}?v=1&amp;width={width}");
    let small = |alt: &str, rest: &str| {
        let source = at(200);
        format!(
            "<img src=\"{source}\" alt=\"{alt}\" srcset=\"{source} 200w\" width=\"200\" \
             height=\"133\"{rest}>"
        )
    };
    let large = |srcset: &str, rest: &str| {
        let (source, first) = (at(400), at(352));
        format!("<img src=\"{source}\" alt=\"Shirt\" srcset=\"{srcset}{first} 352w\"{rest}>")
    };
    let header = "//shop.example/cdn/shop/files/header.png?v=1&amp;width=300";
    let flag = "//cdn.shopify.com/static/images/flags/ca.svg?width=32";
    // The examples have no `loading`. The page doesn't say where they are, so `preload`
    // takes its place here. It isn't printed.
    assert_prints(&[
        (
            "{{ product | image_url: width: 200 | image_tag: preload: true }}",
            small("Shirt", ""),
        ),
        (
            "{{ header | image_url: width: 300 | image_tag: preload: true }}",
            format!(
                "<img src=\"{header}\" alt=\"Header\" srcset=\"{header} 300w\" width=\"300\" \
                 height=\"150\" style=\"object-position:1.9231% 9.7917%;\">"
            ),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: preload: true, width: 300 }}",
            large(&format!("{} 300w, ", at(300)), " width=\"300\""),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: preload: true, width: nil }}",
            large("", ""),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: preload: true, height: 300 }}",
            large("", " height=\"300\""),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: preload: true, height: nil }}",
            large("", ""),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: preload: true, sizes: '(min-width:1600px) 960px' }}",
            small("Shirt", " sizes=\"(min-width:1600px) 960px\""),
        ),
        (
            "{{ product | image_url: width: 600 | image_tag: preload: true, widths: '200, 300' }}",
            format!(
                "<img src=\"{}\" alt=\"Shirt\" srcset=\"{} 200w, {} 300w\" width=\"600\" \
                 height=\"400\">",
                at(600),
                at(200),
                at(300)
            ),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: preload: true, srcset: nil }}",
            format!(
                "<img src=\"{}\" alt=\"Shirt\" width=\"200\" height=\"133\">",
                at(200)
            ),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: preload: true, alt: \"My image's alt text\" }}",
            small("My image&#39;s alt text", ""),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: class: 'custom', loading: 'lazy' }}",
            small("Shirt", " loading=\"lazy\" class=\"custom\""),
        ),
        // https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings#image-focal-points
        (
            "{{ header | image_url: width: 1500 | image_tag: preload: true, \
             style: 'object-position: inherit;' }}",
            format!(
                "<img src=\"{0}1500\" alt=\"Header\" srcset=\"{0}352 352w, {0}832 832w, \
                 {0}1200 1200w\" width=\"1500\" height=\"750\" \
                 style=\"object-position: inherit;\">",
                header.trim_end_matches("300")
            ),
        ),
        // https://shopify.dev/docs/api/liquid/objects/country#country-rendering-a-flag-image
        (
            "{{ canada | image_url: width: 32 | image_tag: preload: true }}",
            format!(
                "<img src=\"{flag}\" alt=\"Canada\" srcset=\"{flag} 32w\" width=\"32\" \
                 height=\"24\">"
            ),
        ),
        // Without `loading` or `preload` it depends on the section's place:
        // https://shopify.dev/docs/storefronts/themes/best-practices/performance/never-lazy-load-lcp-image
        (
            "{% assign section = fourth %}{{ product | image_url: width: 200 | image_tag }}",
            small("Shirt", " loading=\"lazy\""),
        ),
    ]);
}

#[test]
fn tags_for_images_that_stay_unknown() {
    assert_errors(&[(
        "{{ product | image_tag }}",
        "image_tag needs the address from image_url, not product",
    )]);
    assert_unknown(&[
        (
            "{{ 'a.jpg' | image_tag }}",
            "image_tag with an address that isn't from image_url",
        ),
        (
            "{{ product | image_url: width: 1800 | image_tag: preload: true }}",
            "the widths that Shopify chooses for a srcset",
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: preload: true, class: nil }}",
            "the attribute class with nothing",
        ),
        (
            "{{ product | image_url: width: 201, height: 201 | image_tag: preload: true }}",
            "the srcset of a picture with a height",
        ),
        // 100 / 1.5 is 66.67, and the page doesn't say whether it's cut off or rounded.
        (
            "{{ product | image_url: width: 100 | image_tag: preload: true }}",
            "how the size of a picture is rounded",
        ),
        // In the first three sections it's `eager`, and whether that's printed isn't said.
        (
            "{% assign section = third %}{{ product | image_url: width: 200 | image_tag }}",
            "whether image_tag prints loading=eager",
        ),
        (
            "{{ product | image_url: width: 200 | image_tag }}",
            "the loading of image_tag without a section",
        ),
        // It could be the product's, and then its title is printed.
        (
            "{{ product.featured_image | image_url: width: 200 | image_tag: preload: true }}",
            "the alt of an image without one",
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: 'x' }}",
            "image_tag with the option string",
        ),
    ]);
}

/// <https://shopify.dev/docs/api/liquid/filters/placeholder_svg_tag>
/// The drawings are Shopify's work, so they are left out and counted as unknown.
#[test]
fn placeholders() {
    let texts = [
        "{{ 'collection-1' | placeholder_svg_tag }}",
        "{{ 'collection-1' | placeholder_svg_tag: 'custom-class' }}",
        "{{ 'collection-9' | placeholder_svg_tag }}",
    ];
    let rendered = render_each(&texts, |_| {});
    let cause = "the drawing of placeholder_svg_tag";
    for (rendered, class) in rendered.iter().zip(["", " class=\"custom-class\""]) {
        let expected =
            format!("<svg{class} xmlns=\"http://www.w3.org/2000/svg\">[unknown: {cause}]</svg>");
        assert_eq!(rendered.text, expected);
        assert_eq!(rendered.unknown_values[0].cause, cause);
    }
    assert_eq!(
        rendered[2].errors[0].message,
        "placeholder_svg_tag has no drawing with this name: collection-9"
    );
}

/// <https://shopify.dev/docs/api/liquid/filters/json>
#[test]
fn values_as_json() {
    let mug = r#"{"id":7,"title":"Mug","handle":"mug","description":"","published_at":"2024-04-22T11:55:58-04:00","created_at":"2024-04-22T11:55:56-04:00","vendor":"A \"good\" maker","type":"","tags":["blue"],"price":5600,"price_min":5600,"price_max":5600,"available":false,"price_varies":false,"compare_at_price":null,"compare_at_price_min":0,"compare_at_price_max":0,"compare_at_price_varies":false,"variants":[{"id":8,"title":"Default Title","option1":"Default Title","option2":null,"option3":null,"sku":"","requires_shipping":true,"taxable":true,"featured_image":null,"available":false,"name":"Mug","public_title":null,"options":["Default Title"],"price":5600,"weight":0,"compare_at_price":null,"inventory_management":"shopify","barcode":null,"requires_selling_plan":false,"selling_plan_allocations":[],"quantity_rule":{"min":1,"max":null,"increment":1}}],"images":[],"featured_image":null,"options":["Title"],"media":[],"requires_selling_plan":false,"selling_plan_groups":[],"content":""}"#;
    assert_prints(&[
        ("{{ mug | json }}", mug.to_string()),
        (
            "{{ 'a \"b\" /c' | json }}{{ nil | json }}{{ mug.tags | json }}",
            r#""a \"b\" \/c"null["blue"]"#.to_string(),
        ),
        // The shop's name in https://shopify.dev/docs/api/liquid/tags/section
        (
            "{{ 'Mugs &#39;n more' | json }}",
            r#""Mugs \u0026#39;n more""#.to_string(),
        ),
    ]);
    assert_unknown(&[
        ("{{ '<b>' | json }}", "json with < or >"),
        ("{{ 'é' | json }}", "json with letters like é"),
        ("{{ header | json }}", "image as JSON"),
        (
            "{{ product | json }}",
            "product.has_only_default_variant isn't in the data",
        ),
    ]);
}

/// The rules are from
/// <https://shopify.dev/docs/storefronts/themes/architecture/locales/storefront-locale-files>,
/// and those for numbers from
/// <https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html>
#[test]
fn texts_in_two_languages() {
    let texts = [
        "{{ 'hello' | t: name: 'Jane' }}",
        "{{ 'items' | t: count: 0 }}|{{ 'items' | t: count: 1 }}|{{ 'items' | t: count: 12 }}|\
         {{ 'items' | t: count: 1.5 }}",
        // The page's example keeps the apostrophe of `You've`.
        "{{ 'bar' | t }}|{{ 'bar_html' | t }}|{{ 'hello' | t: name: '<b>' }}",
        "{{ 'only_english' | translate }}",
        "{{ 'hello' | t }}",
        "{{ 'items' | t }}",
        "{{ 'shopify.checkout.pay' | t: name: 'x' }}",
        "{{ 'link_html' | t: to: '/a' }} {{ 'link_html' | t: to: '/a?b&c' }}",
        // https://shopify.dev/docs/api/liquid/filters/date#date-setting-format-options-in-locale-files
        "{{ '2022-04-14 16:56:02 -0400' | date: format: 'month_day_year' }}",
        "{{ '2022-04-14' | date: format: 'only_english' }}",
        // https://shopify.dev/docs/api/liquid/filters/time_tag#time_tag-setting-format-options-in-locale-files
        "{{ '2022-04-14 16:56:02 -0400' | time_tag: format: 'month_day_year' }}",
        "{{ '2022-04-14 16:56:02 -0400' | time_tag: '%B' }}",
    ];
    let render_in = |language: &str| {
        render_each(&texts, |shared| {
            let data = DATA.replace(
                "\"iso_code\": \"en\"",
                &format!("\"iso_code\": \"{language}\""),
            );
            let data = SourceText::new("data.json", data);
            shared.data = Store::read(&[data], &reference_list()).unwrap();
            let english = [
                ("hello", "Hello {{ name }}!"),
                ("items.one", "{{ count }} item"),
                ("items.other", "{{ count }} items"),
                ("bar", "It's <b>free</b>"),
                ("bar_html", "It's <b>free</b>"),
                ("only_english", "Yes"),
                ("date_formats.month_day_year", "%B %d, %Y"),
                ("date_formats.only_english", "%Y"),
                ("link_html", "<a href=\"{{ to }}\">Go</a>"),
            ];
            let french = [
                ("hello", "Bonjour {{ name }} !"),
                ("date_formats.month_day_year", "%d %B %Y"),
                ("items.one", "{{ count }} article"),
                ("items.other", "{{ count }} articles"),
                ("bar", "C'est <b>gratuit</b>"),
                ("bar_html", "C'est <b>gratuit</b>"),
            ];
            let owned = |texts: &[(&str, &str)]| -> BTreeMap<String, String> {
                let texts = texts.iter();
                texts
                    .map(|(key, text)| (key.to_string(), text.to_string()))
                    .collect()
            };
            let translations = &mut shared.translations;
            translations
                .by_language
                .insert("en".to_string(), owned(&english));
            translations
                .by_language
                .insert("fr".to_string(), owned(&french));
            translations.shopifys = owned(&[("shopify.checkout.pay", "Pay %{name}")]);
        })
    };
    let printed = |rendered: &[Rendered]| -> Vec<String> {
        rendered.iter().map(|one| one.text.clone()).collect()
    };

    let english = render_in("en");
    let expected = [
        "Hello Jane!",
        "0 items|1 item|12 items|1.5 items",
        "It's &lt;b&gt;free&lt;/b&gt;|It's <b>free</b>|Hello &lt;b&gt;!",
        "Yes",
        "[unknown: a translation without its value name]",
        "[unknown: a translation for one or many, with nothing as its count]",
        "Pay x",
        "<a href=\"/a\">Go</a> [unknown: whether t escapes a value in the text of link_html]",
        "April 14, 2022",
        "2022",
        "<time datetime=\"2022-04-14T20:56:02Z\">April 14, 2022</time>",
        "<time datetime=\"2022-04-14T20:56:02Z\">April</time>",
    ];
    assert_eq!(printed(&english), expected);
    assert!(english.iter().all(|one| one.errors.is_empty()));

    // French counts 0 like 1.
    let french = render_in("fr");
    let expected = [
        "Bonjour Jane !",
        "0 article|1 article|12 articles|1.5 article",
        "C'est &lt;b&gt;gratuit&lt;/b&gt;|C'est <b>gratuit</b>|Bonjour &lt;b&gt; !",
        "[unknown: the missing translation only_english]",
    ];
    assert_eq!(printed(&french)[..4], expected);
    assert_eq!(
        french[3].errors[0].message,
        "missing translation only_english in fr"
    );
    assert_eq!(
        french[6].unknown_values[0].cause,
        "Shopify's own text shopify.checkout.pay in fr"
    );
    // The page has the names of months only in English.
    for place in [8, 10, 11] {
        let cause = &french[place].unknown_values[0].cause;
        assert_eq!(cause, "the words of a date in fr");
    }
    let message = &french[9].errors[0].message;
    assert_eq!(message, "the date format only_english is missing in fr");
}

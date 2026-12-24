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
        "shirt": {
            "src": "files/shirt.jpg", "width": 4500, "height": 3000, "alt": "",
            "presentation": { "focal_point": { "x": 50, "y": 50 } }
        },
        "header": {
            "src": "files/header.png", "width": 3000, "height": 1500, "alt": "",
            "presentation": { "focal_point": { "x": 1.9231, "y": 9.7917 } }
        }
    },
    "globals": {
        "shop": { "money_format": "${{amount}}" },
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
            ]);
            question
        })
        .collect();
    let results = engine().render_all(&shared, &questions).unwrap();
    results.into_iter().map(Result::unwrap).collect()
}

/// Each case is a text and what Shopify prints for it.
fn assert_prints(cases: &[(&str, String)]) {
    let texts: Vec<&str> = cases.iter().map(|(text, _)| *text).collect();
    for (rendered, (text, expected)) in render_each(&texts, |_| {}).iter().zip(cases) {
        assert_eq!(rendered.text, *expected, "{text}");
        assert_eq!(rendered.errors, [], "{text}");
        assert_eq!(rendered.unknown_values, [], "{text}");
    }
}

/// Each case is a text and the cause of its unknown value.
fn assert_unknown(cases: &[(&str, &str)]) {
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
fn assert_errors(cases: &[(&str, &str)]) {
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
        ("{{ 1905 | money }}", text("$19.05")),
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
        (
            "{{ 100000 | money }}",
            "money with a price below 0 or from 1000.00 up",
        ),
        ("{{ nil | money }}", "money with nothing"),
        ("{{ '10' | money }}", "money with string"),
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
            "date with a format by name",
        ),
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
    assert_prints(&[
        (
            "{{ product | image_url: width: 200 | image_tag }}",
            small("Shirt", ""),
        ),
        (
            "{{ header | image_url: width: 300 | image_tag }}",
            format!(
                "<img src=\"{header}\" alt=\"\" srcset=\"{header} 300w\" width=\"300\" \
                 height=\"150\" style=\"object-position:1.9231% 9.7917%;\">"
            ),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: width: 300 }}",
            large(&format!("{} 300w, ", at(300)), " width=\"300\""),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: width: nil }}",
            large("", ""),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: height: 300 }}",
            large("", " height=\"300\""),
        ),
        (
            "{{ product | image_url: width: 400 | image_tag: height: nil }}",
            large("", ""),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: sizes: '(min-width:1600px) 960px' }}",
            small("Shirt", " sizes=\"(min-width:1600px) 960px\""),
        ),
        (
            "{{ product | image_url: width: 600 | image_tag: widths: '200, 300' }}",
            format!(
                "<img src=\"{}\" alt=\"Shirt\" srcset=\"{} 200w, {} 300w\" width=\"600\" \
                 height=\"400\">",
                at(600),
                at(200),
                at(300)
            ),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: srcset: nil, preload: true }}",
            format!(
                "<img src=\"{}\" alt=\"Shirt\" width=\"200\" height=\"133\">",
                at(200)
            ),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: alt: \"My image's alt text\" }}",
            small("My image&#39;s alt text", ""),
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: class: 'custom', loading: 'lazy' }}",
            small("Shirt", " loading=\"lazy\" class=\"custom\""),
        ),
    ]);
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
            "{{ product | image_url: width: 1500 | image_tag }}",
            "the widths that Shopify chooses for a srcset",
        ),
        (
            "{{ product | image_url: width: 200 | image_tag: class: nil }}",
            "the attribute class with nothing",
        ),
        (
            "{{ product | image_url: width: 201, height: 201 | image_tag }}",
            "the srcset of a picture with a height",
        ),
        // 100 / 1.5 is 66.67, and the page doesn't say whether it's cut off or rounded.
        (
            "{{ product | image_url: width: 100 | image_tag }}",
            "how the size of a picture is rounded",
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
    ]);
    assert_unknown(&[
        ("{{ '<b>' | json }}", "json with characters like <, & or é"),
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
        "{{ 'items' | t: count: 0 }}|{{ 'items' | t: count: 1 }}|{{ 'items' | t: count: 12 }}",
        // The page shows `You've` without the entity, although it says that any HTML
        // character is converted. `image_tag`'s page shows that `'` is one of them.
        "{{ 'bar' | t }}|{{ 'bar_html' | t }}|{{ 'hello' | t: name: '<b>' }}",
        "{{ 'only_english' | translate }}",
        "{{ 'hello' | t }}",
        "{{ 'items' | t }}",
        "{{ 'shopify.checkout.pay' | t: name: 'x' }}",
        "{{ 'link_html' | t: to: '/a' }} {{ 'link_html' | t: to: '/a?b&c' }}",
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
                ("link_html", "<a href=\"{{ to }}\">Go</a>"),
            ];
            let french = [
                ("hello", "Bonjour {{ name }} !"),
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
        "0 items|1 item|12 items",
        "It&#39;s &lt;b&gt;free&lt;/b&gt;|It's <b>free</b>|Hello &lt;b&gt;!",
        "Yes",
        "[unknown: a translation without its value name]",
        "[unknown: a translation for one or many without a count]",
        "Pay x",
        "<a href=\"/a\">Go</a> [unknown: whether t escapes a value in the text of link_html]",
    ];
    assert_eq!(printed(&english), expected);
    assert!(english.iter().all(|one| one.errors.is_empty()));

    // French counts 0 like 1.
    let french = render_in("fr");
    let expected = [
        "Bonjour Jane !",
        "0 article|1 article|12 articles",
        "C&#39;est &lt;b&gt;gratuit&lt;/b&gt;|C'est <b>gratuit</b>|Bonjour &lt;b&gt; !",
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
}

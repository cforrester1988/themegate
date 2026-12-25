//! Shopify's filters for the cart, events, metafields and videos, each with the cases of its
//! documentation page.

use super::filter_tests::{assert_errors, assert_prints, assert_unknown};

/// <https://shopify.dev/docs/api/liquid/filters/item_count_for_variant>
#[test]
fn items_of_one_variant() {
    assert_prints(&[
        (
            "{{ carts.two | item_count_for_variant: 9 }} {{ carts.two | item_count_for_variant: 8 }} \
             {{ carts.two | item_count_for_variant: 1 }}",
            "1 5 0".to_string(),
        ),
        // The missing quantity belongs to another variant.
        (
            "{{ carts.gap | item_count_for_variant: 9 }}",
            "1".to_string(),
        ),
    ]);
    assert_unknown(&[
        (
            "{{ carts.gap | item_count_for_variant: 8 }}",
            "line_item.quantity, which is nothing in the data",
        ),
        (
            "{{ carts.nothing | item_count_for_variant: 8 }}",
            "cart.items, which is nothing in the data",
        ),
        (
            "{{ carts.two | item_count_for_variant: '8' }}",
            "item_count_for_variant for string",
        ),
        (
            "{{ carts.two | item_count_for_variant }}",
            "item_count_for_variant for nothing",
        ),
        (
            "{{ nil | item_count_for_variant: 8 }}",
            "item_count_for_variant with nothing",
        ),
        (
            "{{ product | item_count_for_variant: 8 }}",
            "item_count_for_variant with product",
        ),
    ]);
}

/// <https://shopify.dev/docs/api/liquid/filters/line_items_for>
#[test]
fn line_items_of_a_product_or_variant() {
    let count = "{{ items | sum: 'quantity' }} {{ items.size }}";
    let cases = [
        ("mug", "3 2"),
        ("mug.selected_variant", "5 2"),
        ("plain", "0 0"),
    ];
    let cases = cases.map(|(object, expected)| {
        let items = format!("{{% assign items = carts.two | line_items_for: {object} %}}");
        (items + count, expected.to_string())
    });
    let cases: Vec<(&str, String)> = cases
        .iter()
        .map(|(text, expected)| (text.as_str(), expected.clone()))
        .collect();
    assert_prints(&cases);
    assert_unknown(&[
        (
            "{{ nil | line_items_for: mug }}",
            "line_items_for with nothing",
        ),
        (
            "{{ mug | line_items_for: mug }}",
            "line_items_for with product",
        ),
        (
            "{{ carts.two | line_items_for: 7 }}",
            "line_items_for with integer",
        ),
        (
            "{{ carts.two | line_items_for }}",
            "line_items_for with nothing",
        ),
        (
            "{{ carts.gap | line_items_for: mug }}",
            "line_item.product_id isn't in the data",
        ),
        (
            "{{ carts.nothing | line_items_for: mug }}",
            "cart.items, which is nothing in the data",
        ),
    ]);
}

/// <https://shopify.dev/docs/api/liquid/filters/standard_event_data>
/// The example with the cart can't match, because the data can't say that the cart hasn't been
/// created yet.
#[test]
fn data_for_events() {
    let product = |context: &str| {
        format!(
            r#"{{"product":{{"id":1,"title":"Shirt","handle":"shirt","selectedVariant":null}},"context":{context},"selectedOptions":[]}}"#
        )
    };
    let all = r#"{"collection":{"id":null,"handle":"all","productsCount":19}}"#;
    assert_prints(&[
        (
            "{{ product | standard_event_data: 'view', context: 'page' }}",
            product("\"page\""),
        ),
        (
            "{{ product | standard_event_data: 'view' }}",
            product("null"),
        ),
        (
            "{{ lists.all | standard_event_data: 'view' }}",
            all.to_string(),
        ),
        // "The context parameter is ignored for collections."
        (
            "{{ lists.all | standard_event_data: 'view', context: 'x' }}",
            all.to_string(),
        ),
    ]);
    let options = "standard_event_data with other options than \"view\" and a context";
    let context = "standard_event_data with a context that Shopify doesn't have";
    assert_unknown(&[
        ("{{ product | standard_event_data }}", options),
        ("{{ product | standard_event_data: 'click' }}", options),
        (
            "{{ product | standard_event_data: 'view', 'page' }}",
            options,
        ),
        (
            "{{ product | standard_event_data: 'view', context: 'cart' }}",
            context,
        ),
        (
            "{{ product | standard_event_data: 'view', context: nil }}",
            context,
        ),
        (
            "{{ mug | standard_event_data: 'view' }}",
            "standard_event_data of a product with a selected variant",
        ),
        (
            "{{ plain | standard_event_data: 'view' }}",
            "standard_event_data with special characters",
        ),
        (
            "{{ lists.filtered | standard_event_data: 'view' }}",
            "which products standard_event_data counts",
        ),
        (
            "{{ lists.no-id | standard_event_data: 'view' }}",
            "collection.id, which is nothing in the data",
        ),
        (
            "{{ lists.no-handle | standard_event_data: 'view' }}",
            "collection.handle, which is nothing in the data",
        ),
        (
            "{{ carts.two | standard_event_data: 'view' }}",
            "standard_event_data of the cart",
        ),
        // Such as the articles that a search finds.
        (
            "{{ header | standard_event_data: 'view' }}",
            "standard_event_data of image",
        ),
        (
            "{{ nil | standard_event_data: 'view' }}",
            "standard_event_data with nothing",
        ),
    ]);
    assert_errors(&[(
        "{{ 'shirt' | standard_event_data: 'view' }}",
        "standard_event_data needs a product, a collection or the cart, not string",
    )]);
}

fn span(class: &str, content: &str) -> String {
    format!("<span class=\"metafield-{class}\">{content}</span>")
}

/// <https://shopify.dev/docs/api/liquid/filters/metafield_tag>
/// The comment at `metafield_tag` says which of the page's examples can't match, and why.
#[test]
fn metafields_with_texts_and_numbers() {
    assert_prints(&[
        (
            "{{ metafields.boolean | metafield_tag }}",
            span("boolean", "false"),
        ),
        (
            "{{ metafields.color | metafield_tag }}",
            span("color", "#ff0000"),
        ),
        (
            "{{ metafields.date | metafield_tag }}",
            "<time datetime=\"2040-01-01\" class=\"metafield-date\">January 1, 2040</time>"
                .to_string(),
        ),
        (
            "{{ metafields.text | metafield_tag }}",
            span("single_line_text_field", "Take with a meal."),
        ),
        (
            "{{ metafields.lines | metafield_tag }}",
            span(
                "multi_line_text_field",
                "Made to order.<br />\n<br />\nThanks!",
            ),
        ),
        (
            "{{ metafields.integer | metafield_tag }}{{ metafields.decimal | metafield_tag }}",
            span("number_integer", "3") + &span("number_decimal", "8.4"),
        ),
        (
            "{{ metafields.rating | metafield_tag }}",
            span("rating", "4.5"),
        ),
    ]);
}

#[test]
fn metafields_with_links() {
    let link = |class: &str, address: &str, text: &str| {
        format!("<a href=\"{address}\" class=\"metafield-{class}\">{text}</a>")
    };
    assert_prints(&[
        (
            "{{ metafields.url | metafield_tag }}",
            link(
                "url",
                "https://www.canada.ca/en/food.html",
                "www.canada.ca/en/food.html",
            ),
        ),
        (
            "{{ metafields.collection | metafield_tag }}",
            link("collection_reference", "/collections/sale", "Sale"),
        ),
        (
            "{{ metafields.product | metafield_tag }}",
            link("product_reference", "/products/mug", "Mug"),
        ),
        (
            "{{ metafields.page | metafield_tag }}",
            link("page_reference", "/pages/sizes", "Sizes"),
        ),
        (
            "{{ metafields.variant | metafield_tag }}",
            link("variant_reference", "/products/mug?variant=8", "S / Blue"),
        ),
    ]);
}

#[test]
fn metafields_with_measurements_and_lists() {
    let measurement = |class: &str, value: &str, unit: &str| {
        let value = span(&format!("{class}_value"), &format!("{value} "));
        span(
            class,
            &format!("{value}{}", span(&format!("{class}_unit"), unit)),
        )
    };
    let list = |name: &str| {
        let items = ["Ottawa", "Toronto"]
            .map(|place| format!("<li class=\"metafield-single_line_text_field\">{place}</li>"));
        format!(
            "<{name} class=\"metafield-single_line_text_field-array\">{}</{name}>",
            items.concat()
        )
    };
    assert_prints(&[
        (
            "{{ metafields.dimension | metafield_tag }}",
            measurement("dimension", "3", "cm"),
        ),
        (
            "{{ metafields.volume | metafield_tag }}",
            measurement("volume", "500", "mL"),
        ),
        (
            "{{ metafields.weight | metafield_tag }}",
            measurement("weight", "2.5", "g"),
        ),
        ("{{ metafields.list | metafield_tag }}", list("ul")),
        (
            "{{ metafields.list | metafield_tag: list_format: 'unordered' }}",
            list("ul"),
        ),
        (
            "{{ metafields.list | metafield_tag: list_format: 'ordered' }}",
            list("ol"),
        ),
    ]);
}

#[test]
fn metafields_that_stay_unknown() {
    assert_unknown(&[
        ("{{ nil | metafield_tag }}", "metafield_tag with nothing"),
        ("{{ 'a' | metafield_tag }}", "metafield_tag with string"),
        (
            "{{ product | metafield_tag }}",
            "metafield_tag with product",
        ),
        (
            "{{ metafields.nothing | metafield_tag }}",
            "metafield.value, which is nothing in the data",
        ),
        (
            "{{ metafields.html | metafield_tag }}",
            "metafield_tag with special characters",
        ),
        (
            "{{ metafields.number_as_text | metafield_tag }}",
            "metafield_tag with the type number_integer and string",
        ),
        (
            "{{ metafields.whole | metafield_tag }}",
            "metafield_tag with a whole number for number_decimal",
        ),
        (
            "{{ metafields.tiny | metafield_tag }}",
            "metafield_tag with a number of this size",
        ),
        (
            "{{ metafields.long | metafield_tag }}",
            "metafield_tag with a number of this size",
        ),
        (
            "{{ metafields.no_such_day | metafield_tag }}",
            "metafield_tag with this date",
        ),
        (
            "{{ metafields.exact_weight | metafield_tag }}",
            "how metafield_tag rounds a weight",
        ),
        (
            "{{ metafields.wrong_object | metafield_tag }}",
            "metafield_tag with the type page_reference and product",
        ),
        (
            "{{ metafields.list_with_gap | metafield_tag }}",
            "metafield_tag with nothing for a text",
        ),
        (
            "{{ metafields.list | metafield_tag: 'ordered' }}",
            "metafield_tag with other options than a known list_format",
        ),
        (
            "{{ metafields.text | metafield_tag: class: 'a' }}",
            "metafield_tag with options for the type single_line_text_field",
        ),
        (
            "{{ metafields.json | metafield_tag }}",
            "metafield_tag with the type json",
        ),
    ]);
}

/// <https://shopify.dev/docs/api/liquid/filters/external_video_tag>
#[test]
fn external_videos() {
    let frame = |class: &str, color: &str| {
        format!(
            "<iframe frameborder=\"0\" allow=\"accelerometer; autoplay; encrypted-media; gyroscope; \
             picture-in-picture\" allowfullscreen=\"allowfullscreen\"{class} \
             src=\"https://www.youtube.com/embed/abc_1?{color}controls=1&amp;enablejsapi=1&amp;\
             modestbranding=1&amp;origin=https%3A%2F%2Fshop.example&amp;playsinline=1&amp;rel=0\" \
             title=\"Mug beats\"></iframe>"
        )
    };
    assert_prints(&[
        // https://shopify.dev/docs/api/liquid/filters/external_video_url
        (
            "{{ videos.youtube | external_video_url: color: 'white' | external_video_tag }}",
            frame("", "color=white&amp;"),
        ),
        (
            "{{ videos.youtube | external_video_url: color: 'white' | external_video_tag: class:'youtube-video' }}",
            frame(" class=\"youtube-video\"", "color=white&amp;"),
        ),
        // https://shopify.dev/docs/api/liquid/objects/external_video#external_video-media_type
        ("{{ videos.youtube | external_video_tag }}", frame("", "")),
    ]);
    assert_errors(&[
        (
            "{{ 'https://www.youtube.com/embed/abc' | external_video_tag }}",
            "external_video_tag needs a video, or the address from external_video_url, not string",
        ),
        (
            "{{ 5 | external_video_tag }}",
            "external_video_tag needs a video, or the address from external_video_url, not integer",
        ),
        (
            "{% assign url = videos.youtube | external_video_url: autoplay: true %}\
             {{ url | replace: 'a', 'b' | append: '' | external_video_tag: data-a: 'b' }}",
            "external_video_tag needs the address as external_video_url gives it. Another filter \
             has changed it",
        ),
    ]);
    let alone = "the address from external_video_url without external_video_tag";
    let options = "external_video_url with these options";
    let order = "the order of the options of external_video_url";
    assert_unknown(&[
        (
            "{{ nil | external_video_tag }}",
            "external_video_tag with nothing",
        ),
        (
            "{{ header | external_video_tag }}",
            "external_video_url with image",
        ),
        (
            "{{ 'a' | external_video_url }}",
            "external_video_url with string",
        ),
        ("{{ videos.youtube | external_video_url }}", alone),
        (
            "{{ videos.youtube | external_video_url | replace: 'a', 'b' }}",
            alone,
        ),
        (
            "{{ videos.youtube | image_url: width: 100 }}",
            "image_url with external_video",
        ),
        (
            "{{ videos.youtube | external_video_url: autoplay: true | external_video_tag }}",
            options,
        ),
        (
            "{{ videos.youtube | external_video_url: 'white' | external_video_tag }}",
            options,
        ),
        (
            "{{ videos.youtube | external_video_url: controls: 0 | external_video_tag }}",
            "external_video_url with an option that Shopify sets",
        ),
        // Sorted it would be behind `controls`, and before it if the theme's come first.
        (
            "{{ videos.youtube | external_video_url: loop: 1 | external_video_tag }}",
            order,
        ),
        (
            "{{ videos.vimeo | external_video_tag }}",
            "external_video_url with a video from vimeo",
        ),
        (
            "{{ videos.youtube | external_video_tag: class: 'a', loading: 'lazy' }}",
            "external_video_tag with these attributes",
        ),
        (
            "{{ videos.youtube | external_video_tag: title: 'a' }}",
            "external_video_tag with these attributes",
        ),
        (
            "{{ videos.youtube | external_video_tag: class: nil }}",
            "the attribute class with nothing",
        ),
        (
            "{{ videos.without-alt | external_video_tag }}",
            "the title of a video without an alt text",
        ),
    ]);
}

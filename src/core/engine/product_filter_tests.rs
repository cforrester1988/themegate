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
            "{{ carts.two | standard_event_data: 'view' }}",
            "standard_event_data of the cart",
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

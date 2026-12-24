//! Shopify's filters for the cart, events, metafields and videos, each with the cases of its
//! documentation page.

use super::filter_tests::{assert_prints, assert_unknown};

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

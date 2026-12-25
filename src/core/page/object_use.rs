//! Finds out whether code can read an object of the page, such as `product`. A section that
//! doesn't is the same in every state of the page.

use std::collections::BTreeSet;

use crate::core::page::page_states::changed_objects;

/// Those of the objects that some state changes, from what's inside one tag. It can find too
/// many: a snippet can call something else `product`.
pub fn objects_read_in(markup: &str) -> BTreeSet<&'static str> {
    let names = changed_objects().into_iter();
    names.filter(|name| reads(markup, name)).collect()
}

fn reads(markup: &str, name: &str) -> bool {
    let is_part_of_name = |letter: char| letter.is_alphanumeric() || "_-".contains(letter);
    let mut places = markup.match_indices(name);
    places.any(|(start, _)| {
        let (before, after) = (&markup[..start], &markup[start + name.len()..]);
        // `card_product`, and the `product` in `item.product`. But `closest.product` can be the
        // one of the page.
        let is_other_name = before.ends_with(is_part_of_name)
            || after.starts_with(is_part_of_name)
            || (before.ends_with('.') && !before.ends_with("closest."));
        // `{% render 'card', product: item %}` only gives a name.
        !is_other_name && !after.starts_with(':')
    })
}

#[cfg(test)]
mod tests {
    use super::objects_read_in;

    #[test]
    fn code_that_reads_an_object_of_the_page_is_recognised() {
        for (markup, expected) in [
            (
                "product.title | append: cart.note",
                &["cart", "product"][..],
            ),
            ("'card', product: item.product", &[]),
            ("card_product.title or product-card", &[]),
            ("closest.product", &["product"]),
            ("closest['collection']", &["collection"]),
            ("collections.all", &[]),
            ("'item', product: product", &["product"]),
        ] {
            let found: Vec<&str> = objects_read_in(markup).into_iter().collect();
            assert_eq!(found, expected, "{markup}");
        }
    }
}

//! Finds out whether code can read a variable that is another one in some state of the page, such
//! as `product` or `request.path`. A section that doesn't is the same in every state. Finding too
//! many only costs time, and missing one hides mistakes, so a doubtful case counts as reading.

use std::collections::BTreeSet;

use crate::core::page::liquid_tags::Tag;

/// These use the address of the page without naming it.
const TAGS_WITH_PATH: [&str; 2] = ["form", "paginate"];

/// The properties of a menu's link that depend on the page.
const LINK_PROPERTIES: [&str; 4] = [".active", ".child_active", ".child_current", ".current"];

const PATH: &str = "request.path";

/// Those of the `wanted` names, such as `product` and `request.path`, that a tag may read. A
/// snippet can call something else `product`, which counts too.
pub fn names_read_in(tag: &Tag, wanted: &BTreeSet<String>) -> BTreeSet<String> {
    let markup = tag.markup;
    if has_name_from_value(markup) {
        return wanted.clone();
    }
    let reads_path = TAGS_WITH_PATH.contains(&tag.name)
        || LINK_PROPERTIES
            .iter()
            .any(|property| markup.contains(property));
    let names = wanted.iter();
    let names = names.filter(|name| reads(markup, name) || (reads_path && *name == PATH));
    names.cloned().collect()
}

/// `closest[kind]` or `[name]`, which can be any object.
fn has_name_from_value(markup: &str) -> bool {
    let mut closest = places_of(markup, "closest");
    let any_closest = closest.any(|(_, after)| {
        let is_named = ["['", "[\"", ".", ":"];
        !is_named.iter().any(|start| after.starts_with(start))
    });
    let mut brackets = markup.match_indices('[');
    any_closest
        || brackets.any(|(start, _)| {
            let before = markup[..start].trim_end();
            let is_property =
                before.ends_with(|last: char| is_part_of_name(last) || "]?".contains(last));
            let after = markup[start + 1..].trim_start();
            !is_property && !after.starts_with(['\'', '"']) && !is_in_text(before)
        })
}

/// `name` can have a property, as in `request.path`.
fn reads(markup: &str, name: &str) -> bool {
    let (object, property) = name.split_once('.').unwrap_or((name, ""));
    let mut places = places_of(markup, object);
    places.any(|(before, after)| {
        // The `product` in `item.product`. But `closest.product` can be the one of the page.
        if before.ends_with('.') && !before.ends_with("closest.") {
            return false;
        }
        // `{% render 'card', product: item %}` only gives a name.
        if after.starts_with(':') {
            return false;
        }
        let Some(read) = after.strip_prefix('.') else {
            return true;
        };
        let rest = read.trim_start().strip_prefix(property);
        rest.is_some_and(|rest| property.is_empty() || !rest.starts_with(is_part_of_name))
    })
}

/// What's before and after each place of a word, without the spaces beside it.
fn places_of<'a>(markup: &'a str, word: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
    let places = markup.match_indices(word);
    let places = places.map(move |(start, _)| (&markup[..start], &markup[start + word.len()..]));
    // `card_product` is another word.
    let places = places.filter(|(before, after)| {
        !before.ends_with(is_part_of_name) && !after.starts_with(is_part_of_name)
    });
    places.map(|(before, after)| (before.trim_end(), after.trim_start()))
}

fn is_part_of_name(letter: char) -> bool {
    letter.is_alphanumeric() || "_-".contains(letter)
}

fn is_in_text(before: &str) -> bool {
    let mut quotes = ['\'', '"'].iter();
    quotes.any(|quote| before.matches(*quote).count() % 2 == 1)
}

#[cfg(test)]
mod tests {
    use super::names_read_in;
    use crate::core::page::liquid_tags::tags_in;

    #[test]
    fn code_that_reads_something_of_the_page_is_recognised() {
        let wanted = [
            "cart.items",
            "collection",
            "handle",
            "product",
            "request.path",
        ];
        let wanted = wanted.map(str::to_string).into();
        let all = "cart.items collection handle product request.path";
        for (text, expected) in [
            (
                "{{ product.title | append: cart.items }}",
                "cart.items product",
            ),
            ("{% render 'card', product: item.product, handle : 1 %}", ""),
            (
                "{{ card_product.title }}{{ 'product-card' }}{{ cart.items_count }}",
                "",
            ),
            ("{{ closest.product }}", "product"),
            ("{{ closest['collection'] }}", "collection"),
            ("{{ closest[kind].title }}", all),
            ("{{ [kind].title }}", all),
            ("{{ ['product'].title }}", "product"),
            ("{{ 'a [b]' | split: '[' }}{{ collections[0] }}", ""),
            ("{% render 'item', product: product %}", "product"),
            ("{{ all_products[handle].available }}", "handle"),
            (
                "{{ product.handle }}{{ request.locale.iso_code }}",
                "product",
            ),
            ("{{ request . path }}", "request.path"),
            (
                "{{ request['path'] }}{% assign where = request %}",
                "request.path",
            ),
            ("{% assign now = cart %}", "cart.items"),
            ("{% if link.active %}", "request.path"),
            ("{% paginate blog.articles by 5 %}", "request.path"),
            ("{% form 'localization' %}", "request.path"),
        ] {
            let tags = tags_in(text);
            let found = tags.iter().map(|tag| names_read_in(tag, &wanted));
            let found: Vec<String> = found.reduce(|a, b| &a | &b).unwrap().into_iter().collect();
            assert_eq!(found.join(" "), expected, "{text}");
        }
    }
}

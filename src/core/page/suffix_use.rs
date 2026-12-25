//! Finds out whether the code of a file can tell `product.gift` from `product`, from the way it
//! uses the word `template`.

use crate::core::page::liquid_tags::name_in_quotes;
use crate::core::page::page_objects::is_page_type;

/// Whether another layout has to be rendered for `product.gift` than for `product`.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum SuffixUse {
    #[default]
    None,
    /// The page can differ, but gate only says so: `template` is compared with a kind of page, as
    /// in `template == 'product'`, or printed.
    Slightly,
    /// In any other way, such as `template.suffix`.
    Reads,
}

/// `template.name` is the same with every suffix.
pub fn suffix_use(markup: &str) -> SuffixUse {
    let is_part_of_name = |letter: char| letter.is_alphanumeric() || "_-".contains(letter);
    let places = markup.match_indices("template");
    let uses = places.map(|(start, word)| {
        let (before, after) = (&markup[..start], &markup[start + word.len()..]);
        let is_text = ['\'', '"']
            .iter()
            .any(|quote| before.matches(*quote).count() % 2 == 1);
        let is_other_name = before.ends_with(|last| is_part_of_name(last) || last == '.')
            || after.starts_with(is_part_of_name);
        // `{% render 'card', template: 'x' %}` only gives a name.
        let is_the_same = [".name", ".directory", ":"];
        let is_the_same = is_the_same.iter().any(|part| after.starts_with(part));
        if is_text || is_other_name || is_the_same {
            SuffixUse::None
        } else if is_compared_with_page_type(after) {
            SuffixUse::Slightly
        } else {
            SuffixUse::Reads
        }
    });
    uses.max().unwrap_or_default()
}

/// `after` is what follows `template`, such as `== 'product' or a`.
fn is_compared_with_page_type(after: &str) -> bool {
    let operators = ["==", "!=", "<>", "contains"];
    let mut compared_with = operators
        .iter()
        .filter_map(|operator| after.trim_start().strip_prefix(operator));
    let name = compared_with
        .next()
        .and_then(|name| name_in_quotes(name.trim_start()));
    // `customers` stands for `customers/login` and the others in that folder.
    name.is_some_and(|(name, _)| is_page_type(name) || name == "customers")
}

#[cfg(test)]
mod tests {
    use super::SuffixUse;
    use super::suffix_use;

    #[test]
    fn code_that_can_tell_a_suffix_is_recognised() {
        for (markup, expected) in [
            ("template.name == 'product'", SuffixUse::None),
            ("'x', template: my_template", SuffixUse::None),
            ("text = 'a template'", SuffixUse::None),
            ("page.template or grid-template", SuffixUse::None),
            (
                "template == 'page' or template contains \"cart\"",
                SuffixUse::Slightly,
            ),
            ("template == 'page' or template.suffix", SuffixUse::Reads),
            ("template == 'page.contact'", SuffixUse::Reads),
            ("template contains 'landing'", SuffixUse::Reads),
            ("parts = template | split: '.'", SuffixUse::Reads),
        ] {
            assert_eq!(suffix_use(markup), expected, "{markup}");
        }
    }
}

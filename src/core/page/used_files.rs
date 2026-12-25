//! Finds which files a Liquid file uses, also through its snippets and static blocks: for the
//! sections of a layout, whose settings gate has to read before anything is rendered, and for
//! `gate render <file>`.
//!
//! This can find too much, such as a tag in a branch that never runs. The engine says
//! afterwards which of the tags that place a section or choose a layout did run.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::core::engine::part::Part;
use crate::core::page::liquid_tags::Tag;
use crate::core::page::liquid_tags::name_in_quotes;
use crate::core::page::liquid_tags::tags_in;

/// What one file uses, or several together.
#[derive(Clone, Default)]
pub struct Uses {
    /// Snippets, blocks and the assets that are printed inside the page, such as
    /// `snippets/card.liquid`. Those of several files have the files themselves too.
    pub files: BTreeSet<String>,
    /// Whether it prints an asset whose name is put together, so it can be any.
    pub any_asset: bool,
    /// The sections and section groups that are rendered in its place, such as
    /// `sections/header.liquid` and `sections/footer-group.json`.
    pub sections: BTreeSet<String>,
    /// What follows the name in each `{% layout %}`.
    pub layout_tags: Vec<String>,
    pub suffix: SuffixUse,
}

/// Whether the tags of a file can tell `product.gift` from `product`. An output alone doesn't
/// count, because then the rest of the page is the same.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum SuffixUse {
    #[default]
    None,
    /// Only by comparing `template` with a name without a suffix, as in `template == 'product'`.
    Compares,
    /// In any other way, such as `template.suffix`.
    Reads,
}

/// What each Liquid file of the theme uses by itself.
pub struct ThemeUses {
    by_file: BTreeMap<String, Uses>,
}

impl ThemeUses {
    /// `files` has the text of the theme's Liquid files by path.
    pub fn read(files: &BTreeMap<String, String>) -> ThemeUses {
        let by_file = files.iter();
        let by_file = by_file.map(|(path, text)| (path.clone(), uses_in(text, files)));
        ThemeUses {
            by_file: by_file.collect(),
        }
    }

    /// What these files use, and the files that they use, and so on.
    pub fn of_all(&self, start: impl IntoIterator<Item = String>) -> Uses {
        let mut all = Uses::default();
        let mut waiting: Vec<String> = start.into_iter().collect();
        while let Some(path) = waiting.pop() {
            if !all.files.insert(path.clone()) {
                continue;
            }
            let Some(uses) = self.by_file.get(&path) else {
                continue;
            };
            waiting.extend(uses.files.iter().cloned());
            all.any_asset |= uses.any_asset;
            all.sections.extend(uses.sections.iter().cloned());
            all.layout_tags.extend(uses.layout_tags.iter().cloned());
            all.suffix = all.suffix.max(uses.suffix);
        }
        all
    }
}

/// The Liquid files of a section and of the blocks that a merchant has put in.
pub fn files_of_part(part: &Part) -> Vec<String> {
    let own = part.file.iter().map(|file| format!("{file}.liquid"));
    let blocks = part.blocks.iter().chain(part.static_blocks.values());
    own.chain(blocks.flat_map(files_of_part)).collect()
}

fn uses_in(text: &str, files: &BTreeMap<String, String>) -> Uses {
    let mut uses = Uses::default();
    for tag in tags_in(text) {
        add_tag(&mut uses, &tag, files);
        add_inline_assets(&mut uses, tag.markup);
        // `{% # a comment %}` has no name.
        if !["echo", ""].contains(&tag.name) {
            uses.suffix = uses.suffix.max(suffix_use(tag.markup));
        }
    }
    uses
}

fn add_tag(uses: &mut Uses, Tag { name, markup }: &Tag, files: &BTreeMap<String, String>) {
    uses.sections.extend(placed_file(name, markup));
    match (*name, name_in_quotes(markup)) {
        ("layout", _) => uses.layout_tags.push((*markup).to_string()),
        ("render" | "include", Some((file, _))) => {
            // Shopify finds `{% render 'Card' %}` in card.liquid too.
            let snippet = format!("snippets/{}.liquid", file.trim_end_matches(".liquid"));
            let found = files.keys().find(|one| one.eq_ignore_ascii_case(&snippet));
            uses.files.extend(found.cloned());
        }
        // `{% include name %}` can be any of them.
        ("include", None) => {
            let snippets = files.keys().filter(|path| path.starts_with("snippets/"));
            uses.files.extend(snippets.cloned());
        }
        // `{% content_for 'block', type: 'title', id: 'title' %}`
        ("content_for", Some(("block", options))) => {
            let block_type = options.split_once("type:").map(|(_, rest)| rest.trim());
            if let Some((block, _)) = block_type.and_then(name_in_quotes) {
                uses.files.insert(format!("blocks/{block}.liquid"));
            }
        }
        _ => {}
    }
}

/// The section or section group that a tag puts in its place.
pub fn placed_file(name: &str, markup: &str) -> Option<String> {
    match (name, name_in_quotes(markup)) {
        ("section", Some((file, ""))) => Some(format!("sections/{file}.liquid")),
        ("sections", Some((file, ""))) => Some(format!("sections/{file}.json")),
        _ => None,
    }
}

/// `{{ 'cart.svg' | inline_asset_content }}`, also in an `assign`.
fn add_inline_assets(uses: &mut Uses, markup: &str) {
    let mut before_filter: Vec<&str> = markup.split("inline_asset_content").collect();
    before_filter.pop();
    for before in before_filter {
        let value = before.trim_end().trim_end_matches('|');
        let value = value.rsplit_once('=').map_or(value, |(_, value)| value);
        match name_in_quotes(value.trim()) {
            Some((asset, "")) => {
                uses.files.insert(format!("assets/{asset}"));
            }
            _ => uses.any_asset = true,
        }
    }
}

/// `template.name` is the same with every suffix.
fn suffix_use(markup: &str) -> SuffixUse {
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
        } else if is_compared_without_suffix(after) {
            SuffixUse::Compares
        } else {
            SuffixUse::Reads
        }
    });
    uses.max().unwrap_or_default()
}

/// `after` is what follows `template`, such as `== 'product' or a`.
fn is_compared_without_suffix(after: &str) -> bool {
    let operators = ["==", "!=", "<>", "contains"];
    let mut compared_with = operators
        .iter()
        .filter_map(|operator| after.trim_start().strip_prefix(operator));
    let name = compared_with
        .next()
        .and_then(|name| name_in_quotes(name.trim_start()));
    name.is_some_and(|(name, _)| !name.contains('.'))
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
                SuffixUse::Compares,
            ),
            ("template == 'page' or template.suffix", SuffixUse::Reads),
            ("template == 'page.contact'", SuffixUse::Reads),
            ("parts = template | split: '.'", SuffixUse::Reads),
        ] {
            assert_eq!(suffix_use(markup), expected, "{markup}");
        }
    }
}

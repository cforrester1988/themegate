//! Finds which files a part of a page uses, also through snippets, static blocks and the Liquid
//! in settings: for the sections of a layout, whose settings gate has to read before anything
//! is rendered, and for `gate render <file>`.
//!
//! This can find too much, such as a tag in a branch that never runs. When a tag doesn't say
//! which file it means, it counts as using all that it could. The engine says afterwards which
//! files it began, and which of the tags that place a section or choose a layout did run.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::core::engine::part::Part;
use crate::core::page::liquid_in_settings::liquid_of;
use crate::core::page::liquid_tags::Tag;
use crate::core::page::liquid_tags::argument;
use crate::core::page::liquid_tags::name_in_quotes;
use crate::core::page::liquid_tags::tags_in;
use crate::core::page::object_use::names_read_in;
use crate::core::page::suffix_use::SuffixUse;
use crate::core::page::suffix_use::suffix_use;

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
    /// The variables that it may read and that some state of the page changes, such as `product`.
    pub names: BTreeSet<String>,
}

/// What each Liquid file of the theme uses by itself.
pub struct ThemeUses {
    by_file: BTreeMap<String, Uses>,
    /// The variables to look for.
    names: BTreeSet<String>,
}

impl ThemeUses {
    /// `files` has the text of the theme's Liquid files by path, and `theme_blocks` each block
    /// as its schema makes it, by its type. `names` are the variables that some state of a page
    /// changes, and empty when it doesn't matter who reads them.
    pub fn read(
        files: &BTreeMap<String, String>,
        theme_blocks: &BTreeMap<String, Part>,
        names: BTreeSet<String>,
    ) -> ThemeUses {
        // `in_text` looks up the names of all files, so they have to be here before the first
        // text is read.
        let mut uses = ThemeUses {
            by_file: files
                .keys()
                .map(|path| (path.clone(), Uses::default()))
                .collect(),
            names,
        };
        let mut by_file = BTreeMap::new();
        for (path, text) in files {
            by_file.insert(path.clone(), uses.in_text(text));
        }
        // A block that the Liquid places can have the Liquid of its schema's defaults.
        for (block_type, block) in theme_blocks {
            if let Some(uses_of_file) = by_file.get_mut(&format!("blocks/{block_type}.liquid")) {
                uses_of_file.add(uses.in_settings(block));
            }
        }
        uses.by_file = by_file;
        uses
    }

    /// All that a section uses, with its settings and the blocks that a merchant has put in.
    pub fn of_part(&self, part: &Part) -> Uses {
        let mut own = Uses::default();
        let mut waiting = vec![part];
        while let Some(part) = waiting.pop() {
            let file = part.file.iter().map(|file| format!("{file}.liquid"));
            own.files.extend(file);
            own.add(self.in_settings(part));
            waiting.extend(part.blocks.iter().chain(part.static_blocks.values()));
        }
        let through_files = self.of_all(own.files.clone());
        own.add(through_files);
        own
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
            all.add(Uses {
                // Each is added when its turn comes, and then its own files wait too.
                files: BTreeSet::new(),
                ..uses.clone()
            });
        }
        all
    }

    /// Liquid in the settings of this section or block alone (liquid_in_settings.rs).
    fn in_settings(&self, part: &Part) -> Uses {
        let mut uses = Uses::default();
        for text in part.settings.values().filter_map(liquid_of) {
            uses.add(self.in_text(text));
        }
        uses
    }

    fn in_text(&self, text: &str) -> Uses {
        let mut uses = Uses::default();
        for tag in tags_in(text) {
            self.add_tag(&mut uses, &tag);
            add_inline_assets(&mut uses, tag.markup);
            uses.names.extend(names_read_in(&tag, &self.names));
            let suffix = match tag.name {
                // `{% # a comment %}` has no name.
                "" => SuffixUse::None,
                // The rest of the page is the same.
                "echo" => suffix_use(tag.markup).min(SuffixUse::Slightly),
                _ => suffix_use(tag.markup),
            };
            uses.suffix = uses.suffix.max(suffix);
        }
        uses
    }

    fn add_tag(&self, uses: &mut Uses, Tag { name, markup }: &Tag) {
        uses.sections.extend(placed_file(name, markup));
        match (*name, name_in_quotes(markup)) {
            ("layout", _) => uses.layout_tags.push((*markup).to_string()),
            ("render" | "include", Some((file, _))) => {
                // Shopify finds `{% render 'Card' %}` in card.liquid too.
                let snippet = format!("snippets/{}.liquid", file.trim_end_matches(".liquid"));
                let mut files = self.by_file.keys();
                let found = files.find(|one| one.eq_ignore_ascii_case(&snippet));
                uses.files.extend(found.cloned());
            }
            ("include", None) => uses.files.extend(self.all_in("snippets/")),
            // The merchant's blocks, which the template has.
            ("content_for", Some(("blocks", _))) => {}
            // `{% content_for 'block', type: 'title', id: 'title' %}`
            ("content_for", _) => {
                let block_type = argument(markup, "type").and_then(name_in_quotes);
                match block_type {
                    Some((block, _)) => {
                        uses.files.insert(format!("blocks/{block}.liquid"));
                    }
                    None => uses.files.extend(self.all_in("blocks/")),
                }
            }
            _ => {}
        }
    }

    fn all_in(&self, folder: &str) -> impl Iterator<Item = String> {
        let files = self.by_file.keys();
        files.filter(move |path| path.starts_with(folder)).cloned()
    }
}

impl Uses {
    fn add(&mut self, other: Uses) {
        self.files.extend(other.files);
        self.any_asset |= other.any_asset;
        self.sections.extend(other.sections);
        self.layout_tags.extend(other.layout_tags);
        self.suffix = self.suffix.max(other.suffix);
        self.names.extend(other.names);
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

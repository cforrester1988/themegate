//! Builds the parts of a theme's pages with their settings, blocks and data, so that the
//! engine can render them. Nothing here is about a command: `gate render` uses it, and so
//! will tests of a theme's code.

mod addresses;
mod changed_names;
mod colors;
mod fonts;
pub mod layouts;
mod left_out;
mod liquid_in_settings;
mod liquid_tags;
mod markers;
mod named_files;
mod object_use;
mod page_builder;
mod page_objects;
pub mod page_states;
mod part_schemas;
mod resources;
mod schema;
mod section_reader;
mod sections_in_files;
mod setting_values;
mod suffix_use;
mod template_name;
mod theme_settings;
mod unused_sections;
mod used_files;
mod wrapper;

#[cfg(test)]
mod skipped_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod whole_page_tests;

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use crate::core::engine::Render;
use crate::core::engine::Shared;
use crate::core::engine::store::Store;
use crate::core::engine::theme_files::read_theme;
use crate::core::engine::translations::read_editor_texts;
use crate::core::objects::list::ObjectList;
use crate::core::page::changed_names::names_that_change;
use crate::core::page::page_builder::PageBuilder;
use crate::core::page::page_states::PageState;
use crate::core::page::part_schemas::PartSchemas;
use crate::core::page::theme_settings::read_theme_settings;
use crate::core::page::used_files::ThemeUses;
use crate::core::project::files::list_json_files;
use crate::core::report::problem::Problem;

/// What a run renders, ready for the engine.
pub struct ThemePages {
    pub shared: Shared,
    pub parts: Vec<PlacedPart>,
    /// The files that the layouts and Liquid templates ask for and that are there, such as
    /// `sections/header-group.json`.
    pub asked_files: BTreeSet<String>,
    /// Parts that can't be rendered here, each in words. That's no mistake.
    pub left_out: Vec<String>,
    /// How many of the objects that settings pick are copies of the sample store's.
    pub stand_ins: usize,
    /// What couldn't be read. The run isn't finished then.
    pub problems: Vec<Problem>,
}

/// One file to render in its place on a page.
pub struct PlacedPart {
    pub kind: PartKind,
    /// The file that puts it on the page. For a section it's the template, the section group or
    /// the section's own file.
    pub file: String,
    /// What a section is called in that file, such as `main`.
    pub name: Option<String>,
    /// The template of the page. Nothing for a section that no page has.
    pub page: Option<String>,
    /// Nothing for the usual one.
    pub state: Option<&'static PageState>,
    pub asked_by: Option<AskedBy>,
    /// What each `{% layout %}` of a Liquid template says.
    pub layout_tags: Vec<String>,
    pub role: Role,
    pub render: Render,
}

/// What a part is there for when the user has named some files.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    /// It uses one of the files, or none were named.
    Wanted,
    /// It only tells whether a wanted one is on the page. Its own mistakes are reported when
    /// that one isn't.
    OnlyAsks,
    Unneeded,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PartKind {
    Section,
    /// One that no page has.
    UnusedSection,
    Layout,
    /// A Liquid template.
    Template,
}

/// The part with the tag `section`, `sections` or `layout` that asks for this one. The part is
/// only on the page when that tag runs, which the engine knows afterwards.
pub struct AskedBy {
    /// Its place in the list of parts.
    pub part: usize,
    /// What the tag names, such as `sections/header-group.json`.
    pub file: String,
}

impl PlacedPart {
    /// Such as `templates/index.json (main)`.
    pub fn written_in(&self) -> String {
        match &self.name {
            Some(name) => format!("{} ({name})", self.file),
            None => self.file.clone(),
        }
    }

    /// The same with the page, unless that's the file itself, and with its state.
    pub fn place(&self) -> String {
        let mut place = self.written_in();
        if let Some(page) = self.page.as_ref().filter(|page| **page != self.file) {
            place.push_str(&format!(" on {page}"));
        }
        if let Some(state) = self.state {
            place.push_str(&format!(" {}", state.words));
        }
        place
    }
}

/// Which pages a run needs.
pub struct PageChoice<'a> {
    pub language: &'a str,
    /// Also the pages in other states than the usual one.
    pub states: bool,
    /// Leave out what no state can change. Only a test does without it.
    pub skips_unchanged: bool,
    /// Report variables and properties that don't exist.
    pub strict_names: bool,
}

/// `list_folder` is the one with Shopify's list, and `list` what it says. The error means
/// that nothing can be rendered.
pub fn read_pages(
    theme_root: &Path,
    list_folder: &Path,
    list: &ObjectList,
    mut store: Store,
    wanted: &PageChoice,
) -> Result<ThemePages, Problem> {
    let mut shared = read_theme(theme_root, list_folder, list, Store::empty())?;
    let editor_texts = read_editor_texts(theme_root)?;
    store.set_language(wanted.language);
    // A theme can have 30 languages, and each engine would read them all.
    shared.translations.keep_only(wanted.language);
    let mut settings = read_theme_settings(theme_root, store, editor_texts)?;
    let schemas = PartSchemas::read(&shared.files);
    let theme_blocks = schemas.unchanged_blocks(&mut settings.for_parts);
    let changing = names_that_change(&settings.for_parts.store);
    let uses = ThemeUses::read(&shared.files, &theme_blocks, changing);

    let mut builder = PageBuilder {
        theme_root,
        files: &shared.files,
        uses: &uses,
        schemas: &schemas,
        values: &mut settings.for_parts,
        static_sections: settings.static_sections,
        strict_names: wanted.strict_names,
        states: wanted.states,
        skips_unchanged: wanted.skips_unchanged,
        parts: Vec::new(),
        left_out: Vec::new(),
        problems: schemas.problems(),
        asked_files: BTreeMap::new(),
        with_layout: Vec::new(),
    };
    let json_files = list_json_files(theme_root)?;
    // Such as `templates/index.context.canada.json`.
    let is_for_one_market = |path: &&String| path.contains(".context.");
    let templates = json_files.iter().filter(|path| !is_for_one_market(path));
    for path in templates.filter(|path| path.starts_with("templates/")) {
        builder.add_json_template(path);
    }
    let templates = shared.files.keys();
    for path in templates.filter(|path| path.starts_with("templates/")) {
        builder.add_liquid_template(path);
    }
    builder.add_layouts();
    builder.add_unused_sections();
    builder.name_what_is_left_out(&json_files);

    let PageBuilder {
        parts,
        left_out,
        problems,
        asked_files,
        ..
    } = builder;
    let stand_ins = settings.for_parts.store.stand_in_count();
    Ok(ThemePages {
        parts,
        asked_files: asked_files.into_keys().collect(),
        left_out,
        stand_ins,
        problems,
        shared: Shared {
            settings: settings.values,
            theme_blocks,
            data: settings.for_parts.store,
            ..shared
        },
    })
}

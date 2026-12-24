//! Builds the parts of a theme's pages with their settings, blocks and data, so that the
//! engine can render them. Nothing here is about a command: `gate render` uses it, and so
//! will tests of a theme's code.

mod addresses;
mod asked_files;
mod colors;
mod fonts;
mod liquid_in_settings;
mod markers;
mod page_builder;
mod page_objects;
mod part_schemas;
mod resources;
mod schema;
mod section_reader;
mod setting_values;
mod theme_settings;
mod unused_sections;
mod wrapper;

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
use crate::core::engine::translations::default_language;
use crate::core::engine::translations::read_editor_texts;
use crate::core::objects::list::ObjectList;
use crate::core::page::page_builder::PageBuilder;
use crate::core::page::part_schemas::PartSchemas;
use crate::core::page::theme_settings::read_theme_settings;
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
    /// Such as `templates/index.json (main)` for a section, or the file itself.
    pub written_in: String,
    /// The template of the page. Nothing for a section that no page has.
    pub page: Option<String>,
    pub asked_by: Option<AskedBy>,
    pub render: Render,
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

/// The part with the tag `section` or `sections` that places this one. The part is only on the
/// page when that tag runs, which the engine knows afterwards.
pub struct AskedBy {
    /// Its place in the list of parts.
    pub part: usize,
    /// What the tag names, such as `sections/header-group.json`.
    pub file: String,
}

impl PlacedPart {
    /// In words for the user.
    pub fn place(&self) -> String {
        match &self.page {
            Some(page) if !self.written_in.starts_with(page) => {
                format!("{} on {page}", self.written_in)
            }
            _ => self.written_in.clone(),
        }
    }
}

/// `list_folder` is the one with Shopify's list, and `list` what it says. The error means
/// that nothing can be rendered.
pub fn read_pages(
    theme_root: &Path,
    list_folder: &Path,
    list: &ObjectList,
    mut store: Store,
    strict_names: bool,
) -> Result<ThemePages, Problem> {
    let mut shared = read_theme(theme_root, list_folder, list, Store::empty())?;
    let editor_texts = read_editor_texts(theme_root)?;
    if let Some(language) = default_language(theme_root)? {
        store.set_language(&language);
    }
    // A theme can have 30 languages, and each engine would read them all.
    if let Some(language) = store.language() {
        shared.translations.keep_only(language);
    }
    let mut settings = read_theme_settings(theme_root, store, editor_texts)?;
    let schemas = PartSchemas::read(&shared.files);
    let theme_blocks = schemas.unchanged_blocks(&mut settings.for_parts);

    let mut builder = PageBuilder {
        theme_root,
        files: &shared.files,
        schemas: &schemas,
        values: &mut settings.for_parts,
        static_sections: settings.static_sections,
        strict_names,
        parts: Vec::new(),
        left_out: Vec::new(),
        problems: schemas.problems(),
        asked_files: BTreeMap::new(),
        with_layout: Vec::new(),
    };
    for path in list_json_files(theme_root)? {
        // Such as `templates/index.context.canada.json`.
        if let Some((parent, _)) = path.split_once(".context.") {
            let left_out = match parent.strip_prefix("sections/") {
                Some(group) => format!("the section group {group} for one market"),
                None => "a template's changes for one market".to_string(),
            };
            builder.left_out.push(left_out);
        } else if path.starts_with("templates/") {
            builder.add_json_template(&path);
        }
    }
    let templates = shared.files.keys();
    for path in templates.filter(|path| path.starts_with("templates/")) {
        builder.add_liquid_template(path);
    }
    builder.add_layouts();
    builder.add_unused_sections();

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

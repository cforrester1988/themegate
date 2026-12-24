//! Builds the parts of a theme's pages with their settings, blocks and data, so that the
//! engine can render them. Nothing here is about a command: `gate render` uses it, and so
//! will tests of a theme's code.

mod addresses;
mod colors;
mod fonts;
mod json_template;
mod liquid_in_settings;
mod markers;
mod page_objects;
mod part_schemas;
mod resources;
mod schema;
mod setting_values;
mod theme_settings;

#[cfg(test)]
mod tests;

use std::path::Path;

use serde_json::Map;

use crate::core::engine::Render;
use crate::core::engine::Shared;
use crate::core::engine::store::Store;
use crate::core::engine::theme_files::read_theme;
use crate::core::engine::translations::default_language;
use crate::core::engine::translations::read_editor_texts;
use crate::core::objects::list::ObjectList;
use crate::core::page::json_template::Content;
use crate::core::page::json_template::TemplateReader;
use crate::core::page::page_objects::page_objects;
use crate::core::page::part_schemas::PartSchemas;
use crate::core::page::setting_values::SettingValues;
use crate::core::page::theme_settings::read_theme_settings;
use crate::core::project::files::list_json_files;
use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;

/// The sections of all JSON templates, ready for the engine.
pub struct ThemePages {
    pub shared: Shared,
    pub sections: Vec<PlacedSection>,
    /// Parts that can't be rendered here, each in words. That's no mistake.
    pub left_out: Vec<String>,
    /// How many of the objects that settings pick are copies of the sample store's.
    pub stand_ins: usize,
    /// What couldn't be read. The run isn't finished then.
    pub problems: Vec<Problem>,
}

pub struct PlacedSection {
    /// Such as `templates/index.json`.
    pub template: String,
    /// What the template calls it, such as `main`.
    pub name: String,
    pub render: Render,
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
    let (settings, mut values) = read_theme_settings(theme_root, store, editor_texts)?;
    let schemas = PartSchemas::read(&shared.files);

    let mut pages = ThemePages {
        sections: Vec::new(),
        left_out: Vec::new(),
        stand_ins: 0,
        problems: schemas.problems(),
        shared: Shared {
            settings,
            theme_blocks: schemas.unchanged_blocks(&mut values),
            ..shared
        },
    };
    for path in list_json_files(theme_root)? {
        if !path.starts_with("templates/") {
            continue;
        }
        // Such as `templates/index.context.canada.json`.
        if path.contains(".context.") {
            pages
                .left_out
                .push("a template's changes for one market".to_string());
            continue;
        }
        pages.add_template(theme_root, &path, &schemas, &mut values, strict_names);
    }
    pages.stand_ins = values.store.stand_in_count();
    pages.shared.data = values.store;
    Ok(pages)
}

impl ThemePages {
    fn add_template(
        &mut self,
        theme_root: &Path,
        path: &str,
        schemas: &PartSchemas,
        values: &mut SettingValues,
        strict_names: bool,
    ) {
        let mut reader = TemplateReader {
            path,
            schemas,
            values,
            left_out: &mut self.left_out,
        };
        let read = read_text(theme_root, path)
            .and_then(|text| {
                read_json(&SourceText::new(path, text))
                    .map_err(|(line, reason)| format!("line {line}: {reason}"))
            })
            .and_then(|template| reader.sections(&template));
        let sections = match read {
            Ok(sections) => sections,
            Err(reason) => {
                self.add_problem(path, &format!("{path} can't be rendered: {reason}"));
                return;
            }
        };

        let globals = page_objects(path.trim_end_matches(".json"), &values.store);
        let mut broken = Vec::new();
        for content in sections {
            match content {
                Content::Section(name, part) => self.sections.push(PlacedSection {
                    template: path.to_string(),
                    name,
                    render: Render {
                        name: part.file.clone().unwrap_or_default(),
                        section: Some(*part),
                        globals: globals.clone(),
                        variables: Map::new(),
                        strict_names,
                    },
                }),
                Content::LeftOut(reason) => self.left_out.push(reason),
                // The problem with its schema says so already.
                Content::Unreadable => {}
                Content::Broken(reason) => broken.push(reason),
            }
        }
        // One problem for a file, however much is wrong in it.
        if !broken.is_empty() {
            let reasons = broken.join(", and ");
            self.add_problem(path, &format!("{path} isn't rendered in full: {reasons}"));
        }
    }

    fn add_problem(&mut self, path: &str, message: &str) {
        self.problems.push(Problem {
            path: Some(path.to_string()),
            ..Problem::new(ProblemCode::BrokenTemplate, message)
        });
    }
}

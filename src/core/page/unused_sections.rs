//! Renders the sections that no page of the theme has, once each, as a merchant would first
//! see them: about half of a theme's section files wait to be added in the theme editor.

use std::collections::BTreeSet;

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::page::PartKind;
use crate::core::page::PlacedPart;
use crate::core::page::Role;
use crate::core::page::markers::unknown;
use crate::core::page::page_builder::PageBuilder;
use crate::core::page::page_objects::is_page_type;
use crate::core::page::page_objects::objects_of_any_page;
use crate::core::page::page_objects::page_objects;
use crate::core::page::schema::PartSchema;
use crate::core::page::schema::Places;
use crate::core::page::section_reader::SectionReader;

/// Where a merchant can add a section.
enum Place<'a> {
    /// In a template of this kind.
    Template(&'a str),
    /// In a section group of this type, such as `header`.
    Group(&'a str),
    /// The schema doesn't say.
    Unknown,
}

impl PageBuilder<'_> {
    pub fn add_unused_sections(&mut self) {
        let used = self.parts.iter().map(|part| part.render.name.clone());
        let used: BTreeSet<String> = used.collect();
        let schemas = self.schemas;
        for (file, schema) in schemas.sections() {
            if !used.contains(file) {
                self.add_unused_section(file, schema);
            }
        }
    }

    /// With the settings and blocks of its first preset, or of its `default`, or else with
    /// those that each setting has by itself.
    fn add_unused_section(&mut self, file: &str, schema: &PartSchema) {
        let (page, location) = self.page_of(schema);
        let name = file.trim_start_matches("sections/");
        let mut reader = SectionReader {
            path: file,
            id_start: "template--1__",
            location,
            schemas: self.schemas,
            values: self.values,
            left_out: &mut self.left_out,
        };
        let written = schema.preset.as_ref().or(schema.default.as_ref());
        let mut part = reader.with_schema(name, file, schema, written);
        for property in ["index", "index0"] {
            let index = unknown(format!("section.{property} of a section without a page"));
            part.properties.insert(property.to_string(), index);
        }
        let name = if schema.preset.is_some() {
            "preset"
        } else {
            "no preset"
        };
        let render = self.render(file, Some(part), &page);
        self.parts.push(PlacedPart {
            kind: PartKind::UnusedSection,
            file: format!("{file}.liquid"),
            name: Some(name.to_string()),
            page: None,
            state: None,
            asked_by: None,
            layout_tags: Vec::new(),
            role: Role::Wanted,
            render,
        });
    }

    /// What the page has, and what `section.location` says.
    fn page_of(&self, schema: &PartSchema) -> (Map<String, Value>, Value) {
        let store = &self.values.store;
        match place_of(schema) {
            Place::Template(kind) => {
                let page = page_objects(&format!("templates/{kind}"), None, store);
                (page, json!("template"))
            }
            Place::Group(group_type) => (
                page_objects("templates/index", None, store),
                json!(group_type),
            ),
            Place::Unknown => {
                let location = unknown("section.location of a section without a page");
                (objects_of_any_page(store), location)
            }
        }
    }
}

/// The theme editor offers only sections with a preset. One of those that isn't limited to
/// some pages can be added to the home page, so it has to work there. The others are for a
/// page that only the theme's author knows, or for a script.
fn place_of(schema: &PartSchema) -> Place<'_> {
    if let Some(Places { templates, groups }) = &schema.enabled_on {
        if templates.iter().any(|kind| kind == "*") {
            return Place::Template("index");
        }
        if let Some(kind) = templates.iter().find(|kind| is_page_type(kind)) {
            return Place::Template(kind);
        }
        return match groups.iter().find(|group| *group != "*") {
            Some(group) => Place::Group(group),
            None => Place::Unknown,
        };
    }
    let disabled = schema.disabled_on.as_ref();
    let not_on_home = disabled.is_some_and(|places| {
        let mut templates = places.templates.iter();
        templates.any(|kind| kind == "*" || kind == "index")
    });
    if schema.preset.is_some() && !not_on_home {
        Place::Template("index")
    } else {
        Place::Unknown
    }
}

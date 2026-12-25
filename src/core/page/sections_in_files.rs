//! Reads the sections that a file has: a JSON template, a section group, or a section's own
//! file when a layout places it by itself.

use serde_json::Value;
use serde_json::json;

use crate::core::engine::part::Part;
use crate::core::page::markers::unknown;
use crate::core::page::page_builder::PageBuilder;
use crate::core::page::section_reader::Content;
use crate::core::page::section_reader::SectionReader;
use crate::core::page::section_reader::is_hidden;
use crate::core::page::template_name::without_ending;
use crate::core::page::theme_settings::DATA;
use crate::core::project::files::read_text;
use crate::core::shopify::json_text::JsonValue;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;

impl PageBuilder<'_> {
    /// The sections behind `{% section %}` or `{% sections %}`, by their name in the file. Every
    /// page has the same ones, so each file is read once. A file that isn't there has none, and
    /// the engine says whether a page really asks for it.
    pub fn asked_sections(&mut self, file: &str) -> Vec<(String, Part)> {
        if let Some(sections) = self.asked_files.get(file) {
            return sections.clone();
        }
        // A file outside of the theme's own folder for sections isn't there for Shopify.
        if file.split('/').any(|part| part == "..") {
            return Vec::new();
        }
        let sections = if file.ends_with(".json") {
            if !self.theme_root.join(file).exists() {
                return Vec::new();
            }
            self.section_group(file)
        } else {
            if !self.files.contains_key(file) {
                return Vec::new();
            }
            let section = self.static_section(without_ending(file));
            let section = section.map(|part| ("static".to_string(), part));
            section.into_iter().collect()
        };
        self.asked_files.insert(file.to_string(), sections.clone());
        sections
    }

    /// <https://shopify.dev/docs/storefronts/themes/architecture/section-groups>
    fn section_group(&mut self, path: &str) -> Vec<(String, Part)> {
        let location = |group: &JsonValue| match group.get("type").and_then(JsonValue::as_text) {
            Some(group_type) => json!(group_type),
            None => unknown("section.location in a group without a `type`"),
        };
        let read = self.read_sections(path, "sections--1__", location);
        read.map_or(Vec::new(), |(_, sections)| sections)
    }

    /// Nothing when a merchant has hidden it, or when its schema can't be read, which is a
    /// problem already.
    /// <https://shopify.dev/docs/storefronts/themes/architecture/sections#statically-render-a-section>
    fn static_section(&mut self, file: &str) -> Option<Part> {
        let schema = self.schemas.get(file)?;
        let name = file.trim_start_matches("sections/");
        let saved = self.static_sections.as_ref();
        let saved = saved.and_then(|sections| sections.get(name));
        if saved.is_some_and(is_hidden) {
            return None;
        }
        let mut reader = SectionReader {
            path: if saved.is_some() { DATA } else { file },
            id_start: "",
            location: json!("static"),
            schemas: self.schemas,
            values: self.values,
            left_out: &mut self.left_out,
        };
        let written = saved.or(schema.default.as_ref());
        let mut part = reader.with_schema(name, file, schema, written);
        // https://shopify.dev/docs/api/liquid/objects/section#section-index
        for property in ["index", "index0"] {
            part.properties.insert(property.to_string(), Value::Null);
        }
        Some(part)
    }

    /// The JSON of a template or a group, and its sections by name. What's wrong with it
    /// becomes a problem.
    pub fn read_sections(
        &mut self,
        path: &str,
        id_start: &str,
        location: impl Fn(&JsonValue) -> Value,
    ) -> Option<(JsonValue, Vec<(String, Part)>)> {
        let read = read_text(self.theme_root, path).and_then(|text| {
            read_json(&SourceText::new(path, text))
                .map_err(|(line, reason)| format!("line {line}: {reason}"))
        });
        let contents = read.and_then(|file| {
            let mut reader = SectionReader {
                path,
                id_start,
                location: location(&file),
                schemas: self.schemas,
                values: self.values,
                left_out: &mut self.left_out,
            };
            reader.in_order(&file).map(|contents| (file, contents))
        });
        let (file, contents) = match contents {
            Ok(read) => read,
            Err(reason) => {
                self.add_problem(path, &format!("{path} can't be rendered: {reason}"));
                return None;
            }
        };

        let mut sections = Vec::new();
        let mut broken = Vec::new();
        for content in contents {
            match content {
                Content::Section(name, part) => sections.push((name, *part)),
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
        Some((file, sections))
    }
}

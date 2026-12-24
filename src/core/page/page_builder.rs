//! Puts together what `gate render` renders of a theme: the sections of each template, the
//! Liquid templates, and the layouts with their own sections, once for each kind of page.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::engine::Render;
use crate::core::engine::part::Part;
use crate::core::page::AskedBy;
use crate::core::page::PartKind;
use crate::core::page::PlacedPart;
use crate::core::page::asked_files::Layout;
use crate::core::page::asked_files::layout_asked_for;
use crate::core::page::asked_files::sections_asked_for;
use crate::core::page::markers::rendered_apart;
use crate::core::page::markers::unknown;
use crate::core::page::page_objects::has_suffix;
use crate::core::page::page_objects::is_plain_text;
use crate::core::page::page_objects::page_objects;
use crate::core::page::page_objects::page_type_of;
use crate::core::page::part_schemas::PartSchemas;
use crate::core::page::section_reader::Content;
use crate::core::page::section_reader::SectionReader;
use crate::core::page::setting_values::SettingValues;
use crate::core::page::theme_settings::DATA;
use crate::core::page::wrapper::read_wrapper;
use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonValue;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;

pub struct PageBuilder<'a> {
    pub theme_root: &'a Path,
    /// The text of the theme's Liquid files by path.
    pub files: &'a BTreeMap<String, String>,
    pub schemas: &'a PartSchemas,
    pub values: &'a mut SettingValues,
    /// The sections in `settings_data.json`, by the name of their file.
    pub static_sections: Option<JsonValue>,
    pub strict_names: bool,

    pub parts: Vec<PlacedPart>,
    pub left_out: Vec<String>,
    pub problems: Vec<Problem>,
    /// The sections of each file that a layout or template asks for, such as
    /// `sections/footer-group.json`. Each has the place where it's written.
    pub asked_files: BTreeMap<String, Vec<(String, Part)>>,
    /// The pages that need a layout.
    pub with_layout: Vec<PageInLayout>,
}

/// What a layout has to know about the template inside it.
pub struct PageInLayout {
    /// Such as `templates/index.json`.
    template: String,
    layout: Layout,
    /// The value of `content_for_layout`.
    content: Value,
}

impl PageBuilder<'_> {
    /// Adds the sections of a JSON template.
    pub fn add_json_template(&mut self, path: &str) {
        let Some((template, sections)) =
            self.read_sections(path, "template--1__", |_| json!("template"))
        else {
            return;
        };
        let globals = page_objects(without_ending(path), &self.values.store);
        for (name, part) in sections {
            let place = format!("{path} ({name})");
            self.add_section(place, path, part, &globals, None);
        }
        let layout = match template.get("layout").map(|layout| &layout.content) {
            None => Layout::Named("theme".to_string()),
            Some(JsonContent::Text(name)) => Layout::Named(name.clone()),
            Some(JsonContent::Boolean(false)) => Layout::None,
            Some(_) => Layout::Unknown,
        };
        let content = match template.get("wrapper") {
            None => rendered_apart(path, "", ""),
            Some(wrapper) => match wrapper.as_text().and_then(read_wrapper) {
                Some((start, end)) => rendered_apart(path, &start, &end),
                None => unknown("a `wrapper` in another form than Shopify describes"),
            },
        };
        self.with_layout.push(PageInLayout {
            template: path.to_string(),
            layout,
            content,
        });
    }

    /// Adds a Liquid template and the sections that it places.
    pub fn add_liquid_template(&mut self, path: &str) {
        let globals = page_objects(without_ending(path), &self.values.store);
        self.add_file(PartKind::Template, path, path, globals);
        // `robots.txt` isn't a page.
        if !is_plain_text(without_ending(path)) {
            self.with_layout.push(PageInLayout {
                template: path.to_string(),
                layout: layout_asked_for(&self.files[path]),
                content: rendered_apart(path, "", ""),
            });
        }
    }

    /// Adds each layout once for each kind of page that uses it, because a header often reads
    /// which page it's on.
    pub fn add_layouts(&mut self) {
        let mut pages = std::mem::take(&mut self.with_layout);
        // `page.json` stands for the pages better than `page.contact.json`.
        pages.sort_by_key(|page| has_suffix(without_ending(&page.template)));
        let mut done = BTreeSet::new();
        for page in pages {
            let template = without_ending(&page.template);
            if !done.insert((page.layout.clone(), page_type_of(template))) {
                continue;
            }
            let name = match page.layout {
                Layout::Named(name) => name,
                Layout::None => continue,
                Layout::Unknown => {
                    let reason = "a layout that isn't named in plain text";
                    self.left_out.push(reason.to_string());
                    continue;
                }
            };
            let path = format!("layout/{name}.liquid");
            if !self.files.contains_key(&path) {
                let reason = format!("{} needs {path}, which isn't there", page.template);
                self.add_problem(&page.template, &reason);
                continue;
            }
            let mut globals = page_objects(template, &self.values.store);
            globals.insert("content_for_layout".to_string(), page.content);
            self.add_file(PartKind::Layout, &path, &page.template, globals);
        }
    }

    /// Adds a file that isn't a section, and the sections that it asks for with its tags.
    fn add_file(
        &mut self,
        kind: PartKind,
        path: &str,
        page: &str,
        mut globals: Map<String, Value>,
    ) {
        let asker = self.parts.len();
        self.parts.push(PlacedPart {
            kind,
            written_in: path.to_string(),
            page: Some(page.to_string()),
            asked_by: None,
            render: self.render(without_ending(path), None, &globals),
        });
        globals.remove("content_for_layout");
        for file in sections_asked_for(self.files, path) {
            for (place, part) in self.asked_sections(&file) {
                let asked_by = AskedBy {
                    part: asker,
                    file: file.clone(),
                };
                self.add_section(place, page, part, &globals, Some(asked_by));
            }
        }
    }

    fn add_section(
        &mut self,
        written_in: String,
        page: &str,
        part: Part,
        globals: &Map<String, Value>,
        asked_by: Option<AskedBy>,
    ) {
        let file = part.file.clone().unwrap_or_default();
        self.parts.push(PlacedPart {
            kind: PartKind::Section,
            written_in,
            page: Some(page.to_string()),
            asked_by,
            render: self.render(&file, Some(part), globals),
        });
    }

    /// `file` has no ending.
    pub fn render(
        &self,
        file: &str,
        section: Option<Part>,
        globals: &Map<String, Value>,
    ) -> Render {
        Render {
            name: file.to_string(),
            section,
            globals: globals.clone(),
            variables: Map::new(),
            strict_names: self.strict_names,
        }
    }

    /// The sections behind `{% section %}` or `{% sections %}`. Every page has the same ones,
    /// so each file is read once. A file that isn't there has none, and the engine says
    /// whether a page really asks for it.
    fn asked_sections(&mut self, file: &str) -> Vec<(String, Part)> {
        if let Some(sections) = self.asked_files.get(file) {
            return sections.clone();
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
            let place = format!("{file} (static)");
            section
                .into_iter()
                .map(|part| (place.clone(), part))
                .collect()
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
        let sections = read.map_or(Vec::new(), |(_, sections)| sections);
        let sections = sections.into_iter();
        sections
            .map(|(name, part)| (format!("{path} ({name})"), part))
            .collect()
    }

    /// Nothing when its schema can't be read, which is a problem already.
    /// <https://shopify.dev/docs/storefronts/themes/architecture/sections#statically-render-a-section>
    fn static_section(&mut self, file: &str) -> Option<Part> {
        let schema = self.schemas.get(file)?;
        let name = file.trim_start_matches("sections/");
        let saved = self.static_sections.as_ref();
        let saved = saved.and_then(|sections| sections.get(name));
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
    fn read_sections(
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

    fn add_problem(&mut self, path: &str, message: &str) {
        self.problems.push(Problem {
            path: Some(path.to_string()),
            ..Problem::new(ProblemCode::BrokenTemplate, message)
        });
    }
}

/// `templates/index` for `templates/index.json`.
pub fn without_ending(path: &str) -> &str {
    path.trim_end_matches(".json").trim_end_matches(".liquid")
}

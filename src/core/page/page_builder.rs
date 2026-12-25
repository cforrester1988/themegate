//! Puts together what `gate render` renders of a theme: the sections of each template and the
//! Liquid templates, each with the data of its page. layouts.rs adds the layouts, and
//! unused_sections.rs the sections that no page has.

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
use crate::core::page::Role;
use crate::core::page::changed_names::names_changed_by;
use crate::core::page::layouts::Layout;
use crate::core::page::layouts::PageInLayout;
use crate::core::page::layouts::USUAL_LAYOUT;
use crate::core::page::markers::rendered_apart;
use crate::core::page::markers::unknown;
use crate::core::page::named_files::always_places;
use crate::core::page::page_objects::page_objects;
use crate::core::page::page_states::PageState;
use crate::core::page::page_states::states_of;
use crate::core::page::part_schemas::PartSchemas;
use crate::core::page::setting_values::SettingValues;
use crate::core::page::template_name::is_plain_text;
use crate::core::page::template_name::page_type_of;
use crate::core::page::template_name::without_ending;
use crate::core::page::used_files::ThemeUses;
use crate::core::page::used_files::Uses;
use crate::core::page::wrapper::read_wrapper;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonValue;

pub struct PageBuilder<'a> {
    pub theme_root: &'a Path,
    /// The text of the theme's Liquid files by path.
    pub files: &'a BTreeMap<String, String>,
    pub uses: &'a ThemeUses,
    pub schemas: &'a PartSchemas,
    pub values: &'a mut SettingValues,
    /// The sections in `settings_data.json`, by the name of their file.
    pub static_sections: Option<JsonValue>,
    pub strict_names: bool,
    /// Also add the pages in other states than the usual one.
    pub states: bool,
    /// Leave out what no state can change.
    pub skips_unchanged: bool,

    pub parts: Vec<PlacedPart>,
    pub left_out: Vec<String>,
    pub problems: Vec<Problem>,
    /// The sections of each file that a layout or template asks for, such as
    /// `sections/footer-group.json`. Each has its name there.
    pub asked_files: BTreeMap<String, Vec<(String, Part)>>,
    /// The pages that need a layout.
    pub with_layout: Vec<PageInLayout>,
}

/// A template in one of its states.
pub struct Page {
    /// Such as `templates/index.json`.
    pub template: String,
    pub state: Option<&'static PageState>,
    /// What its files can read beside the store, such as `product`.
    pub objects: Map<String, Value>,
    /// The variables that are other ones than in the usual state, such as `product`.
    changed: BTreeSet<String>,
}

impl PageBuilder<'_> {
    /// `path` is that of a template. The usual state comes first.
    fn pages_of(&mut self, path: &str) -> Vec<Page> {
        let mut pages = Vec::new();
        for state in states_of(&page_type_of(without_ending(path))) {
            if state.is_some() && !self.states {
                continue;
            }
            if let Some(state) = state.filter(|state| !state.is_true_in(&self.values.store)) {
                let words = state.words;
                let object = format!("{}/{}", state.page_type, state.handle.unwrap_or_default());
                self.left_out.push(format!(
                    "{path} {words}, because the theme's own data makes `{object}` another one"
                ));
                continue;
            }
            pages.push(self.page_in(path, state));
        }
        pages
    }

    /// `path` is that of a template.
    pub fn page_in(&self, path: &str, state: Option<&'static PageState>) -> Page {
        let (template, store) = (without_ending(path), &self.values.store);
        let changed = state.map(|state| names_changed_by(template, state, store));
        Page {
            template: path.to_string(),
            state,
            objects: page_objects(template, state, store),
            changed: changed.unwrap_or_default(),
        }
    }

    /// Adds the sections of a JSON template.
    pub fn add_json_template(&mut self, path: &str) {
        let Some((template, sections)) =
            self.read_sections(path, "template--1__", |_| json!("template"))
        else {
            return;
        };
        let pages = self.pages_of(path);
        for page in &pages {
            for (name, part) in &sections {
                if !self.can_change(&self.uses.of_part(part), page) {
                    continue;
                }
                self.add_section((path, name), page, part.clone(), None);
            }
        }
        let content = match template.get("wrapper") {
            None => rendered_apart(path, "", ""),
            Some(wrapper) => match wrapper.as_text().and_then(read_wrapper) {
                Some((start, end)) => rendered_apart(path, &start, &end),
                None => unknown("a `wrapper` in another form than Shopify describes"),
            },
        };
        let layout = match template.get("layout").map(|layout| &layout.content) {
            None => Layout::File(USUAL_LAYOUT.to_string()),
            Some(JsonContent::Text(name)) => Layout::named(name),
            Some(JsonContent::Boolean(false)) => Layout::None,
            Some(_) => Layout::Unknown,
        };
        match layout {
            Layout::File(layout) => {
                for page in &pages {
                    self.with_layout.push(PageInLayout {
                        template: path.to_string(),
                        state: page.state,
                        layout: layout.clone(),
                        chosen_by: None,
                        is_new: false,
                        content: content.clone(),
                    });
                }
            }
            Layout::None => {}
            Layout::Unknown => {
                let reason = format!("the layout of {path}, which isn't a name");
                self.left_out.push(reason);
            }
        }
    }

    /// Adds a Liquid template and the sections that it places. When it has a tag for its layout,
    /// all layouts are added that it may get, and the engine says which one it did choose.
    pub fn add_liquid_template(&mut self, path: &str) {
        for page in self.pages_of(path) {
            self.add_page_of_liquid_template(path, page);
        }
    }

    fn add_page_of_liquid_template(&mut self, path: &str, page: Page) {
        let state = page.state;
        let place = self.add_file(PartKind::Template, path, page, None, false);
        // `robots.txt` isn't a page.
        if is_plain_text(without_ending(path)) {
            return;
        }
        let template = &self.parts[place];
        let tags = &template.layout_tags;
        let chosen_by = (!tags.is_empty()).then_some(place);
        // When the template is the same in this state, so is its choice.
        let is_new = chosen_by.is_some() && template.state.is_some();
        let of_tags = tags.iter().filter_map(|tag| match Layout::of_tag(tag) {
            Layout::File(layout) => Some(layout),
            Layout::None | Layout::Unknown => None,
        });
        let mut layouts: BTreeSet<String> = of_tags.collect();
        layouts.insert(USUAL_LAYOUT.to_string());
        for layout in layouts {
            self.with_layout.push(PageInLayout {
                template: path.to_string(),
                state,
                layout,
                chosen_by,
                is_new,
                content: rendered_apart(path, "", ""),
            });
        }
    }

    /// Adds a file that isn't a section, and the sections that it asks for with its tags. In
    /// another state than the usual one, that's only what the state can change, unless the file
    /// `is_new` on the page. Gives back the place of the file, which can be the usual one.
    pub fn add_file(
        &mut self,
        kind: PartKind,
        path: &str,
        mut page: Page,
        asked_by: Option<AskedBy>,
        is_new: bool,
    ) -> usize {
        let uses = self.uses.of_all([path.to_string()]);
        let is_rendered = is_new || self.can_change(&uses, &page);
        let usual = self.usual_place_of(path, &page);
        let asker = usual.filter(|_| !is_rendered).unwrap_or(self.parts.len());
        if asker == self.parts.len() {
            self.parts.push(PlacedPart {
                kind,
                file: path.to_string(),
                name: None,
                page: Some(page.template.clone()),
                state: page.state,
                asked_by,
                layout_tags: uses.layout_tags,
                role: Role::Wanted,
                render: self.render(without_ending(path), None, &page.objects),
            });
        }
        page.objects.remove("content_for_layout");
        let text = self.files.get(path).map_or("", String::as_str);
        for file in uses.sections {
            // Behind a condition, a section can be on the page in this state alone.
            let may_be_new = is_new || (is_rendered && !always_places(text, &file));
            for (name, part) in self.asked_sections(&file) {
                if !may_be_new && !self.can_change(&self.uses.of_part(&part), &page) {
                    continue;
                }
                let asked_by = AskedBy {
                    part: asker,
                    file: file.clone(),
                };
                self.add_section((&file, &name), &page, part, Some(asked_by));
            }
        }
        asker
    }

    /// Whether something with these uses may be another one in this state than usual.
    fn can_change(&self, uses: &Uses, page: &Page) -> bool {
        page.state.is_none() || !self.skips_unchanged || !uses.names.is_disjoint(&page.changed)
    }

    /// Where the layout or template is in the list for the usual state of the page.
    fn usual_place_of(&self, path: &str, page: &Page) -> Option<usize> {
        page.state?;
        self.parts.iter().position(|part| {
            let is_file = part.name.is_none() && part.file == path;
            is_file && part.state.is_none() && part.page.as_ref() == Some(&page.template)
        })
    }

    /// `place` is the file that has the section, and its name there.
    fn add_section(
        &mut self,
        place: (&str, &str),
        page: &Page,
        part: Part,
        asked_by: Option<AskedBy>,
    ) {
        let file = part.file.clone().unwrap_or_default();
        self.parts.push(PlacedPart {
            kind: PartKind::Section,
            file: place.0.to_string(),
            name: Some(place.1.to_string()),
            page: Some(page.template.clone()),
            state: page.state,
            asked_by,
            layout_tags: Vec::new(),
            role: Role::Wanted,
            render: self.render(&file, Some(part), &page.objects),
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

    pub fn add_problem(&mut self, path: &str, message: &str) {
        self.problems.push(Problem {
            path: Some(path.to_string()),
            ..Problem::new(ProblemCode::BrokenTemplate, message)
        });
    }
}

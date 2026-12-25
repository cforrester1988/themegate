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
use crate::core::page::layouts::Layout;
use crate::core::page::layouts::PageInLayout;
use crate::core::page::layouts::USUAL_LAYOUT;
use crate::core::page::markers::rendered_apart;
use crate::core::page::markers::unknown;
use crate::core::page::page_objects::page_objects;
use crate::core::page::page_states::PageState;
use crate::core::page::page_states::states_of;
use crate::core::page::part_schemas::PartSchemas;
use crate::core::page::setting_values::SettingValues;
use crate::core::page::template_name::is_plain_text;
use crate::core::page::template_name::page_type_of;
use crate::core::page::template_name::without_ending;
use crate::core::page::used_files::ThemeUses;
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
}

impl PageBuilder<'_> {
    /// `path` is that of a template. The usual state comes first.
    fn pages_of(&self, path: &str) -> Vec<Page> {
        let template = without_ending(path);
        let states = states_of(&page_type_of(template)).into_iter();
        let states = states.filter(|state| state.is_none() || self.states);
        let pages = states.map(|state| Page {
            template: path.to_string(),
            state,
            objects: page_objects(template, state, &self.values.store),
        });
        pages.collect()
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
                if !self.can_change(part, page.state) {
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
                for state in states_for_layout(&pages) {
                    self.with_layout.push(PageInLayout {
                        template: path.to_string(),
                        state,
                        layout: layout.clone(),
                        chosen_by: None,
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
        let place = self.parts.len();
        let state = page.state;
        self.add_file(PartKind::Template, path, page, None);
        // `robots.txt` isn't a page.
        if is_plain_text(without_ending(path)) || state.is_some_and(|state| !state.is_for_layout())
        {
            return;
        }
        let tags = &self.parts[place].layout_tags;
        let chosen_by = (!tags.is_empty()).then_some(place);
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
                content: rendered_apart(path, "", ""),
            });
        }
    }

    /// Adds a file that isn't a section, and the sections that it asks for with its tags.
    pub fn add_file(
        &mut self,
        kind: PartKind,
        path: &str,
        mut page: Page,
        asked_by: Option<AskedBy>,
    ) {
        let asker = self.parts.len();
        let uses = self.uses.of_all([path.to_string()]);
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
        page.objects.remove("content_for_layout");
        for file in uses.sections {
            for (name, part) in self.asked_sections(&file) {
                if !self.can_change(&part, page.state) {
                    continue;
                }
                let asked_by = AskedBy {
                    part: asker,
                    file: file.clone(),
                };
                self.add_section((&file, &name), &page, part, Some(asked_by));
            }
        }
    }

    /// Whether a section may be another one in this state than usual.
    fn can_change(&self, part: &Part, state: Option<&PageState>) -> bool {
        state.is_none_or(|state| self.uses.of_part(part).objects.contains(state.page_type))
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

/// The states of these pages in which their layout is rendered too.
fn states_for_layout(pages: &[Page]) -> impl Iterator<Item = Option<&'static PageState>> {
    let states = pages.iter().map(|page| page.state);
    states.filter(|state| state.is_none_or(PageState::is_for_layout))
}

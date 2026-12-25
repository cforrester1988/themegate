//! Chooses the layouts to render, and for which pages. A layout is rendered once for each kind
//! of page, because a header often reads which page it's on.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::core::page::AskedBy;
use crate::core::page::PartKind;
use crate::core::page::liquid_tags::name_in_quotes;
use crate::core::page::page_builder::Page;
use crate::core::page::page_builder::PageBuilder;
use crate::core::page::page_objects::page_objects;
use crate::core::page::page_states::PageState;
use crate::core::page::suffix_use::SuffixUse;
use crate::core::page::template_name::name_of;
use crate::core::page::template_name::page_type_of;
use crate::core::page::template_name::without_ending;

/// The one that a template has when it doesn't choose another.
pub const USUAL_LAYOUT: &str = "layout/theme.liquid";

/// Which layout a template has around it.
#[derive(Debug, PartialEq)]
pub enum Layout {
    /// Such as `layout/theme.liquid`.
    File(String),
    None,
    /// gate can't tell.
    Unknown,
}

impl Layout {
    pub fn named(name: &str) -> Layout {
        Layout::File(format!("layout/{name}.liquid"))
    }

    /// `markup` is what follows the name in `{% layout 'password' %}`:
    /// <https://shopify.dev/docs/api/liquid/tags/layout>
    pub fn of_tag(markup: &str) -> Layout {
        match name_in_quotes(markup) {
            Some((name, "")) => Layout::named(name),
            _ if markup == "none" => Layout::None,
            _ => Layout::Unknown,
        }
    }
}

/// A layout with one template inside.
pub struct PageInLayout {
    /// Such as `templates/index.json`.
    pub template: String,
    pub state: Option<&'static PageState>,
    pub layout: String,
    /// The place of the Liquid template that may choose this layout, if it has a tag for that.
    pub chosen_by: Option<usize>,
    /// The value of `content_for_layout`.
    pub content: Value,
}

impl PageBuilder<'_> {
    pub fn add_layouts(&mut self) {
        let mut pages = std::mem::take(&mut self.with_layout);
        // `page.json` stands for the pages better than `page.contact.json`.
        pages.sort_by_key(|page| name_of(without_ending(&page.template)).suffix.is_some());
        let mut done = BTreeSet::new();
        for page in pages {
            let template = without_ending(&page.template).to_string();
            // Every other template with this layout and kind has the same page around it.
            let suffix = name_of(&template).suffix;
            let suffix_use = match suffix {
                Some(_) => self.suffix_use(&page.layout),
                None => SuffixUse::None,
            };
            let suffix = suffix.filter(|_| suffix_use == SuffixUse::Reads);
            let key = (
                page.layout.clone(),
                page_type_of(&template),
                suffix.map(str::to_string),
                page.state.map(|state| state.words),
                page.chosen_by,
            );
            if done.insert(key) {
                self.add_layout(page, &template);
            } else if suffix_use == SuffixUse::Slightly && page.state.is_none() {
                let layout = &page.layout;
                let reason = format!("{layout} for a template with a suffix, where it may differ");
                self.left_out.push(reason);
            }
        }
    }

    fn add_layout(&mut self, page: PageInLayout, template: &str) {
        if !self.files.contains_key(&page.layout) {
            // One that a tag may choose is only missing when the tag runs. For another state of the
            // page, the problem is there already.
            if page.chosen_by.is_none() && page.state.is_none() {
                let reason = format!("{} needs {}, which isn't there", page.template, page.layout);
                self.add_problem(&page.template, &reason);
            }
            return;
        }
        let mut objects = page_objects(template, page.state, &self.values.store);
        objects.insert("content_for_layout".to_string(), page.content);
        let asked_by = page.chosen_by.map(|part| AskedBy {
            part,
            file: page.layout.clone(),
        });
        let in_state = Page {
            template: page.template,
            state: page.state,
            objects,
        };
        self.add_file(PartKind::Layout, &page.layout, in_state, asked_by);
    }

    /// Whether the layout, or a section that it places, can be another one for `product.gift`
    /// than for `product`.
    fn suffix_use(&mut self, layout: &str) -> SuffixUse {
        let uses = self.uses.of_all([layout.to_string()]);
        let mut suffix = uses.suffix;
        for section in &uses.sections {
            for (_, part) in self.asked_sections(section) {
                suffix = suffix.max(self.uses.of_part(&part).suffix);
            }
        }
        suffix
    }
}

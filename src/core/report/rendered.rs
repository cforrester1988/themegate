//! What `gate render` did, so that nobody takes a clean run for more than it is.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rendered {
    /// Such as `en`, with the one first that was rendered in all states.
    pub languages: Vec<String>,
    /// Those of the pages that were rendered, JSON and Liquid.
    pub templates: usize,
    pub layouts: usize,
    /// Those of the templates and of the layouts.
    pub sections: usize,
    /// Those that no page has.
    pub unused_sections: usize,
    /// How many output tags such as `{{ title }}` ran. One in a loop counts on each turn.
    pub outputs: usize,
    /// Those of them with a value that is the same on Shopify, as far as gate can tell.
    pub known_outputs: usize,
    /// Why values were unknown, with the number of places in the theme.
    pub unknown: BTreeMap<String, usize>,
    /// The conditions and loops where an unknown value decided what ran.
    pub undecided: usize,
    /// The objects that settings pick and only the real store has.
    pub stand_ins: usize,
    /// What wasn't rendered, with how often it's there.
    pub left_out: BTreeMap<String, usize>,
    /// The files that the user named and that nothing rendered uses.
    pub not_used: Vec<String>,
    /// The Liquid files that no render came to, such as a snippet behind a condition that isn't
    /// met. When the user named files, only those of them, and also a section group that
    /// isn't on any page. None is in `not_used` too.
    pub not_run: Vec<String>,
    /// Whether the user named files.
    pub has_named_files: bool,
}

impl Rendered {
    /// The causes with the most places first.
    pub fn most_frequent_causes(&self) -> Vec<(&str, usize)> {
        let causes = self.unknown.iter();
        let mut causes: Vec<(&str, usize)> = causes
            .map(|(cause, places)| (cause.as_str(), *places))
            .collect();
        causes.sort_by_key(|(cause, places)| (usize::MAX - places, *cause));
        causes
    }
}

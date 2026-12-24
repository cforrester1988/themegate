//! Counts what a run rendered and what it couldn't know, for the end of the report.

use std::collections::BTreeSet;

use crate::core::engine::LiquidError;
use crate::core::engine::Rendered;
use crate::core::page::PartKind;
use crate::core::page::PlacedPart;
use crate::core::page::ThemePages;
use crate::core::report::rendered;
use crate::render::asked::Asked;

/// A header is on every page and a snippet in many sections, and each counts once.
#[derive(Default)]
pub struct Summary {
    known_outputs: usize,
    outputs: usize,
    templates: BTreeSet<String>,
    layouts: BTreeSet<String>,
    sections: BTreeSet<String>,
    unused_sections: usize,
    /// The cause, the file and the line.
    unknown: BTreeSet<(String, String, Option<usize>)>,
    undecided: BTreeSet<(String, Option<usize>)>,
}

impl Summary {
    pub fn add(&mut self, part: &PlacedPart, rendered: &Rendered) {
        self.known_outputs += rendered.outputs.known;
        self.outputs += rendered.outputs.known + rendered.outputs.unknown;
        self.templates.extend(part.page.clone());
        let written_in = part.written_in.clone();
        match part.kind {
            PartKind::Layout => {
                self.layouts.insert(written_in);
            }
            PartKind::Section => {
                self.sections.insert(written_in);
            }
            PartKind::UnusedSection => self.unused_sections += 1,
            PartKind::Template => {}
        }
        for value in &rendered.unknown_values {
            let place = (value.cause.clone(), value.name.clone(), value.line);
            self.unknown.insert(place);
        }
        for place in &rendered.undecided_places {
            self.undecided.insert((place.name.clone(), place.line));
        }
    }

    /// An error in a section that may not be on the page.
    pub fn add_doubtful(&mut self, error: LiquidError) {
        let cause = "an error in a section that an unknown value put on the page";
        self.unknown
            .insert((cause.to_string(), error.name, error.line));
    }

    pub fn for_report(self, pages: &ThemePages, asked: &[Asked]) -> rendered::Rendered {
        let mut summary = rendered::Rendered {
            templates: self.templates.len(),
            layouts: self.layouts.len(),
            sections: self.sections.len(),
            unused_sections: self.unused_sections,
            outputs: self.outputs,
            known_outputs: self.known_outputs,
            undecided: self.undecided.len(),
            stand_ins: pages.stand_ins,
            ..rendered::Rendered::default()
        };
        for (cause, ..) in self.unknown {
            *summary.unknown.entry(cause).or_default() += 1;
        }
        for reason in &pages.left_out {
            *summary.left_out.entry(reason.clone()).or_default() += 1;
        }
        for place in never_asked_for(pages, asked) {
            let reason = format!("{place}, which no page asks for with these settings");
            summary.left_out.insert(reason, 1);
        }
        summary
    }
}

/// The sections that a layout or template places only behind a condition that is never true.
fn never_asked_for<'a>(pages: &'a ThemePages, asked: &[Asked]) -> BTreeSet<&'a str> {
    let with = |wanted: fn(Asked) -> bool| -> BTreeSet<&'a str> {
        let parts = pages.parts.iter().zip(asked);
        let parts = parts.filter(|(_, asked)| wanted(**asked));
        parts.map(|(part, _)| part.written_in.as_str()).collect()
    };
    let on_a_page = with(|asked| asked != Asked::No);
    let not_on_a_page = with(|asked| asked == Asked::No);
    not_on_a_page.difference(&on_a_page).copied().collect()
}

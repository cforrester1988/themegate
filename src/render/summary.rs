//! Counts what a run rendered and what it couldn't know, for the end of the report.

use std::collections::BTreeSet;

use crate::core::engine::LiquidError;
use crate::core::engine::Rendered;
use crate::core::page::PartKind;
use crate::core::page::PlacedPart;
use crate::core::page::ThemePages;
use crate::core::report::rendered;
use crate::render::asked::Asked;
use crate::render::asked::never_asked_for;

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
    left_out: Vec<String>,
    /// The Liquid files, and the JSON files with the sections that were rendered.
    begun_files: BTreeSet<String>,
}

impl Summary {
    pub fn add(&mut self, part: &PlacedPart, rendered: &Rendered) {
        self.known_outputs += rendered.outputs.known;
        self.outputs += rendered.outputs.known + rendered.outputs.unknown;
        self.templates.extend(part.page.clone());
        let written_in = part.written_in();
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
        let begun = rendered.begun_files.iter();
        self.add_begun_files(part, begun.map(|name| format!("{name}.liquid")));
        for value in &rendered.unknown_values {
            let place = (value.cause.clone(), value.name.clone(), value.line);
            self.unknown.insert(place);
        }
        for place in &rendered.undecided_places {
            self.undecided.insert((place.name.clone(), place.line));
        }
    }

    /// `files` are paths from the theme's root.
    pub fn add_begun_files(&mut self, part: &PlacedPart, files: impl IntoIterator<Item = String>) {
        self.begun_files.insert(part.file.clone());
        self.begun_files.extend(files);
    }

    /// An error in a section that may not be on the page.
    pub fn add_doubtful(&mut self, error: LiquidError) {
        let cause = "an error in a section that an unknown value put on the page";
        self.unknown
            .insert((cause.to_string(), error.name, error.line));
    }

    pub fn leave_out(&mut self, reason: String) {
        self.left_out.push(reason);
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
        for reason in pages.left_out.iter().chain(&self.left_out) {
            *summary.left_out.entry(reason.clone()).or_default() += 1;
        }
        for place in never_asked_for(pages, asked) {
            let reason = format!("{place}, which isn't on any page that gate rendered");
            summary.left_out.insert(reason, 1);
        }
        let liquid_files = pages.shared.files.keys();
        let files = liquid_files.chain(pages.parts.iter().map(|part| &part.file));
        let files: BTreeSet<String> = files.cloned().collect();
        summary.not_run = files.difference(&self.begun_files).cloned().collect();
        summary
    }
}

//! Takes a report from one program to another without losing anything. The JSON for users
//! leaves out what only gate needs, such as the lines of code.

use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::core::report::Place;
use crate::core::report::Report;
use crate::core::report::code::Code;

#[derive(Serialize, Deserialize)]
pub struct SentReport {
    report: Report,
    /// Each text once, because a file can have thousands of findings.
    file_texts: Vec<String>,
    /// One for each place, in the order of `places_in`.
    codes: Vec<SentCode>,
}

#[derive(Serialize, Deserialize)]
struct SentCode {
    /// Which of the texts.
    file_text: usize,
    start: usize,
    end: usize,
}

impl SentReport {
    pub fn new(mut report: Report) -> SentReport {
        let mut file_texts: Vec<Rc<str>> = Vec::new();
        let mut codes = Vec::new();
        for place in places_in(&mut report) {
            let code = &place.code;
            // Findings are sorted by file, so the text is most often the last one.
            let known = file_texts
                .iter()
                .rposition(|text| Rc::ptr_eq(text, &code.file_text));
            let file_text = known.unwrap_or_else(|| {
                file_texts.push(Rc::clone(&code.file_text));
                file_texts.len() - 1
            });
            codes.push(SentCode {
                file_text,
                start: code.start,
                end: code.end,
            });
        }
        SentReport {
            report,
            file_texts: file_texts.iter().map(|text| text.to_string()).collect(),
            codes,
        }
    }

    pub fn into_report(self) -> Report {
        let file_texts = self.file_texts.into_iter().map(Rc::from);
        let file_texts: Vec<Rc<str>> = file_texts.collect();
        let mut report = self.report;
        for (place, sent) in places_in(&mut report).into_iter().zip(self.codes) {
            if let Some(text) = file_texts.get(sent.file_text) {
                place.code = Code::new(text, sent.start, sent.end);
            }
        }
        report
    }
}

/// Every place in the report that has code.
fn places_in(report: &mut Report) -> Vec<&mut Place> {
    let findings = report.findings.iter_mut();
    let mut places: Vec<&mut Place> = findings.map(|finding| &mut finding.place).collect();
    places.extend(report.accepted.iter_mut().map(|finding| &mut finding.place));
    for coverage in &mut report.coverage {
        places.extend(&mut coverage.unread_code);
    }
    places
}

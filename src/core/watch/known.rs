//! Tells which findings are new and which are fixed, by a list of known ones that is kept from
//! run to run.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::core::report::Finding;
use crate::core::report::Report;
use crate::core::report::Source;
use crate::core::report::fingerprint::Fingerprint;
use crate::core::report::problem::ProblemCode;

pub struct Known {
    /// Those that are there, or that a run may only have missed.
    findings: Vec<Finding>,
    /// Those that went away while something else kept a run from seeing everything. They're
    /// called fixed once a run has seen everything and they still aren't there.
    gone: Vec<Finding>,
    /// The files that changed and that no run has read since.
    changed: BTreeSet<String>,
}

pub struct Difference {
    pub new: Vec<Finding>,
    /// Nothing when it isn't known.
    pub fixed: Option<Vec<Finding>>,
}

impl Known {
    pub fn new(findings: &[Finding]) -> Known {
        Known {
            findings: findings.to_vec(),
            gone: Vec::new(),
            changed: BTreeSet::new(),
        }
    }

    /// Compares a run with the ones before, and remembers it. `broken_files` can't be parsed,
    /// and `changed` are the files since the last result.
    pub fn compare(
        &mut self,
        report: &Report,
        broken_files: &[String],
        changed: &[String],
    ) -> Difference {
        self.changed.extend(changed.iter().cloned());
        if has_problem(report, ProblemCode::BadBaseline) {
            // All the accepted findings are listed, and nothing tells which these are.
            return Difference {
                new: Vec::new(),
                fixed: None,
            };
        }
        let new = those_not_in(&self.findings, &report.findings);
        let saw_everything = report.is_finished() && broken_files.is_empty();
        let fixed = if saw_everything {
            Some(self.replace(report))
        } else {
            self.update(report, broken_files, &new);
            None
        };
        Difference { new, fixed }
    }

    /// Gives the fixed ones. One that is accepted now is still there, so it isn't fixed.
    fn replace(&mut self, report: &Report) -> Vec<Finding> {
        let before = [self.findings.clone(), self.gone.clone()].concat();
        let still_there = [report.findings.clone(), report.accepted.clone()].concat();
        *self = Known::new(&report.findings);
        those_not_in(&still_there, &before)
    }

    /// After a run that can have missed some of the known ones. Without a reason to think that
    /// one went away, it stays in the list, or it would come back as a new one later.
    fn update(&mut self, report: &Report, broken_files: &[String], new: &[Finding]) {
        let still_there = [report.findings.clone(), report.accepted.clone()].concat();
        let mut went_away = those_not_in(&still_there, &self.findings);
        went_away.retain(|finding| {
            let path = &finding.place.path;
            self.changed.contains(path)
                && !broken_files.contains(path)
                && was_looked_for(finding, report)
        });

        let to_take_out = [went_away.clone(), report.accepted.clone()].concat();
        self.findings = those_not_in(&to_take_out, &self.findings);
        self.findings.extend(new.iter().cloned());
        self.gone = those_not_in(&still_there, &self.gone);
        self.gone.extend(went_away);

        if every_check_ran(report) {
            self.changed
                .retain(|file| !report.files.contains(file) || broken_files.contains(file));
        }
    }
}

/// Whether the run read the file and ran the check that found this before.
fn was_looked_for(finding: &Finding, report: &Report) -> bool {
    let check_ran = match finding.source {
        Source::Gate => {
            let mut checks_that_ran = report.coverage.iter();
            checks_that_ran.any(|coverage| coverage.check == finding.check)
        }
        // Without the list, everything that Shopify's rules found is left out.
        Source::Shopify => !has_problem(report, ProblemCode::NoObjectList),
    };
    check_ran && report.files.contains(&finding.place.path)
}

/// A schema that can't be read is the one problem that stops no check.
fn every_check_ran(report: &Report) -> bool {
    let mut problems = report.problems.iter();
    problems.all(|problem| problem.code == ProblemCode::UnreadableSchema)
}

fn has_problem(report: &Report, code: ProblemCode) -> bool {
    report.problems.iter().any(|problem| problem.code == code)
}

/// When some of a kind are in the list, but fewer than there are, it's the last ones that count
/// as missing. Nothing tells which they really are.
fn those_not_in(list: &[Finding], findings: &[Finding]) -> Vec<Finding> {
    let mut left: BTreeMap<Fingerprint, usize> = BTreeMap::new();
    for finding in list {
        *left.entry(Fingerprint::of(finding)).or_default() += 1;
    }
    let mut missing = Vec::new();
    for finding in findings {
        match left.get_mut(&Fingerprint::of(finding)) {
            Some(count) if *count > 0 => *count -= 1,
            _ => missing.push(finding.clone()),
        }
    }
    missing
}

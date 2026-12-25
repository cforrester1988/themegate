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
    /// Those of the last run.
    there: Vec<Finding>,
    /// Those that the last run may only have missed.
    hidden: Vec<Finding>,
    /// Those that went away while something kept a run from seeing everything. They're called
    /// fixed once a run has seen everything and they still aren't there.
    gone: Vec<Finding>,
    /// The files that changed and that no run has read since.
    changed: BTreeSet<String>,
    /// What can have hidden findings from the last run.
    hiding: BTreeSet<String>,
    /// Whether that isn't the same any more, so that more can be hidden now.
    hiding_changed: bool,
}

pub struct Difference {
    pub new: Vec<Finding>,
    /// Nothing when it isn't known.
    pub fixed: Option<Vec<Finding>>,
}

impl Known {
    pub fn new(report: &Report, broken_files: &[String]) -> Known {
        Known {
            there: report.findings.clone(),
            hidden: Vec::new(),
            gone: Vec::new(),
            changed: BTreeSet::new(),
            hiding: what_hides_findings(report, broken_files),
            hiding_changed: false,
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
        let hiding = what_hides_findings(report, broken_files);
        let is_the_same =
            hiding == self.hiding && !changed.iter().any(|file| hiding.contains(file));
        self.hiding_changed |= !is_the_same;
        self.hiding = hiding;
        if has_problem(report, ProblemCode::BadBaseline) {
            // All the accepted findings are listed, and nothing tells which these are.
            return Difference {
                new: Vec::new(),
                fixed: None,
            };
        }
        let known = [self.there.clone(), self.hidden.clone()].concat();
        let new = those_not_in(&known, &report.findings);
        let fixed = if report.is_finished() && broken_files.is_empty() {
            let before = [known, self.gone.clone()].concat();
            *self = Known::new(report, broken_files);
            // One that is accepted now is still there, so it isn't fixed.
            Some(those_not_in(&still_there(report), &before))
        } else {
            self.update(report, broken_files, &new);
            None
        };
        Difference { new, fixed }
    }

    /// After a run that can have missed some of the known ones.
    fn update(&mut self, report: &Report, broken_files: &[String], new: &[Finding]) {
        let still_there = still_there(report);
        let missing_now = those_not_in(&still_there, &self.there);
        // What isn't one of the last run's can be one that was hidden.
        let others = those_not_in(&self.there, &still_there);
        let missing_before = those_not_in(&others, &self.hidden);

        let was_changed = |finding: &Finding| {
            let path = &finding.place.path;
            self.changed.contains(path)
                && !broken_files.contains(path)
                && was_looked_for(finding, report)
        };
        let mut gone = those_not_in(new, &self.gone);
        let mut hidden = Vec::new();
        for finding in missing_now {
            // When nothing more is hidden than in the last run, it can't be hidden either.
            if !self.hiding_changed || was_changed(&finding) {
                gone.push(finding);
            } else {
                hidden.push(finding);
            }
        }
        for finding in missing_before {
            if was_changed(&finding) {
                gone.push(finding);
            } else {
                hidden.push(finding);
            }
        }

        self.there = report.findings.clone();
        self.hidden = hidden;
        self.gone = gone;
        self.hiding_changed = false;
        if every_check_ran(report) {
            self.changed
                .retain(|file| !report.files.contains(file) || broken_files.contains(file));
        }
    }
}

/// Also those that the baseline accepts.
fn still_there(report: &Report) -> Vec<Finding> {
    [report.findings.clone(), report.accepted.clone()].concat()
}

/// The files that can't be used, and the other problems by their code. A baseline that can't be
/// used hides nothing.
fn what_hides_findings(report: &Report, broken_files: &[String]) -> BTreeSet<String> {
    let mut hiding: BTreeSet<String> = broken_files.iter().cloned().collect();
    for problem in &report.problems {
        if problem.code != ProblemCode::BadBaseline {
            let code = problem.code.name().to_string();
            hiding.insert(problem.path.clone().unwrap_or(code));
        }
    }
    hiding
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

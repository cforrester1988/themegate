//! The findings that the user has accepted, and how a run leaves them out.

mod file;

use std::collections::BTreeMap;
use std::mem;

use crate::core::report::Finding;
use crate::core::report::Report;
use crate::core::report::fingerprint::Fingerprint;

/// How many findings are accepted for each fingerprint.
#[derive(Default)]
pub struct Baseline {
    accepted: BTreeMap<Fingerprint, usize>,
}

impl Baseline {
    /// Accepts all of them, except those that can hide others.
    pub fn accepting(findings: &[Finding]) -> Baseline {
        Baseline {
            accepted: count_alike(findings),
        }
    }

    /// Moves the accepted findings out of the report and returns them. When there are
    /// more of a kind than were accepted, all of them stay: nothing tells which is new.
    pub fn leave_out_accepted(&self, report: &mut Report) -> Vec<Finding> {
        let found = count_alike(&report.findings);
        let mut left_out = Vec::new();
        for mut finding in mem::take(&mut report.findings) {
            let fingerprint = Fingerprint::of(&finding);
            let accepted = count_of(&self.accepted, &fingerprint);
            if finding.hides_others || accepted == 0 {
                report.findings.push(finding);
            } else if count_of(&found, &fingerprint) > accepted {
                finding.ambiguous = true;
                report.findings.push(finding);
            } else {
                left_out.push(finding);
            }
        }
        report.baselined = left_out.len();
        report.not_found = count_missing(&self.accepted, &found);
        left_out
    }

    /// Accepts what either of the two does.
    pub fn or(mut self, other: &Baseline) -> Baseline {
        for (fingerprint, other_count) in &other.accepted {
            let count = self.accepted.entry(fingerprint.clone()).or_default();
            *count = (*other_count).max(*count);
        }
        self
    }

    /// How many findings it accepts in all.
    pub fn total(&self) -> usize {
        self.accepted.values().sum()
    }

    /// How many of those the other one doesn't accept.
    pub fn count_missing_in(&self, other: &Baseline) -> usize {
        count_missing(&self.accepted, &other.accepted)
    }
}

/// Leaves out the findings that can hide others: the baseline never accepts them.
fn count_alike(findings: &[Finding]) -> BTreeMap<Fingerprint, usize> {
    let mut counts = BTreeMap::new();
    for finding in findings.iter().filter(|finding| !finding.hides_others) {
        *counts.entry(Fingerprint::of(finding)).or_default() += 1;
    }
    counts
}

fn count_of(counts: &BTreeMap<Fingerprint, usize>, fingerprint: &Fingerprint) -> usize {
    counts.get(fingerprint).copied().unwrap_or(0)
}

/// How many of the first ones aren't among the second ones.
fn count_missing(
    first: &BTreeMap<Fingerprint, usize>,
    second: &BTreeMap<Fingerprint, usize>,
) -> usize {
    let mut missing = 0;
    for (fingerprint, count) in first {
        missing += count.saturating_sub(count_of(second, fingerprint));
    }
    missing
}

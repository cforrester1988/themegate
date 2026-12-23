//! The findings that the user has accepted, and how a run leaves them out.

mod file;

use std::collections::BTreeMap;
use std::collections::HashSet;
use std::mem;

use crate::core::report::Finding;
use crate::core::report::Report;
use crate::core::report::fingerprint::Fingerprint;

/// How many findings are accepted for each fingerprint.
#[derive(Debug, Default, PartialEq)]
pub struct Baseline {
    accepted: BTreeMap<Fingerprint, usize>,
}

impl Baseline {
    /// Accepts all of them, except those that can hide others.
    pub fn accepting(findings: &[Finding]) -> Baseline {
        let mut accepted = BTreeMap::new();
        for finding in findings {
            if !finding.hides_others {
                *accepted.entry(Fingerprint::of(finding)).or_default() += 1;
            }
        }
        Baseline { accepted }
    }

    /// Takes the accepted findings out of the report and counts them. When there are
    /// more of a kind than were accepted, all of them stay: nothing tells which is new.
    pub fn leave_out_accepted(&self, report: &mut Report) {
        // Counted in the same way as the accepted ones, so the two can be compared.
        let found = Baseline::accepting(&report.findings);

        let mut new_findings = Vec::new();
        for mut finding in mem::take(&mut report.findings) {
            let fingerprint = Fingerprint::of(&finding);
            let accepted = self.count(&fingerprint);
            if finding.hides_others || accepted == 0 {
                new_findings.push(finding);
            } else if found.count(&fingerprint) > accepted {
                finding.ambiguous = true;
                new_findings.push(finding);
            } else {
                report.baselined += 1;
            }
        }
        report.findings = new_findings;

        let half_seen = half_seen_files(&report.findings);
        for (fingerprint, accepted) in &self.accepted {
            if half_seen.contains(&fingerprint.path) {
                continue;
            }
            report.stale_baseline += accepted.saturating_sub(found.count(fingerprint));
        }
    }

    /// Goes on accepting what `old` does in files that couldn't be looked at in full.
    /// Those findings can come back once the file can be read again.
    pub fn keep_unseen(&mut self, old: &Baseline, findings: &[Finding]) {
        let half_seen = half_seen_files(findings);
        for (fingerprint, old_count) in &old.accepted {
            if half_seen.contains(&fingerprint.path) {
                let count = self.accepted.entry(fingerprint.clone()).or_default();
                *count = (*old_count).max(*count);
            }
        }
    }

    /// How many findings it accepts in all.
    pub fn total(&self) -> usize {
        self.accepted.values().sum()
    }

    fn count(&self, fingerprint: &Fingerprint) -> usize {
        self.accepted.get(fingerprint).copied().unwrap_or(0)
    }
}

/// The files with a finding that can hide others.
fn half_seen_files(findings: &[Finding]) -> HashSet<String> {
    let hiding = findings.iter().filter(|finding| finding.hides_others);
    hiding.map(|finding| finding.place.path.clone()).collect()
}

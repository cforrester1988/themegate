//! Tells which findings are new and which are fixed, by a list of known ones that is kept from
//! run to run.

use std::collections::BTreeMap;

use crate::core::report::Finding;
use crate::core::report::fingerprint::Fingerprint;

/// The findings of the last run that saw everything, and what later ones found besides.
pub struct Known {
    findings: Vec<Finding>,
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
        }
    }

    /// A run that didn't see everything can have missed any of the known ones. They stay in the
    /// list, or they'd come back as new ones later.
    pub fn compare(&mut self, found: &[Finding], saw_everything: bool) -> Difference {
        let new = those_not_in(&self.findings, found);
        if !saw_everything {
            self.findings.extend(new.iter().cloned());
            return Difference { new, fixed: None };
        }
        let fixed = those_not_in(found, &self.findings);
        self.findings = found.to_vec();
        Difference {
            new,
            fixed: Some(fixed),
        }
    }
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

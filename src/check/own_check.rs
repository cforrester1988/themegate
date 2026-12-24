//! What a check of our own consists of. Each one is a file beside this one, with
//! a plain function that looks at the model and says what it saw.

use crate::core::model::theme::ThemeModel;
use crate::core::report::Place;
use crate::core::report::Severity;
use crate::core::shopify::config::CheckSettings;

#[derive(Clone, Copy)]
pub struct OwnCheck {
    /// Also its name in `.theme-check.yml` and in the comments that silence it.
    pub name: &'static str,
    /// Unless the config says otherwise.
    pub severity: Severity,
    /// Whether it runs when the config doesn't say `enabled` for it.
    pub is_on_by_default: bool,
    /// Whether it needs `types` in the model, which take time to work out. The definitions
    /// of metafields and metaobjects are read for them.
    pub uses_types: bool,
    /// What it looks at, in the plural, for the summary.
    pub looks_at: &'static str,
    /// Returns every place it looked at. Ignored files, silencing comments and
    /// counting are dealt with in `runner.rs`.
    pub run: fn(&ThemeModel, &CheckSettings) -> Vec<Looked>,
}

/// One place that a check looked at.
pub struct Looked {
    pub place: Place,
    pub verdict: Verdict,
}

pub enum Verdict {
    Fine,
    Mistake {
        message: String,
        hint: Option<String>,
    },
    /// It couldn't be decided, for this reason.
    Unchecked(&'static str),
}

//! Runs our own checks as the config sets them up, and leaves out what's
//! ignored or silenced.

use std::collections::BTreeMap;
use std::path::Path;

use crate::check::own_check::Looked;
use crate::check::own_check::OwnCheck;
use crate::check::own_check::Verdict;
use crate::check::undefined_setting;
use crate::core::crash::catch_crash;
use crate::core::error::Error;
use crate::core::model::theme::BrokenSchema;
use crate::core::model::theme::ThemeModel;
use crate::core::model::theme::read_theme;
use crate::core::report::Coverage;
use crate::core::report::Finding;
use crate::core::shopify::config::CheckSettings;
use crate::core::shopify::config::ThemeConfig;

/// Every check of our own. A new one also goes in the list in `scripts/parity.py`.
const OWN_CHECKS: [OwnCheck; 1] = [undefined_setting::CHECK];

/// What our checks found together.
#[derive(Default)]
pub struct OwnResults {
    pub findings: Vec<Finding>,
    pub coverage: Vec<Coverage>,
    /// Why some of the checking couldn't be done.
    pub problems: Vec<String>,
}

/// An error means that the config can't be used.
pub fn run(theme_root: &Path, config: &ThemeConfig) -> Result<OwnResults, Error> {
    let checks = enabled_checks(&OWN_CHECKS, config)?;
    if checks.is_empty() {
        return Ok(OwnResults::default());
    }
    let problem = match catch_crash(|| read_theme(theme_root)) {
        Ok(Ok(theme)) => return Ok(run_on(&theme, &checks)),
        Ok(Err(error)) => format!("gate's own checks didn't run: {error}"),
        Err(message) => format!("gate crashed while reading the theme. Its message: {message}"),
    };
    Ok(OwnResults {
        problems: vec![problem],
        ..OwnResults::default()
    })
}

fn enabled_checks(
    checks: &[OwnCheck],
    config: &ThemeConfig,
) -> Result<Vec<(OwnCheck, CheckSettings)>, Error> {
    let mut enabled = Vec::new();
    for check in checks {
        let settings = config.check_settings(check.name)?;
        if settings.enabled {
            enabled.push((*check, settings));
        }
    }
    Ok(enabled)
}

fn run_on(theme: &ThemeModel, checks: &[(OwnCheck, CheckSettings)]) -> OwnResults {
    let mut results = OwnResults::default();
    for (check, settings) in checks {
        match catch_crash(|| (check.run)(theme)) {
            Ok(looked) => results.add(check, settings, looked, theme),
            Err(message) => results.problems.push(format!(
                "The check {} crashed. Its message: {message}",
                check.name
            )),
        }
    }
    results
}

impl OwnResults {
    fn add(
        &mut self,
        check: &OwnCheck,
        settings: &CheckSettings,
        looked: Vec<Looked>,
        theme: &ThemeModel,
    ) {
        let mut checked = 0;
        let mut unchecked = BTreeMap::new();
        for Looked { place, verdict } in looked {
            if settings.ignored.contains(&place.path) {
                continue;
            }
            match verdict {
                Verdict::Fine => checked += 1,
                Verdict::Unchecked(reason) => {
                    *unchecked.entry(reason.to_string()).or_default() += 1;
                }
                Verdict::Mistake { message, hint } => {
                    checked += 1;
                    if !theme.is_silenced(check.name, &place) {
                        self.findings.push(Finding {
                            check: check.name.to_string(),
                            severity: settings.severity.unwrap_or(check.severity),
                            message,
                            hint,
                            place,
                        });
                    }
                }
            }
        }
        self.coverage.push(Coverage {
            check: check.name.to_string(),
            looks_at: check.looks_at.to_string(),
            checked,
            unchecked,
            unnoticed_code: theme.unnoticed_code.clone(),
        });

        for schema in &theme.broken_schemas {
            let is_needed = !schema.is_for_one_file || !settings.ignored.contains(&schema.path);
            let problem = describe(schema);
            if is_needed && !self.problems.contains(&problem) {
                self.problems.push(problem);
            }
        }
    }
}

fn describe(schema: &BrokenSchema) -> String {
    let BrokenSchema { path, reason, .. } = schema;
    format!("The settings in {path} can't be read, so what uses them wasn't checked: {reason}")
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::Value;

    use super::OwnCheck;
    use super::enabled_checks;
    use super::run_on;
    use crate::check::undefined_setting;
    use crate::core::model::theme::theme_of;
    use crate::core::shopify::config::ThemeConfig;

    #[test]
    fn a_check_that_crashes_is_a_problem_and_the_others_go_on() {
        let crashing = OwnCheck {
            name: "Crashing",
            run: |_| panic!("forced"),
            ..undefined_setting::CHECK
        };
        let theme = theme_of(&[
            ("config/settings_schema.json", "[]"),
            ("layout/theme.liquid", "{{ settings.missing }}"),
        ]);
        let config = ThemeConfig {
            file: Value::Null,
            ignore: Vec::new(),
            theme_root: PathBuf::from("/theme"),
        };

        let checks = [crashing, undefined_setting::CHECK];
        let results = run_on(&theme, &enabled_checks(&checks, &config).unwrap());

        assert_eq!(
            results.problems,
            ["The check Crashing crashed. Its message: forced"]
        );
        assert_eq!(results.findings.len(), 1);
    }
}

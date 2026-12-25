//! Runs our own checks as the config sets them up, and leaves out what's
//! ignored or silenced.

use std::collections::BTreeMap;
use std::collections::HashSet;
use std::path::Path;

use crate::check::metafield_value;
use crate::check::own_check::Looked;
use crate::check::own_check::OwnCheck;
use crate::check::own_check::Verdict;
use crate::check::undefined_metafield;
use crate::check::undefined_metaobject;
use crate::check::undefined_setting;
use crate::check::unknown_object_property;
use crate::check::unknown_property;
use crate::core::crash::catch_crash;
use crate::core::error::Error;
use crate::core::model::definitions::Definitions;
use crate::core::model::theme::BrokenSchema;
use crate::core::model::theme::ThemeModel;
use crate::core::model::theme::read_extension;
use crate::core::model::theme::read_theme;
use crate::core::model::typing::theme_types::TypeSources;
use crate::core::objects::list::ObjectList;
use crate::core::objects::reason::Reason;
use crate::core::project::FolderKind;
use crate::core::report::Coverage;
use crate::core::report::Finding;
use crate::core::report::Place;
use crate::core::report::Source;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::report::problem::add_problem;
use crate::core::shopify::config::CheckSettings;
use crate::core::shopify::config::ThemeConfig;

/// Every check of our own. A new one also goes in the list in `scripts/parity.py`.
const OWN_CHECKS: [OwnCheck; 6] = [
    undefined_setting::CHECK,
    undefined_metafield::CHECK,
    undefined_metaobject::CHECK,
    metafield_value::CHECK,
    unknown_property::CHECK,
    unknown_object_property::CHECK,
];

/// What our checks found together.
#[derive(Default)]
pub struct OwnResults {
    pub findings: Vec<Finding>,
    pub coverage: Vec<Coverage>,
    /// Empty when no check left anything unchecked because of them.
    pub unclear_arguments: Vec<Place>,
    /// Why some of the checking couldn't be done.
    pub problems: Vec<Problem>,
}

/// An error means that the config can't be used. `reported_files` are those whose
/// syntax error is among the findings already. `object_list` is the folder with Shopify's
/// list. Without one, the checks that need it don't run.
pub fn run(
    kind: FolderKind,
    theme_root: &Path,
    config: &ThemeConfig,
    reported_files: &HashSet<String>,
    object_list: Option<&Path>,
) -> Result<OwnResults, Error> {
    let mut checks = enabled_checks(&OWN_CHECKS, config)?;
    let definition_files = config.definition_files()?;
    let mut problems = Vec::new();
    let mut sources = None;
    if checks.iter().any(|(check, _)| check.uses_types) {
        match object_list.map(|folder| read_objects(folder, &checks)) {
            Some(Ok(objects)) => {
                let definitions =
                    read_definitions(&config.folder, &definition_files, &mut problems);
                sources = Some(TypeSources {
                    objects,
                    definitions,
                });
            }
            Some(Err(problem)) => problems.push(problem),
            // The part that runs Shopify's rules has reported that there's no list.
            None => {}
        }
        if sources.is_none() {
            checks.retain(|(check, _)| !check.uses_types);
        }
    }

    let mut results = OwnResults::default();
    if !checks.is_empty() {
        let read_model = match kind {
            FolderKind::Theme => read_theme,
            FolderKind::Extension => read_extension,
        };
        match catch_crash(|| read_model(theme_root, reported_files, sources)) {
            Ok(Ok(theme)) => results = run_on(&theme, &checks),
            Ok(Err(problem)) => problems.push(problem),
            Err(message) => problems.push(Problem::new(
                ProblemCode::Crashed,
                format!("gate crashed while reading the theme. Its message: {message}"),
            )),
        }
    }
    results.problems.extend(problems);
    Ok(results)
}

/// The problem names the checks that can't run without the objects.
fn read_objects(
    folder: &Path,
    checks: &[(OwnCheck, CheckSettings)],
) -> Result<ObjectList, Problem> {
    ObjectList::read(folder).map_err(|reason| {
        let using_types = checks.iter().filter(|(check, _)| check.uses_types);
        let names: Vec<&str> = using_types.map(|(check, _)| check.name).collect();
        let message = format!(
            "gate can't use Shopify's object list, so {} didn't run: {reason}. Update gate, or \
             turn that off in .theme-check.yml",
            names.join(" and ")
        );
        Problem::new(ProblemCode::NoObjectList, message)
    })
}

/// Without definitions the checks still run, and leave metafields and metaobjects unchecked.
fn read_definitions(folder: &Path, files: &[String], problems: &mut Vec<Problem>) -> Definitions {
    let definitions = Definitions::load(folder, files).unwrap_or_else(|problem| {
        problems.push(problem);
        Definitions::default()
    });
    for conflict in definitions.conflicts() {
        let message = format!("The definitions files disagree, so this wasn't checked: {conflict}");
        problems.push(Problem::new(ProblemCode::BadDefinitions, message));
    }
    definitions
}

fn enabled_checks(
    checks: &[OwnCheck],
    config: &ThemeConfig,
) -> Result<Vec<(OwnCheck, CheckSettings)>, Error> {
    let mut enabled = Vec::new();
    for check in checks {
        let settings = config.check_settings(check.name, check.is_on_by_default)?;
        if settings.enabled {
            enabled.push((*check, settings));
        }
    }
    Ok(enabled)
}

fn run_on(theme: &ThemeModel, checks: &[(OwnCheck, CheckSettings)]) -> OwnResults {
    let mut results = OwnResults::default();
    for (check, settings) in checks {
        match catch_crash(|| (check.run)(theme, settings)) {
            Ok(looked) => results.add(check, settings, looked, theme),
            Err(message) => results.problems.push(Problem::new(
                ProblemCode::Crashed,
                format!("The check {} crashed. Its message: {message}", check.name),
            )),
        }
    }
    let reason = Reason::UnclearArgument.text();
    let mut coverage = results.coverage.iter();
    if coverage.any(|coverage| coverage.unchecked.contains_key(reason))
        && let Some(types) = &theme.types
    {
        results.unclear_arguments = types.unclear_arguments.clone();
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
                            source: Source::Gate,
                            severity: settings.severity.unwrap_or(check.severity),
                            message,
                            hint,
                            seen_in: Vec::new(),
                            place,
                            hides_others: false,
                            ambiguous: false,
                        });
                    }
                }
            }
        }
        let unread_code = if unchecked.is_empty() {
            Vec::new()
        } else {
            theme.unread_code.clone()
        };
        self.coverage.push(Coverage {
            check: check.name.to_string(),
            looks_at: check.looks_at.to_string(),
            checked,
            unchecked,
            unread_code,
        });

        for schema in &theme.broken_schemas {
            let is_needed = !schema.is_for_one_file || !settings.ignored.contains(&schema.path);
            if is_needed {
                add_problem(&mut self.problems, describe(schema));
            }
        }
    }
}

fn describe(schema: &BrokenSchema) -> Problem {
    let BrokenSchema { path, reason, .. } = schema;
    let message =
        format!("The settings in {path} can't be read, so what uses them wasn't checked: {reason}");
    Problem {
        path: Some(path.clone()),
        ..Problem::new(ProblemCode::UnreadableSchema, message)
    }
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
    use crate::core::report::Format;
    use crate::core::report::Report;
    use crate::core::report::Severity;
    use crate::core::report::problem::Problem;
    use crate::core::report::problem::ProblemCode;
    use crate::core::shopify::config::ThemeConfig;

    #[test]
    fn a_check_that_crashes_is_named_and_the_others_go_on() {
        let crashing = OwnCheck {
            name: "Crashing",
            run: |_, _| panic!("forced"),
            ..undefined_setting::CHECK
        };
        let theme = theme_of(&[
            ("config/settings_schema.json", "[]"),
            ("layout/theme.liquid", "{{ settings.missing }}"),
        ]);
        let config = ThemeConfig {
            folder: PathBuf::from("/theme"),
            file: Value::Null,
            ignore: Vec::new(),
            theme_root: PathBuf::from("/theme"),
        };

        let checks = [crashing, undefined_setting::CHECK];
        let results = run_on(&theme, &enabled_checks(&checks, &config).unwrap());

        let message = "The check Crashing crashed. Its message: forced";
        assert_eq!(
            results.problems,
            [Problem::new(ProblemCode::Crashed, message)]
        );
        let report = Report {
            findings: results.findings,
            problems: results.problems,
            ..Report::default()
        };
        assert_eq!(report.exit_code(Severity::Error), 2);
        let output: Value = serde_json::from_str(&report.format(Format::Json)).unwrap();
        assert_eq!(output["finished"], false);
        assert_eq!(output["problems"][0]["message"], message);
        assert_eq!(output["findings"][0]["check"], "UndefinedSetting");
    }
}

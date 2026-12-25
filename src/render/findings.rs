//! Turns the errors of all renders into findings. The same mistake on several pages is one
//! finding that names them.

use std::collections::BTreeMap;
use std::path::Path;

use crate::core::engine::ErrorKind;
use crate::core::engine::LiquidError;
use crate::core::error::Error;
use crate::core::page::PlacedPart;
use crate::core::project::files::liquid_path;
use crate::core::project::files::read_text;
use crate::core::report::Finding;
use crate::core::report::Place;
use crate::core::report::Severity;
use crate::core::report::Source;
use crate::core::shopify::config::CheckSettings;
use crate::core::shopify::config::ThemeConfig;
use crate::core::shopify::liquid_file::read_liquid_file;
use crate::core::shopify::silencing::SilencedRange;
use crate::core::shopify::source_text::SourceText;
use crate::render::language_run::LanguageRun;

/// Name, severity, and whether it's on when the config doesn't mention it. The last two are
/// the ones that `gate check` has as well.
const CHECKS: [(&str, Severity, bool); 5] = [
    (LIQUID_ERROR, Severity::Error, true),
    (SILENT_LIQUID_ERROR, Severity::Warning, true),
    (MISSING_TRANSLATION, Severity::Error, true),
    (UNKNOWN_PROPERTY, Severity::Warning, false),
    (UNKNOWN_OBJECT_PROPERTY, Severity::Warning, false),
];
const LIQUID_ERROR: &str = "LiquidError";
/// An error that Shopify doesn't show on the page.
const SILENT_LIQUID_ERROR: &str = "SilentLiquidError";
const MISSING_TRANSLATION: &str = "MissingTranslation";
const UNKNOWN_PROPERTY: &str = "UnknownProperty";
const UNKNOWN_OBJECT_PROPERTY: &str = "UnknownObjectProperty";

/// The objects whose properties belong to `UnknownProperty`, beside texts, numbers,
/// booleans and lists. Every theme uses them, so Shopify's list has no gap there.
const WELL_KNOWN_OBJECTS: [&str; 3] = [
    "the object `section`",
    "the object `block`",
    "the object `forloop`",
];

/// The checks of `gate render` as the theme's config sets them.
pub struct Checks {
    enabled: BTreeMap<&'static str, (Severity, CheckSettings)>,
}

impl Checks {
    pub fn read(config: &ThemeConfig) -> Result<Checks, Error> {
        let mut enabled = BTreeMap::new();
        for (name, severity, is_on_by_default) in CHECKS {
            let settings = config.check_settings(name, is_on_by_default)?;
            if settings.enabled {
                let severity = settings.severity.unwrap_or(severity);
                enabled.insert(name, (severity, settings));
            }
        }
        Ok(Checks { enabled })
    }

    /// Whether names that don't exist have to be looked for.
    pub fn need_strict_names(&self) -> bool {
        [UNKNOWN_PROPERTY, UNKNOWN_OBJECT_PROPERTY]
            .iter()
            .any(|check| self.enabled.contains_key(check))
    }
}

/// The mistakes so far, with where each was seen. The key is the check, the file, the line
/// and the message.
#[derive(Default)]
pub struct Findings {
    seen: BTreeMap<(&'static str, String, usize, String), SeenIn>,
}

/// The places of one mistake.
#[derive(Default)]
struct SeenIn {
    usual: Vec<String>,
    /// Those on a page in another state or language than the usual one.
    elsewhere: Vec<String>,
}

impl Findings {
    pub fn add(&mut self, error: LiquidError, run: &LanguageRun, part: &PlacedPart) {
        let Some((check, message)) = check_and_message(&error) else {
            return;
        };
        let key = (
            check,
            path_of(&error.name),
            error.line.unwrap_or(1),
            message,
        );
        let seen = self.seen.entry(key).or_default();
        let places = if run.is_usual(part) {
            &mut seen.usual
        } else {
            &mut seen.elsewhere
        };
        let place = run.place_of(part);
        if !places.contains(&place) {
            places.push(place);
        }
    }

    /// Leaves out what the config ignores and what a comment in the file silences. `files`
    /// has the text of the theme's Liquid files by path.
    pub fn for_report(
        self,
        files: &BTreeMap<String, String>,
        theme_root: &Path,
        checks: &Checks,
    ) -> Vec<Finding> {
        let mut sources: BTreeMap<String, ReadFile> = BTreeMap::new();
        let mut findings = Vec::new();
        for ((check, path, line, message), seen) in self.seen {
            let Some((severity, settings)) = checks.enabled.get(check) else {
                continue;
            };
            if settings.ignored.contains(&path) {
                continue;
            }
            let file = sources
                .entry(path.clone())
                .or_insert_with(|| ReadFile::new(&path, files, theme_root));
            let place = file.whole_line(line);
            if file
                .silenced
                .iter()
                .any(|range| range.covers(check, &place))
            {
                continue;
            }
            findings.push(Finding {
                check: check.to_string(),
                source: Source::Gate,
                severity: *severity,
                message,
                hint: None,
                // A mistake that the usual pages show is told without the others.
                seen_in: if seen.usual.is_empty() {
                    seen.elsewhere
                } else {
                    seen.usual
                },
                place,
                hides_others: false,
                ambiguous: false,
            });
        }
        findings
    }
}

/// The path of a file that the engine names. Liquid in a setting has its mistakes in a JSON
/// file, which has its ending already.
pub fn path_of(name: &str) -> String {
    if name.ends_with(".json") {
        name.to_string()
    } else {
        format!("{name}.liquid")
    }
}

/// Nothing for a name that nothing sets. That's often an optional argument. A fault of
/// gate's own isn't here either, because it's a problem of the run.
fn check_and_message(error: &LiquidError) -> Option<(&'static str, String)> {
    let message = &error.message;
    match &error.kind {
        ErrorKind::Liquid => Some((LIQUID_ERROR, format!("Liquid error: {message}"))),
        ErrorKind::Silent(name) => {
            let effect = match name {
                Some(name) => format!("so `{name}` stays what it was before"),
                None => "and skips this tag".to_string(),
            };
            let message =
                format!("Liquid error: {message}. Shopify shows no message here, {effect}.");
            Some((SILENT_LIQUID_ERROR, message))
        }
        ErrorKind::Captured(name) => {
            let message = format!(
                "Liquid error: {message}. The message becomes a part of the text in `{name}`."
            );
            Some((SILENT_LIQUID_ERROR, message))
        }
        ErrorKind::Translation => {
            let text = message.trim_start_matches("missing translation ");
            // The key can be a sentence with an `in` of its own.
            let (key, language) = text.rsplit_once(" in ").unwrap_or((text, ""));
            let message = format!("The theme has no translation `{key}` in `{language}`.");
            Some((MISSING_TRANSLATION, message))
        }
        ErrorKind::Variable | ErrorKind::Internal => None,
        ErrorKind::Property(owner) => {
            let is_object = owner.starts_with("the object ");
            let is_other = is_object && !WELL_KNOWN_OBJECTS.contains(&owner.as_str());
            let check = if is_other {
                UNKNOWN_OBJECT_PROPERTY
            } else {
                UNKNOWN_PROPERTY
            };
            let name = message.trim_start_matches("undefined property ");
            Some((
                check,
                format!("The property `{name}` doesn't exist on {owner}."),
            ))
        }
    }
}

struct ReadFile {
    source: SourceText,
    silenced: Vec<SilencedRange>,
}

impl ReadFile {
    fn new(path: &str, files: &BTreeMap<String, String>, theme_root: &Path) -> ReadFile {
        let text = match files.get(path) {
            Some(text) => text.clone(),
            // A JSON file. It was read before, so it's only gone when it changed meanwhile.
            None => read_text(theme_root, path).unwrap_or_default(),
        };
        if let Some(liquid) = liquid_path(path) {
            let file = read_liquid_file(liquid, text);
            return ReadFile {
                source: file.source,
                silenced: file.silenced,
            };
        }
        ReadFile {
            source: SourceText::new(path, text),
            silenced: Vec::new(),
        }
    }

    /// Liquid knows only the line of an error. The spaces around the code aren't marked.
    fn whole_line(&self, line: usize) -> Place {
        let text = &self.source.text;
        let lines_before = text.split_inclusive('\n').take(line - 1);
        let line_start: usize = lines_before.map(str::len).sum();
        let code = text[line_start..].lines().next().unwrap_or("");
        let start = line_start + (code.len() - code.trim_start().len());
        self.source.place(start, start + code.trim().len())
    }
}

//! The adapter: the only code that names Shopify's crates. This file runs
//! Shopify's rules and turns what they found into our findings. The others read
//! files and settings for our own checks.

pub mod broken_files;
mod captured_text;
pub mod config;
pub mod config_files;
pub mod connected_settings;
pub mod docset;
mod effects;
pub mod expressions;
mod ignored_files;
pub mod json_text;
pub mod liquid_file;
mod object_list;
pub mod path_pattern;
pub mod render_tag;
pub mod schema;
pub mod schema_tags;
pub mod silencing;
pub mod source_text;
pub mod steps;
pub mod theme_setup;
pub mod type_names;
mod unread_files;
pub mod used_sections;

use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc;

use theme_check::context::Offense;
use theme_check::node;
use theme_check::path::fs_path;
use theme_check::source;

use crate::core::crash::catch_crash;
use crate::core::error::Error;
use crate::core::report::Finding;
use crate::core::report::Place;
use crate::core::report::Position;
use crate::core::report::Severity;
use crate::core::report::Source;
use crate::core::report::code::Code;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::broken_files::hides_others;
use crate::core::shopify::config::ThemeConfig;
use crate::core::shopify::ignored_files::IgnoredFiles;

/// The rules that report a file which Shopify's parser can't read.
pub const SYNTAX_RULES: [&str; 2] = ["LiquidHTMLSyntaxError", "LiquidSyntaxError"];

/// What Shopify's rules did in one run.
pub struct ShopifyRun {
    /// Where the theme's files are: the checked folder, or the config's `root` inside it.
    pub theme_root: PathBuf,
    /// The checked files. Like the findings' paths, they're relative to `theme_root`.
    pub files: Vec<String>,
    pub findings: Vec<Finding>,
    /// The folder with Shopify's object list, or nothing when there's no list to use.
    pub object_list: Option<PathBuf>,
    /// Whether Shopify could be asked for the newest list. If not, a saved one can still do.
    pub has_newest_list: bool,
    /// The config can turn the rules off that would report it, so a file with a
    /// syntax error isn't always in here.
    pub files_with_reported_syntax_error: HashSet<String>,
    /// Why there can be more to find.
    pub problems: Vec<Problem>,
    /// Whether the config loads custom checks, which are JavaScript and weren't run.
    pub skipped_javascript: bool,
    /// What the config says about our own checks.
    pub config: ThemeConfig,
}

/// Runs Shopify's rules as the folder's `.theme-check.yml` sets them. `folder`
/// has to be an absolute path.
pub fn run_checks(folder: &Path) -> Result<ShopifyRun, Problem> {
    let bad_config = |error| Problem::new(ProblemCode::BadConfig, error);
    let config = config::read_or_refuse(folder).map_err(bad_config)?;
    let skipped_javascript = config::loads_javascript(&config);

    // The library's public `check` does the same, but doesn't tell which `root` it used.
    let root = folder.to_string_lossy();
    let (log_sender, log) = mpsc::channel();
    let write_log = Box::new(move |line: &str| {
        // It fails only when nobody reads the log any more.
        let _ = log_sender.send(line.to_string());
    });
    let run = catch_library_crash(|| node::theme_check_run(&root, None, write_log))
        .map_err(|error| Problem::new(ProblemCode::Crashed, error))?
        .map_err(|error| bad_config(config::refusal(folder, &error.message)))?;

    let theme_root = PathBuf::from(fs_path(&run.config.root_uri));
    let ignore = config::texts(&run.config.ignore);
    let ignored = IgnoredFiles::new(&theme_root, &ignore, &[]);
    let mut problems = unread_files::find_unread_files(&theme_root, &run.theme, &ignored);

    let log: Vec<String> = log.iter().collect();
    let (findings, object_list) = match object_list::find_list(&log) {
        Ok(folder) => (to_findings(&run.offenses, &theme_root), Some(folder)),
        Err(problem) => {
            // Without the list most of them would be wrong.
            problems.insert(0, problem);
            (Vec::new(), None)
        }
    };
    let syntax_findings = findings
        .iter()
        .filter(|finding| SYNTAX_RULES.contains(&finding.check.as_str()));
    let files_with_reported_syntax_error = syntax_findings
        .map(|finding| finding.place.path.clone())
        .collect();
    Ok(ShopifyRun {
        files: run
            .theme
            .iter()
            .map(|uri| relative_path(uri, &theme_root))
            .collect(),
        config: ThemeConfig {
            folder: folder.to_path_buf(),
            file: config,
            ignore,
            theme_root: theme_root.clone(),
        },
        theme_root,
        findings,
        object_list,
        has_newest_list: object_list::is_newest(&log),
        files_with_reported_syntax_error,
        problems,
        skipped_javascript,
    })
}

fn to_findings(offenses: &[Offense], theme_root: &Path) -> Vec<Finding> {
    let mut sources = HashMap::new();
    let mut findings = Vec::new();
    for offense in offenses {
        let source = sources
            .entry(offense.uri.as_str())
            .or_insert_with(|| read_source(&fs_path(&offense.uri)));
        findings.push(to_finding(offense, source, theme_root));
    }
    findings
}

/// The result of a call to the library, or an error when it panicked.
fn catch_library_crash<T>(call: impl FnOnce() -> T) -> Result<T, Error> {
    catch_crash(call).map_err(|message| {
        Error::new(format!(
            "Shopify's checks crashed, so the theme wasn't checked. Their message: {message}"
        ))
    })
}

/// The file's text as Shopify's library reads it, which replaces broken characters.
fn read_source(path: &str) -> Rc<str> {
    // Unreadable here means that the file went away since the check. The finding
    // still stands, only without its line of code.
    let bytes = fs::read(path).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into()
}

fn to_finding(offense: &Offense, source: &Rc<str>, theme_root: &Path) -> Finding {
    Finding {
        check: offense.check.to_string(),
        source: Source::Shopify,
        severity: match offense.severity {
            theme_check::Severity::Error => Severity::Error,
            theme_check::Severity::Warning => Severity::Warning,
            theme_check::Severity::Info => Severity::Info,
        },
        message: offense.message.clone(),
        hint: None,
        seen_in: Vec::new(),
        place: Place {
            path: relative_path(&offense.uri, theme_root),
            start: to_position(offense.start),
            end: to_position(offense.end),
            code: Code::new(source, offense.start_byte, offense.end_byte),
        },
        hides_others: hides_others(offense, source),
        ambiguous: false,
    }
}

/// The library names files by a `file://` address.
fn relative_path(uri: &str, theme_root: &Path) -> String {
    let path = PathBuf::from(fs_path(uri));
    let relative = path.strip_prefix(theme_root).unwrap_or(&path);
    relative.to_string_lossy().into_owned()
}

/// The library counts from 0, and in UTF-16 units as we do.
fn to_position(place: source::Position) -> Position {
    Position {
        line: count_from_1(place.line),
        column: count_from_1(place.character),
    }
}

/// The library gives -1 for the end of a tag that is never closed. Shopify's CLI
/// shows that as 1, and so do we.
fn count_from_1(number: i64) -> usize {
    usize::try_from(number).map_or(1, |number| number + 1)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use theme_check::context::{Offense, SourceKind};
    use theme_check::source::to_source_code;
    use theme_check::{Check, Checker, Create, Docs, MemoryFs, Severity};

    use super::{catch_library_crash, to_finding};

    static CRASHING: Check = Check {
        code: "Crashing",
        name: "Crashes on every file",
        aliases: &[],
        severity: Severity::Error,
        recommended: true,
        deprecated: false,
        schema: &[],
        create: Create::Liquid(|_| panic!("forced")),
    };

    #[test]
    fn a_crash_inside_the_library_becomes_an_error() {
        let files: MemoryFs = [("/theme/snippets/a.liquid", "a")].into_iter().collect();
        // With its own docs and schemas it leaves the shared object list alone.
        let checker = Checker::new()
            .docs(Docs::from_json("[]", "[]", "[]", "{}").unwrap())
            .schemas(Vec::new())
            .checks([&CRASHING]);

        let result = catch_library_crash(|| checker.run(&files, "/theme"));

        let message = result.err().unwrap().to_string();
        assert!(message.contains("Shopify's checks crashed"), "{message}");
        assert!(message.ends_with("forced"), "{message}");
    }

    #[test]
    fn start_and_end_count_an_emoji_as_two_columns() {
        let source = "<p>\n🙂 {{ x }} 🙂</p>\n";
        let uri = "file:///theme/snippets/a.liquid";
        let file = to_source_code(uri, source);
        let start_byte = source.find("{{").unwrap();
        let end_byte = source.find("</p>").unwrap();
        let offense = Offense {
            check: "Example",
            kind: SourceKind::LiquidHtml,
            uri: uri.to_string(),
            message: String::new(),
            severity: Severity::Error,
            start_byte,
            end_byte,
            start: file.position(start_byte),
            end: file.position(end_byte),
            fix: None,
            suggest: None,
        };

        let finding = to_finding(&offense, &source.into(), Path::new("/theme"));

        let (start, end) = (finding.place.start, finding.place.end);
        assert_eq!((start.line, start.column), (2, 4));
        assert_eq!((end.line, end.column), (2, 14));
    }
}

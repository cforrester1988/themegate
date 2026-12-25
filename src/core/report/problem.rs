//! Why a run isn't finished, which matters more than what it found: without
//! this, a run that couldn't look would seem to have found nothing.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProblemCode {
    /// The command line has a mistake in it.
    WrongOptions,
    /// The folder isn't there, or holds no theme.
    NoTheme,
    BadConfig,
    /// The file with the accepted findings can't be used.
    BadBaseline,
    /// A definitions file is missing or can't be used, or two of them disagree.
    BadDefinitions,
    /// A theme's own data for its pages can't be used.
    BadData,
    /// Something that a check needs, a check or Shopify's library as a whole.
    Crashed,
    /// Shopify's list of filters, objects and tags is missing or damaged.
    NoObjectList,
    /// The Liquid engine that comes with gate is missing or can't be used.
    NoEngine,
    UnreadableFile,
    UnreadableSchema,
    /// A template that can't work on Shopify, such as one with a section that isn't there.
    BrokenTemplate,
    /// A part of the theme that was stopped while it was rendered.
    RenderStopped,
    /// The folder for the HTML can't be used.
    BadOutput,
    /// Only with `--watch`: there was no quiet moment to run in.
    FilesKeepChanging,
}

impl ProblemCode {
    /// What the output calls it. Scripts depend on these names.
    pub fn name(self) -> &'static str {
        match self {
            ProblemCode::WrongOptions => "wrong-options",
            ProblemCode::NoTheme => "no-theme",
            ProblemCode::BadConfig => "bad-config",
            ProblemCode::BadBaseline => "bad-baseline",
            ProblemCode::BadDefinitions => "bad-definitions",
            ProblemCode::BadData => "bad-data",
            ProblemCode::Crashed => "crashed",
            ProblemCode::NoObjectList => "no-object-list",
            ProblemCode::NoEngine => "no-engine",
            ProblemCode::UnreadableFile => "unreadable-file",
            ProblemCode::UnreadableSchema => "unreadable-schema",
            ProblemCode::BrokenTemplate => "broken-template",
            ProblemCode::RenderStopped => "render-stopped",
            ProblemCode::BadOutput => "bad-output",
            ProblemCode::FilesKeepChanging => "files-keep-changing",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    pub code: ProblemCode,
    pub message: String,
    /// The file or folder it's about, if there is one, from the theme's root. The
    /// root itself is `.`.
    pub path: Option<String>,
}

impl Problem {
    pub fn new(code: ProblemCode, message: impl ToString) -> Problem {
        Problem {
            code,
            message: message.to_string(),
            path: None,
        }
    }

    /// `path` can be a folder too. Nothing in it was looked at then.
    pub fn unreadable(path: &str, reason: &str) -> Problem {
        let message =
            format!("{path} can't be read, so the checks that need it aren't complete: {reason}");
        Problem {
            path: Some(path.to_string()),
            ..Problem::new(ProblemCode::UnreadableFile, message)
        }
    }
}

/// Adds the problem, unless there's one about the same file. Shopify's rules and
/// several checks of ours can all need a file, and one message about it is enough.
pub fn add_problem(problems: &mut Vec<Problem>, problem: Problem) {
    let is_known = problem.path.is_some() && problems.iter().any(|p| p.path == problem.path);
    if !is_known {
        problems.push(problem);
    }
}

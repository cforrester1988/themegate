//! The data that a theme brings for its own pages: the JSON files in `tests/store`, which
//! Shopify ignores. They add objects to the sample store and change those that it has.

use std::path::Path;

use super::DataMistake;
use super::Store;
use crate::core::objects::list::ObjectList;
use crate::core::project::files::file_names;
use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::source_text::SourceText;

pub const FOLDER: &str = "tests/store/";

/// The files with a theme's own data, by their path from the theme's root. Whatever waits for a
/// change in what a render reads needs these as well.
pub fn list_data_files(theme_root: &Path) -> Result<Vec<String>, Problem> {
    let names = file_names(&theme_root.join(FOLDER))
        .map_err(|error| unusable(FOLDER, &error.to_string()))?;
    let names = names.iter();
    let names = names.filter(|name| name.ends_with(".json") && !name.starts_with('.'));
    Ok(names.map(|name| format!("{FOLDER}{name}")).collect())
}

pub fn add_data_of_theme(
    store: &mut Store,
    theme_root: &Path,
    list: &ObjectList,
) -> Result<(), Problem> {
    let mut files = Vec::new();
    for path in list_data_files(theme_root)? {
        let text = read_text(theme_root, &path).map_err(|reason| unusable(&path, &reason))?;
        files.push(SourceText::new(&path, text));
    }
    store
        .add_own_data(&files, list)
        .map_err(|mistakes| problem_with(&mistakes))
}

/// One problem for all mistakes, which it names with their file and line.
fn problem_with(mistakes: &[DataMistake]) -> Problem {
    let lines: Vec<String> = mistakes.iter().map(ToString::to_string).collect();
    let first = mistakes.first().map_or(FOLDER, |mistake| &mistake.path);
    unusable(first, &lines.join("\n"))
}

fn unusable(path: &str, reason: &str) -> Problem {
    let message = format!("The theme's own data can't be used, so nothing was rendered: {reason}");
    Problem {
        path: Some(path.trim_end_matches('/').to_string()),
        ..Problem::new(ProblemCode::BadData, message)
    }
}

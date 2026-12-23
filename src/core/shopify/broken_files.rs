//! Finds the files that Shopify's parser can't get through. No rule looks at the rest
//! of such a file, and rules about other files can miss something because of it.

use std::path::Path;

use theme_check::context::Offense;
use theme_check::source::SourceCode;
use theme_check::source::to_source_code;

use crate::core::project::files::read_text;

/// Whether the finding is about the place where the parser stopped, so it can hide
/// other mistakes. `text` is that of the file the finding is in.
pub fn hides_others(offense: &Offense, text: &str) -> bool {
    match offense.check {
        // These also report mistakes that the parser does get past, which hide nothing.
        "LiquidHTMLSyntaxError" | "LiquidSyntaxError" | "ValidJSON" | "JSONSyntaxError" => {
            to_source_code(&offense.uri, text).ast_is_error()
        }
        "ValidSchema" => has_broken_schema(&to_source_code(&offense.uri, text)),
        _ => false,
    }
}

/// Those of the files that can't be parsed, whether or not a rule reports it.
pub fn find_broken_files(theme_root: &Path, files: &[String]) -> Vec<String> {
    let is_broken = |path: &&String| match read_text(theme_root, path) {
        Ok(text) => {
            let file = to_source_code(path, &text);
            file.ast_is_error() || has_broken_schema(&file)
        }
        Err(_) => true,
    };
    files.iter().filter(is_broken).cloned().collect()
}

fn has_broken_schema(file: &SourceCode) -> bool {
    file.schemas.iter().any(|schema| schema.ast.is_err())
}

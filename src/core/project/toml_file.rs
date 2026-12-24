//! Reads the TOML files of an app. They can hold IDs, so an error says where the
//! mistake is and never quotes the file.

use std::path::Path;

use serde_json::Value;

use crate::core::project::files::read_text;

/// `path` starts from `folder`. An error is the reason why the file can't be used.
pub fn read_toml(folder: &Path, path: &str) -> Result<Value, String> {
    parse(&read_text(folder, path)?)
}

fn parse(text: &str) -> Result<Value, String> {
    toml::from_str(text).map_err(|error| {
        // The error's own text quotes the line.
        let Some(span) = error.span() else {
            return "it isn't valid TOML".to_string();
        };
        let before = text.bytes().take(span.start);
        let line = before.filter(|byte| *byte == b'\n').count() + 1;
        format!("line {line} isn't valid TOML")
    })
}

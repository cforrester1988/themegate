//! Reads the TOML files of an app. They can hold IDs, so an error says where the
//! mistake is and never quotes the file.

use std::path::Path;

use serde_json::Value;

use crate::core::project::files::read_text;

/// `path` starts from `folder`. An error is the reason why the file can't be used.
pub fn read_toml(folder: &Path, path: &str) -> Result<Value, String> {
    parse(&read_text(folder, path)?)
}

fn parse(_text: &str) -> Result<Value, String> {
    Err("this version of gate can't read TOML files yet, so apps aren't supported".to_string())
}

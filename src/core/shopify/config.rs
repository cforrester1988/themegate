//! Looks at a theme's `.theme-check.yml` for what Shopify's library doesn't tell
//! us, such as the settings of our own checks. The library reads the file itself
//! to set up its rules, and refuses the ones it can't use.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;
use theme_check::node::config::load_config;
use theme_check::path::fs_path;
use theme_check::yaml;

use crate::core::error::Error;
use crate::core::report::Severity;
use crate::core::shopify::catch_library_crash;
use crate::core::shopify::ignored_files::IgnoredFiles;

pub const FILE_NAME: &str = ".theme-check.yml";
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// What the folder's config says, or `null` when it has none. A config that
/// can't be read, or that the library would misread, is refused.
pub fn read_or_refuse(folder: &Path) -> Result<Value, Error> {
    let bytes = match fs::read(folder.join(FILE_NAME)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Value::Null),
        Err(error) => return Err(config_error(folder, &error.to_string())),
    };
    if bytes.starts_with(BYTE_ORDER_MARK) {
        // Shopify's CLI skips the mark. The library takes it for a part of the
        // first name in the file and ignores that setting without a word.
        return Err(config_error(
            folder,
            "it starts with a byte order mark. Save it as UTF-8 without one",
        ));
    }
    let text = String::from_utf8_lossy(&bytes);
    // A file with broken YAML says nothing here. The library says what's wrong with it.
    Ok(catch_library_crash(|| yaml::parse(&text))?.unwrap_or_default())
}

/// Whether the config loads custom checks with `require`.
pub fn loads_javascript(config: &Value) -> bool {
    match config.get("require") {
        Some(require) => require.is_string() || require.as_array().is_some_and(|a| !a.is_empty()),
        None => false,
    }
}

/// Where the folder's config says that the files are, also through `extends`. Nothing
/// when the library refuses the config.
pub fn root_of(folder: &Path) -> Option<PathBuf> {
    let folder = folder.to_string_lossy();
    let config = catch_library_crash(|| load_config(None, &folder))
        .ok()?
        .ok()?;
    Some(PathBuf::from(fs_path(&config.root_uri)))
}

/// The parts of the config that our own checks follow.
pub struct ThemeConfig {
    /// The folder with the config, which the paths in `Definitions` start from. With `root`
    /// in the config, the theme's own files are in another one.
    pub folder: PathBuf,
    /// The file in the theme's folder, or `null` without one. Not the files it extends.
    pub file: Value,
    /// The `ignore` list, with those of the files it extends.
    pub ignore: Vec<String>,
    pub theme_root: PathBuf,
}

/// What the config says about one of our checks.
pub struct CheckSettings {
    pub enabled: bool,
    /// Nothing when the check's own severity counts.
    pub severity: Option<Severity>,
    pub ignored: IgnoredFiles,
    /// Metafields in these are left alone. Only the check on metafields uses it.
    pub ignored_namespaces: Vec<String>,
}

impl ThemeConfig {
    /// Reads the block under the check's name the way the library does for its own
    /// rules. It has looked at the severity already, but not at the other two.
    pub fn check_settings(
        &self,
        check: &str,
        is_on_by_default: bool,
    ) -> Result<CheckSettings, Error> {
        let block = &self.file[check];
        let enabled = match block.get("enabled") {
            None => is_on_by_default,
            Some(Value::Bool(true)) => true,
            Some(Value::Bool(false) | Value::Null) => false,
            // YAML takes `no` for a text.
            Some(_) => return Err(wrong_value(check, "enabled", "`true` or `false`")),
        };
        let ignore = match block.get("ignore") {
            None => Vec::new(),
            Some(Value::Array(patterns)) => texts(patterns),
            Some(_) => return Err(wrong_value(check, "ignore", "a list of files")),
        };
        let ignored_namespaces = match block.get("ignoreNamespaces") {
            None => Vec::new(),
            Some(names) => only_texts(names)
                .ok_or_else(|| wrong_value(check, "ignoreNamespaces", "a list of names"))?,
        };
        Ok(CheckSettings {
            enabled,
            severity: block.get("severity").and_then(to_severity),
            ignored: IgnoredFiles::new(&self.theme_root, &self.ignore, &ignore),
            ignored_namespaces,
        })
    }

    /// The files in `Definitions: { files: [...] }`, or none without that block.
    pub fn definition_files(&self) -> Result<Vec<String>, Error> {
        match self.file.get("Definitions") {
            None => Ok(Vec::new()),
            Some(block) => only_texts(&block["files"])
                .ok_or_else(|| wrong_value("Definitions", "files", "a list of files")),
        }
    }
}

fn wrong_value(check: &str, name: &str, expected: &str) -> Error {
    Error::new(format!(
        "The config {FILE_NAME} can't be used: `{name}` of {check} has to be {expected}"
    ))
}

/// The library accepts these names and numbers, and refuses a config with any other.
fn to_severity(value: &Value) -> Option<Severity> {
    match (value.as_str(), value.as_f64()) {
        (Some("error"), _) | (_, Some(0.0)) => Some(Severity::Error),
        (Some("warning" | "suggestion"), _) | (_, Some(1.0)) => Some(Severity::Warning),
        (Some("info" | "style"), _) | (_, Some(2.0)) => Some(Severity::Info),
        _ => None,
    }
}

/// The texts in a list. The library leaves out anything else, too.
pub fn texts(values: &[Value]) -> Vec<String> {
    let texts = values.iter().filter_map(Value::as_str);
    texts.map(str::to_string).collect()
}

/// Nothing when it isn't a list, or holds something else than texts.
fn only_texts(value: &Value) -> Option<Vec<String>> {
    let values = value.as_array()?;
    let texts = texts(values);
    (texts.len() == values.len()).then_some(texts)
}

/// The error for a folder that Shopify's library refuses to check. If there's a
/// config, that's the reason, because the library has no other one to refuse.
pub fn refusal(folder: &Path, reason: &str) -> Error {
    let reason = reason.trim();
    if !folder.join(FILE_NAME).exists() {
        return Error::new(format!("Shopify's checks couldn't run: {reason}"));
    }
    let advice = "If that doesn't show the mistake, look for a setting without a value or with \
                  one of the wrong kind, and for a file with nothing but comments. It can also \
                  be in a file that this one extends.";
    config_error(folder, &format!("{reason}\n{advice}"))
}

fn config_error(folder: &Path, reason: &str) -> Error {
    let file = folder.join(FILE_NAME);
    Error::new(format!(
        "The config {} can't be used: {reason}",
        file.display()
    ))
}

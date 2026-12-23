//! Looks at a theme's `.theme-check.yml` for what Shopify's library doesn't tell
//! us. The library reads the file itself to set up its rules.

use std::fs;
use std::io;
use std::path::Path;

use theme_check::yaml;

use crate::core::error::Error;
use crate::core::shopify::crash::catch_crash;

const FILE_NAME: &str = ".theme-check.yml";
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// The text of the folder's config, or an empty text when it has none. A config
/// that can't be read, or that the library would misread, is refused.
pub fn read_or_refuse(folder: &Path) -> Result<String, Error> {
    let bytes = match fs::read(folder.join(FILE_NAME)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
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
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Whether the config loads custom checks with `require`.
pub fn loads_javascript(config: &str) -> Result<bool, Error> {
    // A file with broken YAML loads nothing. The library says what's wrong with it.
    let settings = catch_crash(|| yaml::parse(config))?.unwrap_or_default();
    Ok(match settings.get("require") {
        Some(require) => require.is_string() || require.as_array().is_some_and(|a| !a.is_empty()),
        None => false,
    })
}

/// The error for a folder that Shopify's library refuses to check. If there's a
/// config, that's the reason, because the library has no other one to refuse.
pub fn refusal(folder: &Path, reason: &str) -> Error {
    let reason = reason.trim();
    if !folder.join(FILE_NAME).exists() {
        return Error::new(format!("Shopify's checks couldn't run: {reason}"));
    }
    let hint = "If it extends another file, the mistake can also be in that one.";
    config_error(folder, &format!("{reason}\n{hint}"))
}

fn config_error(folder: &Path, reason: &str) -> Error {
    let file = folder.join(FILE_NAME);
    Error::new(format!(
        "The config {} can't be used: {reason}",
        file.display()
    ))
}

//! What gate needs from an app's own files: the folders with its extensions from
//! `shopify.app.toml`, and the type of an extension from `shopify.extension.toml`.
//! https://shopify.dev/docs/apps/build/cli-for-apps/app-configuration

use std::path::Path;

use serde_json::Value;

use crate::core::project::toml_file::read_toml;

const NOT_A_LIST: &str = "`extension_directories` has to be a list of texts";

/// An app can have several, such as `shopify.app.staging.toml`. Shopify's CLI skips a name
/// with anything but letters, digits, `_` and `-` in the middle.
pub fn is_app_file(name: &str) -> bool {
    let middle = name.strip_prefix("shopify.app").unwrap_or_default();
    match middle.strip_suffix(".toml") {
        Some("") => true,
        Some(variant) => variant.strip_prefix('.').is_some_and(|variant| {
            let is_allowed = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
            !variant.is_empty() && variant.chars().all(is_allowed)
        }),
        None => false,
    }
}

/// Usually `shopify.extension.toml`. Shopify's CLI takes any name before the dot, which
/// older apps have, as in `shopify.theme.extension.toml`.
pub fn is_extension_file(name: &str) -> bool {
    name.ends_with(".extension.toml") && !name.starts_with('.')
}

/// The paths or patterns in `extension_directories`, or none when the file leaves
/// that out. An error is the reason why it isn't known.
pub fn extension_directories(app: &Path, file: &str) -> Result<Vec<String>, String> {
    let content = read_toml(app, file)?;
    let Some(value) = content.get("extension_directories") else {
        return Ok(Vec::new());
    };
    let mut directories = Vec::new();
    for directory in value.as_array().ok_or(NOT_A_LIST)? {
        directories.push(directory.as_str().ok_or(NOT_A_LIST)?.to_string());
    }
    Ok(directories)
}

/// Whether one of the extensions that the file describes is a theme app extension. An
/// error is the reason why that isn't known.
pub fn describes_theme_extension(app: &Path, file: &str) -> Result<bool, String> {
    let content = read_toml(app, file)?;
    let Some(extensions) = content.get("extensions") else {
        return has_theme_type(&content);
    };
    // The other form of the file lists several extensions. What one of them doesn't say
    // itself, it gets from the top of the file.
    let extensions = extensions.as_array();
    let mut is_theme = false;
    for extension in extensions.ok_or("`extensions` has to be a list")? {
        let says_type = extension.get("type").is_some();
        is_theme |= has_theme_type(if says_type { extension } else { &content })?;
    }
    Ok(is_theme)
}

fn has_theme_type(extension: &Value) -> Result<bool, String> {
    let name = extension.get("type").and_then(Value::as_str);
    let name = name.ok_or("it doesn't say which `type` of extension it is")?;
    // The second is the name that Shopify's servers use, and its CLI accepts both.
    // Whether capitals count isn't documented, and one too many is better than one missed.
    Ok(name.eq_ignore_ascii_case("theme") || name.eq_ignore_ascii_case("theme_app_extension"))
}

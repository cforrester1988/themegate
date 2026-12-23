//! Reads what gate itself needs from a theme's `.theme-check.yml`. Shopify's
//! library reads the file again for its rules.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use theme_check::node::posix_resolve;
use theme_check::yaml;
use theme_check::yaml::YamlError;

use crate::core::error::Error;
use crate::core::shopify::crash;

pub struct ThemeConfig {
    /// Where the theme's files are: the folder of the config, or its `root` inside it.
    pub theme_root: PathBuf,
    /// Whether the config loads custom checks with `require`.
    pub requires_javascript: bool,
    /// The config file, if there is one.
    file: Option<PathBuf>,
    /// Whether the config builds on another file, and not only on Shopify's own configs.
    extends_file: bool,
}

/// Looks only in `folder`, as Shopify does. It has to be an absolute path.
pub fn read_config(folder: &Path) -> Result<ThemeConfig, Error> {
    let mut config = ThemeConfig {
        theme_root: folder.to_path_buf(),
        requires_javascript: false,
        file: None,
        extends_file: false,
    };

    let file = folder.join(".theme-check.yml");
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(config),
        Err(error) => {
            config.file = Some(file);
            return Err(config.explain(&error.to_string()));
        }
    };
    config.file = Some(file);

    let text = String::from_utf8_lossy(&bytes);
    let settings = crash::catch_crash(|| yaml::parse(&text))?
        .map_err(|error| config.explain(&yaml_reason(error)))?;

    if let Some(root) = settings.get("root").and_then(|root| root.as_str()) {
        // Shopify's own function, so both agree on where the files are.
        let theme_root = posix_resolve(&folder.to_string_lossy(), root);
        config.theme_root = PathBuf::from(theme_root);
    }
    config.requires_javascript = match settings.get("require") {
        Some(require) => require.is_string() || require.as_array().is_some_and(|a| !a.is_empty()),
        None => false,
    };
    // Shopify's own configs have names without an ending, such as `theme-check:all`.
    config.extends_file = settings
        .get("extends")
        .is_some_and(|extends| extends.to_string().contains(".y"));
    Ok(config)
}

impl ThemeConfig {
    /// The error for a run that Shopify's library refused. With a config file
    /// that's the config's fault, because the library has no other reason to refuse.
    pub fn explain(&self, reason: &str) -> Error {
        let mut reason = reason.trim().to_string();
        if self.extends_file {
            // The library doesn't always say which of the files it means.
            reason.push_str(" (this can also be about a file that it extends)");
        }
        match &self.file {
            Some(file) => Error::new(format!(
                "The config {} can't be used: {reason}",
                file.display()
            )),
            None => Error::new(format!("Shopify's checks couldn't run: {reason}")),
        }
    }
}

fn yaml_reason(error: YamlError) -> String {
    match error {
        // YAML reads `*.liquid` as a reference to another value, and its own
        // message for that doesn't help someone who meant a file pattern.
        YamlError::UnresolvedAlias(name) => format!("write *{name} in quotes: '*{name}'"),
        YamlError::Parse(message) => message,
    }
}

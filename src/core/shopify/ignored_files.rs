//! Tells which files the `ignore` lists in the config leave out.
//!
//! The patterns are read as in Shopify's theme-check, `src/runner.rs` (see
//! THIRD-PARTY-NOTICES), which only does this for its own rules.

use std::path::{Path, PathBuf};

use theme_check::minimatch::Minimatch;
use theme_check::minimatch::Options;
use theme_check::path::file_uri;

pub struct IgnoredFiles {
    theme_root: PathBuf,
    for_all_checks: Vec<Minimatch>,
    for_this_check: Vec<Minimatch>,
}

impl IgnoredFiles {
    pub fn new(theme_root: &Path, for_all_checks: &[String], for_this_check: &[String]) -> Self {
        let root_uri = file_uri(&theme_root.to_string_lossy());
        let compile = |patterns: &[String]| -> Vec<Minimatch> {
            let patterns = patterns.iter();
            patterns
                .map(|pattern| compile(pattern, &root_uri))
                .collect()
        };
        IgnoredFiles {
            theme_root: theme_root.to_path_buf(),
            for_all_checks: compile(for_all_checks),
            for_this_check: compile(for_this_check),
        }
    }

    /// `path` is relative to the theme's root.
    pub fn contains(&self, path: &str) -> bool {
        let full_path = self.theme_root.join(path).to_string_lossy().into_owned();
        // A `file://` address, in which a space is `%20`.
        let uri = file_uri(&full_path);
        // The library compares the common list with both, once when it lists the
        // files and once when it checks them.
        let is_match = |pattern: &Minimatch, text: &str| pattern.matches(text);
        self.for_all_checks
            .iter()
            .any(|pattern| is_match(pattern, &full_path) || is_match(pattern, &uri))
            || self
                .for_this_check
                .iter()
                .any(|pattern| is_match(pattern, &uri))
    }
}

/// `/snippets/*` starts at the theme's root, and any other pattern fits in every
/// folder. A `*` at the end stands for everything below it.
fn compile(pattern: &str, root_uri: &str) -> Minimatch {
    let mut full = if pattern.starts_with('/') {
        format!("{root_uri}{pattern}")
    } else if pattern.is_empty() {
        String::new()
    } else {
        format!("**/{pattern}")
    };
    if full.ends_with("/*") {
        full.push('*');
    }
    // `dot`, so `**` also gets through folders like `.worktrees`.
    Minimatch::with_options(&full, Options { dot: true })
}

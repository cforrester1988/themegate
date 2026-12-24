//! Compares a file's name with a pattern such as `theme-*`, as Shopify's tools do.

use theme_check::minimatch::minimatch;

pub fn matches(name: &str, pattern: &str) -> bool {
    // At the start of a pattern, `!` turns it around and `#` makes it a comment. With a
    // folder before them they're a part of the name, as for Shopify's CLI.
    minimatch(&format!("app/{name}"), &format!("app/{pattern}"))
}

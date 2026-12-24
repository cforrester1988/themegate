//! Compares a path with a pattern such as `extensions/*`, as Shopify's tools do.

use theme_check::minimatch::minimatch;

pub fn matches(path: &str, pattern: &str) -> bool {
    if pattern.starts_with("..") {
        return minimatch(path, pattern);
    }
    // A `!` or `#` at the start would have another meaning. Shopify's CLI puts the app's
    // folder before both, so there it's a part of the name.
    minimatch(&format!("app/{path}"), &format!("app/{pattern}"))
}

//! Tells which findings of Shopify's rules can hide others. The parser stops at the
//! first mistake it can't get past, and no rule looks at the rest of that file.

use theme_check::context::Offense;
use theme_check::source::to_source_code;

/// `source` is the text of the file that the finding is in.
pub fn hides_others(offense: &Offense, source: &str) -> bool {
    match offense.check {
        // These also report mistakes that the parser does get past, which hide nothing.
        "LiquidHTMLSyntaxError" | "LiquidSyntaxError" | "ValidJSON" | "JSONSyntaxError" => {
            to_source_code(&offense.uri, source).ast_is_error()
        }
        "ValidSchema" => {
            let file = to_source_code(&offense.uri, source);
            file.schemas.iter().any(|schema| schema.ast.is_err())
        }
        _ => false,
    }
}

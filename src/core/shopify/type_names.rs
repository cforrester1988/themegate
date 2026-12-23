//! Reads the names that Shopify writes for types: `product`, `product[]` for a list,
//! and `'small' | 'large'` for a text that can only be one of these.

use theme_check::liquid_doc::parse_param_type_syntax;
use theme_check::liquid_doc::parse_string_literals;

#[derive(Debug, PartialEq)]
pub enum TypeName {
    /// One of the texts that are written out.
    FixedTexts,
    Single(String),
    ListOf(String),
}

/// Nothing when it isn't written as Shopify expects.
pub fn read_type_name(written: &str) -> Option<TypeName> {
    if parse_string_literals(written).is_some() {
        return Some(TypeName::FixedTexts);
    }
    let (name, is_list) = parse_param_type_syntax(written)?;
    let name = name.to_string();
    Some(if is_list {
        TypeName::ListOf(name)
    } else {
        TypeName::Single(name)
    })
}

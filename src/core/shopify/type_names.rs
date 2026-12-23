//! Reads the names that Shopify writes for types: `product`, `product[]` for a list,
//! and `'small' | 'large'` for a text that can only be one of these.

use theme_check::block_parameters::schema_setting_liquid_type;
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

/// What a setting holds, by the setting's own type: `image` for `image_picker`.
pub fn type_name_of_setting(setting_type: &str) -> Option<TypeName> {
    // The library calls these three a text, and Shopify's documentation says more:
    // https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings
    match setting_type {
        "url" => Some(TypeName::Single("url".to_string())),
        // One has an `id` and a `type`, and the other its colors, in no object of the list.
        "video_url" | "color_palette" => None,
        _ => read_type_name(schema_setting_liquid_type(setting_type)?),
    }
}

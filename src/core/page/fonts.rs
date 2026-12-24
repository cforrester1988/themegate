//! Turns the handle in a font setting, such as `assistant_n4`, into Shopify's font object:
//! <https://shopify.dev/docs/storefronts/themes/architecture/settings/fonts#available-fonts>

use serde_json::Value;
use serde_json::json;

use crate::core::page::markers::unknown;

/// The fonts with a handle of one word whose name isn't that word.
const OTHER_NAMES: [&str; 2] = ["ebgaramond", "murecho"];

/// What isn't here, such as the fallback families, is unknown when a theme reads it.
pub fn font_object(handle: &str) -> Value {
    let parts = handle.rsplit_once('_').and_then(|(family, variant)| {
        let (style, weight) = read_variant(variant)?;
        Some((family, style, weight))
    });
    let Some((family, style, weight)) = parts else {
        // `mono` and `serif` stand for a font of the visitor's computer.
        return unknown(format!("the font {handle}"));
    };
    let is_one_word = family.chars().all(|letter| letter.is_ascii_lowercase());
    let family = match family.split_at_checked(1) {
        Some((first, rest)) if is_one_word && !OTHER_NAMES.contains(&family) => {
            json!(first.to_uppercase() + rest)
        }
        // The page has the name, but not how the property `family` writes it.
        _ => unknown(format!("the family name of the font {handle}")),
    };
    json!({ "$type": "font", "family": family, "style": style, "weight": weight })
}

/// `n4` is a normal style with the weight 400.
fn read_variant(variant: &str) -> Option<(&str, u32)> {
    let (style, weight) = variant.split_at_checked(1)?;
    let style = match style {
        "n" => "normal",
        "i" => "italic",
        "o" => "oblique",
        _ => return None,
    };
    let weight: u32 = weight.parse().ok()?;
    (1..=9).contains(&weight).then_some((style, weight * 100))
}

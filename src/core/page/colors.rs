//! Turns the text of a color setting into Shopify's color object:
//! <https://shopify.dev/docs/api/liquid/objects/color>

use serde_json::Value;
use serde_json::json;

use crate::core::page::markers::unknown;

/// Nothing for a text in another format than `#fff`, `#ffffff`, `#ffffffff` or `rgba(...)`.
pub fn color_object(text: &str) -> Option<Value> {
    let (parts, alpha) = parts_of(text)?;
    let [red, green, blue] = parts;
    let rgb = format!("{red} {green} {blue}");
    let (alpha, rgba) = match alpha {
        Some(alpha) => (json!(alpha), json!(format!("{rgb} / {alpha:?}"))),
        None => {
            let cause = "the alpha of a color with eight digits";
            (unknown(cause), unknown(cause))
        }
    };
    let (hue, saturation, lightness) = hue_saturation_lightness(parts);
    Some(json!({
        "$type": "color",
        "red": red, "green": green, "blue": blue, "alpha": alpha,
        "rgb": rgb, "rgba": rgba, "color_space": "srgb",
        "hue": hue, "saturation": saturation, "lightness": lightness,
    }))
}

/// Red, green and blue, and the alpha from 0 to 1. The alpha is nothing when it's between two
/// round numbers: `#ffffff57` has 87 of 255, and no page shows how that is printed.
fn parts_of(text: &str) -> Option<([u8; 3], Option<f64>)> {
    if let Some(digits) = text.strip_prefix('#') {
        if !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let part = |start: usize| u8::from_str_radix(&digits[start..start + 2], 16).ok();
        return match digits.len() {
            3 => {
                let double: String = digits.chars().flat_map(|digit| [digit, digit]).collect();
                parts_of(&format!("#{double}"))
            }
            6 => Some(([part(0)?, part(2)?, part(4)?], Some(1.0))),
            8 => {
                let alpha = match part(6)? {
                    0 => Some(0.0),
                    255 => Some(1.0),
                    _ => None,
                };
                Some(([part(0)?, part(2)?, part(4)?], alpha))
            }
            _ => None,
        };
    }
    let numbers = text.strip_prefix("rgba(")?.strip_suffix(')')?;
    let numbers: Vec<&str> = numbers.split(',').map(str::trim).collect();
    let [red, green, blue, alpha] = numbers[..] else {
        return None;
    };
    let parts = [red.parse().ok()?, green.parse().ok()?, blue.parse().ok()?];
    let alpha: f64 = alpha.parse().ok()?;
    (0.0..=1.0).contains(&alpha).then_some((parts, Some(alpha)))
}

/// The page has 227, 56 and 45 for `#334fb4`, which are rounded.
fn hue_saturation_lightness(parts: [u8; 3]) -> (Value, Value, Value) {
    let [red, green, blue] = parts.map(i64::from);
    let most = red.max(green).max(blue);
    let least = red.min(green).min(blue);
    let (sum, distance) = (most + least, most - least);
    let lightness = rounded(sum * 100, 510);
    if distance == 0 {
        let cause = "the hue and saturation of a gray color";
        return (unknown(cause), unknown(cause), lightness);
    }
    let saturation = rounded(distance * 100, if sum <= 255 { sum } else { 510 - sum });
    // Each of the three main colors starts a third of the way around the circle.
    let hue = if most == red {
        (green - blue) * 60
    } else if most == green {
        (blue - red) * 60 + 120 * distance
    } else {
        (red - green) * 60 + 240 * distance
    };
    let hue = rounded(hue.rem_euclid(360 * distance), distance);
    (hue, saturation, lightness)
}

fn rounded(number: i64, divisor: i64) -> Value {
    let twice = number * 2;
    if twice % divisor == 0 && (twice / divisor) % 2 == 1 {
        return unknown("how Shopify rounds the half of a color's number");
    }
    json!((twice + divisor) / (2 * divisor))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::color_object;

    #[test]
    fn a_color_has_the_numbers_of_shopifys_example() {
        let color = json!({
            "$type": "color",
            "red": 51, "green": 79, "blue": 180, "alpha": 1.0,
            "rgb": "51 79 180", "rgba": "51 79 180 / 1.0", "color_space": "srgb",
            "hue": 227, "saturation": 56, "lightness": 45,
        });
        assert_eq!(color_object("#334fb4"), Some(color));
    }

    #[test]
    fn only_colors_are_read_as_one() {
        let alpha = |text: &str| color_object(text).map(|color| color["alpha"].clone());
        assert_eq!(alpha("#fff"), Some(json!(1.0)));
        assert_eq!(alpha("#00000000"), Some(json!(0.0)));
        assert_eq!(alpha("rgba(1, 2, 3, 0.5)"), Some(json!(0.5)));
        assert!(alpha("#ffffff57").unwrap()["$unknown"].is_string());
        for text in [
            "",
            "#",
            "#ff",
            "#ggg",
            "#ééé",
            "red",
            "rgba(1,2,3)",
            "rgba(1,2,300,1)",
        ] {
            assert_eq!(alpha(text), None, "{text}");
        }
    }
}

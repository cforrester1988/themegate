//! Finds the name that someone probably meant.

use strsim::osa_distance;

/// The name that is one typing mistake away. With more mistakes the names only look
/// alike, such as `range_min` and `range_max`, and a wrong hint is worse than none.
pub fn closest_spelling(name: &str, names: &[&str]) -> Option<String> {
    if name.chars().count() < 4 {
        return None;
    }
    // One letter added, removed, replaced or swapped with the next.
    let candidates = names
        .iter()
        .filter(|other| osa_distance(name, other) == 1 && !differs_only_in_digits(name, other));
    candidates.min().map(|name| name.to_string())
}

/// `text_1` and `text_3` are two names from a row, not one name with a mistake.
fn differs_only_in_digits(name: &str, other: &str) -> bool {
    let without_digits = |text: &str| text.replace(|letter: char| letter.is_ascii_digit(), "");
    without_digits(name) == without_digits(other)
}

/// The same, or else a name that begins with the other one, as after `size` was split
/// into `size_mobile` and `size_desktop`.
pub fn similar_name(name: &str, names: &[&str]) -> Option<String> {
    if let Some(closest) = closest_spelling(name, names) {
        return Some(closest);
    }
    let mut candidates: Vec<&str> = names.to_vec();
    candidates.retain(|other| other.starts_with(name) || name.starts_with(other));
    candidates.retain(|other| !differs_only_in_digits(name, other));
    // The closest one, and the first in the alphabet when two are as close.
    candidates.sort();
    let closest = candidates
        .iter()
        .min_by_key(|other| osa_distance(name, other));
    closest.map(|name| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::similar_name;

    #[test]
    fn offers_the_closest_name() {
        let names = [
            "button_text_case_secondary",
            "button_text_case_primary",
            "heading",
            "gap",
            "range_max",
            "text_1",
        ];
        for (name, similar) in [
            ("button_text_case", Some("button_text_case_primary")),
            ("heading_size", Some("heading")),
            ("heding", Some("heading")),
            ("haeding", Some("heading")),
            ("map", None),
            ("range_min", None),
            ("social_link", None),
            ("text_3", None),
            ("text_12", None),
            ("test_1", Some("text_1")),
        ] {
            assert_eq!(similar_name(name, &names).as_deref(), similar, "{name}");
        }
    }
}

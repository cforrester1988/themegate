//! Finds the name that someone probably meant.

use strsim::osa_distance;

/// The closest of `names`, if it can be a typing mistake or if one of the two
/// names begins with the other, as after `size` was split into `size_mobile`
/// and `size_desktop`.
pub fn similar_name(name: &str, names: &[&str]) -> Option<String> {
    // One wrong letter in a short name, two from 8 letters on. More of them would
    // offer names that only look alike, such as `margin_top` for `padding_top`.
    let allowed_mistakes = (name.chars().count() / 4).min(2);
    let mut candidates = Vec::new();
    for other in names {
        // How many letters have to be added, removed, replaced or swapped with the next.
        let distance = osa_distance(name, other);
        if distance <= allowed_mistakes || other.starts_with(name) || name.starts_with(other) {
            candidates.push((distance, *other));
        }
    }
    // The smallest distance, and the first in the alphabet when two are as close.
    let (_, closest) = candidates.into_iter().min()?;
    Some(closest.to_string())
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
        ];
        for (name, similar) in [
            ("button_text_case", Some("button_text_case_primary")),
            ("heading_size", Some("heading")),
            ("heding", Some("heading")),
            ("haeding", Some("heading")),
            ("map", None),
            ("social_link", None),
        ] {
            assert_eq!(similar_name(name, &names).as_deref(), similar, "{name}");
        }
    }
}

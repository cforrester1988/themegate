//! Finds the name that someone probably meant.

use strsim::osa_distance;

/// The name that is one typing mistake away. With more mistakes the names only look
/// alike, such as `range_min` and `range_max`, and a wrong hint is worse than none.
pub fn closest_spelling(name: &str, names: &[&str]) -> Option<String> {
    if name.chars().count() < 4 {
        return None;
    }
    // One letter added, removed, replaced or swapped with the next.
    let candidates = names.iter().filter(|other| osa_distance(name, other) == 1);
    candidates.min().map(|name| name.to_string())
}

/// The same, or else a name that begins with the other one, as after `size` was split
/// into `size_mobile` and `size_desktop`.
pub fn similar_name(name: &str, names: &[&str]) -> Option<String> {
    let longer_or_shorter = || {
        let candidates = names
            .iter()
            .filter(|other| other.starts_with(name) || name.starts_with(**other));
        let closest = candidates.min_by_key(|other| (osa_distance(name, other), **other));
        closest.map(|name| name.to_string())
    };
    closest_spelling(name, names).or_else(longer_or_shorter)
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
        ];
        for (name, similar) in [
            ("button_text_case", Some("button_text_case_primary")),
            ("heading_size", Some("heading")),
            ("heding", Some("heading")),
            ("haeding", Some("heading")),
            ("map", None),
            ("range_min", None),
            ("social_link", None),
        ] {
            assert_eq!(similar_name(name, &names).as_deref(), similar, "{name}");
        }
    }
}

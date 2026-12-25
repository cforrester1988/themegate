//! Tells whether two findings are the same mistake, also after the code around it
//! has changed.

use crate::core::report::Finding;

/// Rules of Shopify's whose place depends on other code: they mark the start of the
/// file, what comes nearest to something missing, or where a limit was passed. An edit
/// there says nothing about the mistake. Their messages name what is missing, or
/// there's only one such finding in a file, so the code isn't needed to tell them apart.
const RULES_WITHOUT_A_PLACE_OF_THEIR_OWN: [&str; 6] = [
    "AppBlockMissingSchema",
    "LiquidComplexity",
    "MatchingTranslations",
    "MaxFileSize",
    "OrphanedSnippet",
    "RequiredLayoutThemeObject",
];

/// What a finding keeps when its code moves up or down in the file. Two findings
/// with the same fingerprint are alike, and nothing tells them apart.
// Sorted by path first, because the baseline file is in this order.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fingerprint {
    pub path: String,
    pub check: String,
    pub message: String,
    /// Of all the marked lines.
    pub code_hash: String,
}

impl Fingerprint {
    pub fn of(finding: &Finding) -> Fingerprint {
        let check = finding.check.as_str();
        let code = if RULES_WITHOUT_A_PLACE_OF_THEIR_OWN.contains(&check) {
            String::new()
        } else {
            finding.place.code.all_lines()
        };
        Fingerprint {
            path: finding.place.path.clone(),
            check: finding.check.clone(),
            message: without_line_number(&finding.message),
            code_hash: hash(&code),
        }
    }

    /// All of it in one short text, for the JSON output.
    pub fn short(&self) -> String {
        let parts = [&self.path, &self.check, &self.message, &self.code_hash];
        // A character that's in none of them, so the parts can't run into each other.
        hash(&parts.map(String::as_str).join("\0"))
    }
}

/// The message of Shopify's `LiquidComplexity` says on which line the limit was
/// passed, and that number changes with every line added above it.
fn without_line_number(message: &str) -> String {
    let before_number = "The decision at line ";
    let Some((start, rest)) = message.split_once(before_number) else {
        return message.to_string();
    };
    let rest = rest.trim_start_matches(|character: char| character.is_ascii_digit());
    format!("{start}{before_number}…{rest}")
}

/// FNV-1a with 64 bits. Baselines are kept for years, and Rust's own hasher may
/// give other results in its next version.
pub fn hash(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::hash;
    use super::without_line_number;

    #[test]
    fn the_hash_never_changes() {
        // From the list of test values by the authors of FNV.
        assert_eq!(hash(""), "cbf29ce484222325");
        assert_eq!(hash("foobar"), "85944171f73967e8");
    }

    #[test]
    fn only_the_number_of_the_line_is_left_out() {
        let message = "Complexity is 136. The decision at line 864 pushed it over the limit.";
        assert_eq!(
            without_line_number(message),
            "Complexity is 136. The decision at line … pushed it over the limit."
        );
        assert_eq!(without_line_number("Line 5 is wrong"), "Line 5 is wrong");
    }
}

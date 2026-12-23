//! Finds the line of code to show with a finding.

use crate::core::report::CodeLine;

/// The line that holds `start`, with the part up to `end` marked. Both are in
/// bytes from the start of the file. They can lie past its end: some of
/// Shopify's rules do that on purpose, and the file can have changed since.
pub fn code_line(source: &str, start: usize, end: usize) -> CodeLine {
    // This also brings an offset past the end back to the end.
    let start = source.floor_char_boundary(start);
    let end = source.floor_char_boundary(end).max(start);

    let line_start = source[..start].rfind('\n').map_or(0, |newline| newline + 1);
    // After the last line break there's no line left, only an empty one.
    let text = source[line_start..].lines().next().unwrap_or("");

    // The marked part can go on over more lines than the one shown.
    let marked_start = (start - line_start).min(text.len());
    let marked_end = (end - line_start).min(text.len());
    CodeLine {
        text: text.to_string(),
        marked: marked_start..marked_end,
    }
}

#[cfg(test)]
mod tests {
    use super::code_line;

    #[test]
    fn shows_only_the_first_line_of_a_long_range() {
        let source = "one\r\ntwo three\r\nfour";
        let start = source.find("three").unwrap();
        let line = code_line(source, start, source.len());
        assert_eq!(line.text, "two three");
        assert_eq!(&line.text[line.marked], "three");
    }

    #[test]
    fn offsets_past_the_end_mean_the_end() {
        let line = code_line("one\ntwo", 5, usize::MAX);
        assert_eq!((line.text.as_str(), line.marked), ("two", 1..3));
        let line = code_line("one\ntwo", 40, 50);
        assert_eq!((line.text.as_str(), line.marked), ("two", 3..3));
        let line = code_line("", 0, 1);
        assert_eq!((line.text.as_str(), line.marked), ("", 0..0));
    }
}

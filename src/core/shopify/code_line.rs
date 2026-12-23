//! Finds the line of code to show with a finding, and all those to know it by.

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
        all_lines: all_lines(&source[line_start..], end - line_start),
    }
}

/// The lines up to `end`. Many of Shopify's rules mark only the bracket that opens an
/// object, which says nothing about it, so then two lines with a word are added.
fn all_lines(source: &str, end: usize) -> String {
    let lines: Vec<&str> = source.lines().map(str::trim).collect();
    let marked = source[..end].lines().count().max(1).min(lines.len());
    let mut count = marked;
    if !lines[..marked].iter().any(|line| has_word(line)) {
        count += count_up_to_second_word(&lines[marked..]);
    }
    let mut lines = lines[..count].to_vec();
    lines.retain(|line| !line.is_empty());
    lines.join("\n")
}

/// How many lines it takes to have two with a word, or all when there are fewer.
fn count_up_to_second_word(lines: &[&str]) -> usize {
    let mut with_a_word = 0;
    for (index, line) in lines.iter().enumerate() {
        if has_word(line) {
            with_a_word += 1;
        }
        if with_a_word == 2 {
            return index + 1;
        }
    }
    lines.len()
}

fn has_word(line: &str) -> bool {
    line.contains(char::is_alphanumeric)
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
    fn code_is_known_by_all_of_its_lines_or_the_next_two_with_a_word() {
        let source = "<img\r\n\n  src=\"a\">\n<p>\n{\n  \"id\": 1,\n  },\n  \"b\": 2\n}";
        let lines_of = |code: &str| {
            let start = source.find(code).unwrap();
            code_line(source, start, start + code.len()).all_lines
        };
        assert_eq!(lines_of("<img\r\n\n  src=\"a\">\n"), "<img\nsrc=\"a\">");
        assert_eq!(lines_of("src"), "src=\"a\">");
        assert_eq!(lines_of("{"), "{\n\"id\": 1,\n},\n\"b\": 2");
        assert_eq!(lines_of("}"), "},\n\"b\": 2\n}");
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

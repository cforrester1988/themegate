//! Turns the byte offsets of Shopify's library into the places that editors show.

use std::ops::Range;

use crate::core::report::CodeLine;
use crate::core::report::Position;

/// `line` counts from 0 and `offset` is in bytes from the start of the file, as
/// Shopify's library gives them.
pub fn to_position(source: &str, line: usize, offset: usize) -> Position {
    let start = line_start(source, offset);
    let before = source.get(start..offset).unwrap_or_default();
    Position {
        line: line + 1,
        column: before.encode_utf16().count() + 1,
    }
}

/// The line where `range` starts, with the part of the range that is on it.
pub fn code_line(source: &str, range: Range<usize>) -> CodeLine {
    let start = line_start(source, range.start);
    let rest = source.get(start..).unwrap_or_default();
    let text = rest.lines().next().unwrap_or_default();

    // A range can start at a line's end and go on over many lines.
    let marked_start = (range.start - start).min(text.len());
    let marked_end = (range.end - start).min(text.len());
    CodeLine {
        text: text.to_string(),
        marked: marked_start..marked_end,
    }
}

/// Where the line that holds `offset` starts, in bytes.
fn line_start(source: &str, offset: usize) -> usize {
    let before = source.get(..offset).unwrap_or_default();
    before.rfind('\n').map_or(0, |newline| newline + 1)
}

#[cfg(test)]
mod tests {
    use super::code_line;
    use super::to_position;

    #[test]
    fn columns_count_like_vs_code() {
        // In bytes `é` is 2 and the emoji 4, in VS Code's columns 1 and 2.
        let source = "first\né🙂 {{ x }}\n";
        let offset = source.find("x").unwrap();
        let position = to_position(source, 1, offset);
        assert_eq!((position.line, position.column), (2, 8));
    }

    #[test]
    fn code_line_is_the_first_line_of_a_long_range() {
        let source = "one\r\ntwo three\r\nfour";
        let start = source.find("three").unwrap();
        let line = code_line(source, start..source.len());
        assert_eq!(line.text, "two three");
        assert_eq!(&line.text[line.marked], "three");
    }

    #[test]
    fn a_file_that_changed_meanwhile_has_no_code_line() {
        let line = code_line("short", 40..50);
        assert_eq!((line.text.as_str(), line.marked), ("short", 5..5));
    }
}

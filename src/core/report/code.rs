//! The code of a finding: the line to show with it, and all those to know it by.

use std::ops::Range;
use std::rc::Rc;

/// A piece of code in a file. It shares the text of the whole file and copies nothing.
/// A page builder can write a file as one line, and with a copy of that line in each
/// finding, a theme with thousands of them took gigabytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Code {
    pub(super) file_text: Rc<str>,
    pub(super) start: usize,
    pub(super) end: usize,
}

impl Code {
    /// Both offsets are in bytes from the start of the file. They can lie past its end:
    /// some of Shopify's rules do that on purpose, and the file can have changed since.
    pub fn new(file_text: &Rc<str>, start: usize, end: usize) -> Code {
        // This also brings an offset past the end back to the end.
        let start = file_text.floor_char_boundary(start);
        let end = file_text.floor_char_boundary(end).max(start);
        Code {
            file_text: Rc::clone(file_text),
            start,
            end,
        }
    }

    /// The whole line in which the code starts.
    pub fn first_line(&self) -> &str {
        // After the last line break there's no line left, only an empty one.
        let from_line_start = &self.file_text[self.line_start()..];
        from_line_start.lines().next().unwrap_or("")
    }

    /// Which bytes of the first line belong to the code. Any later lines aren't in it.
    pub fn marked(&self) -> Range<usize> {
        let line_start = self.line_start();
        let line_length = self.first_line().len();
        let marked_start = (self.start - line_start).min(line_length);
        let marked_end = (self.end - line_start).min(line_length);
        marked_start..marked_end
    }

    /// What tells this code from other code: every line of it, also those after the
    /// first, without the spaces at both ends of each.
    pub fn all_lines(&self) -> String {
        let line_start = self.line_start();
        lines_until(&self.file_text[line_start..], self.end - line_start)
    }

    fn line_start(&self) -> usize {
        let before = &self.file_text[..self.start];
        before.rfind('\n').map_or(0, |newline| newline + 1)
    }
}

/// The lines up to `end`. Many of Shopify's rules mark only the bracket that opens an
/// object, which says nothing about it, so then two lines with a word are added.
fn lines_until(source: &str, end: usize) -> String {
    // Reading on to the end of the file would take most of the time of a whole run.
    let marked = source[..end].lines().count().max(1);
    let mut lines: Vec<&str> = source.lines().take(marked).map(str::trim).collect();
    if !lines.iter().any(|line| has_word(line)) {
        let mut with_a_word = 0;
        for line in source.lines().skip(marked).map(str::trim) {
            lines.push(line);
            with_a_word += usize::from(has_word(line));
            if with_a_word == 2 {
                break;
            }
        }
    }
    lines.retain(|line| !line.is_empty());
    lines.join("\n")
}

fn has_word(line: &str) -> bool {
    line.contains(char::is_alphanumeric)
}

#[cfg(test)]
mod tests {
    use super::Code;

    #[test]
    fn shows_only_the_first_line_of_a_long_range() {
        let source = "one\r\ntwo three\r\nfour";
        let start = source.find("three").unwrap();
        let code = Code::new(&source.into(), start, source.len());
        assert_eq!(code.first_line(), "two three");
        assert_eq!(&code.first_line()[code.marked()], "three");
    }

    #[test]
    fn code_is_known_by_all_of_its_lines_or_the_next_two_with_a_word() {
        let source = "<img\r\n\n  src=\"a\">\n<p>\n{\n  \"id\": 1,\n  },\n  \"b\": 2\n}";
        let lines_of = |code: &str| {
            let start = source.find(code).unwrap();
            Code::new(&source.into(), start, start + code.len()).all_lines()
        };
        assert_eq!(lines_of("<img\r\n\n  src=\"a\">\n"), "<img\nsrc=\"a\">");
        assert_eq!(lines_of("src"), "src=\"a\">");
        assert_eq!(lines_of("{"), "{\n\"id\": 1,\n},\n\"b\": 2");
        assert_eq!(lines_of("}"), "},\n\"b\": 2\n}");
    }

    #[test]
    fn offsets_past_the_end_mean_the_end() {
        let code = Code::new(&"one\ntwo".into(), 5, usize::MAX);
        assert_eq!((code.first_line(), code.marked()), ("two", 1..3));
        let code = Code::new(&"one\ntwo".into(), 40, 50);
        assert_eq!((code.first_line(), code.marked()), ("two", 3..3));
        let code = Code::new(&"".into(), 0, 1);
        assert_eq!((code.first_line(), code.marked()), ("", 0..0));
    }
}

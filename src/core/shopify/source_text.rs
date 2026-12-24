//! The text of one file, and where in it something is.

use std::rc::Rc;

use crate::core::report::Place;
use crate::core::report::Position;
use crate::core::report::code::Code;

pub struct SourceText {
    pub path: String,
    /// Shared with every place in the file.
    pub text: Rc<str>,
    /// Where each line starts, in bytes from the start of the file.
    line_starts: Vec<usize>,
    /// Counting the characters of a line for each place in it is slow in a line of 200 KB, and
    /// some themes have those. So this has the end of each character outside ASCII, and by how
    /// much the file up to there is longer in bytes than in columns.
    longer_by: Vec<(usize, usize)>,
}

impl SourceText {
    pub fn new(path: &str, text: String) -> SourceText {
        let mut line_starts = vec![0];
        line_starts.extend(text.match_indices('\n').map(|(newline, _)| newline + 1));
        let mut longer_by = Vec::new();
        let mut total = 0;
        for (start, character) in text.char_indices().filter(|(_, c)| !c.is_ascii()) {
            total += character.len_utf8() - character.len_utf16();
            longer_by.push((start + character.len_utf8(), total));
        }
        SourceText {
            path: path.to_string(),
            text: text.into(),
            line_starts,
            longer_by,
        }
    }

    /// The place between two offsets, both in bytes from the start of the file.
    pub fn place(&self, start: usize, end: usize) -> Place {
        Place {
            path: self.path.clone(),
            start: self.position(start),
            end: self.position(end),
            code: Code::new(&self.text, start, end),
        }
    }

    pub fn position(&self, offset: usize) -> Position {
        // This also brings an offset past the end back to the end.
        let offset = self.text.floor_char_boundary(offset);
        // The first line starts at 0, so at least one line starts at or before the offset.
        let line = self.line_starts.partition_point(|start| *start <= offset);
        let line_start = self.line_starts[line - 1];
        Position {
            line,
            column: self.columns_before(offset) - self.columns_before(line_start) + 1,
        }
    }

    /// The length of the text before the offset, counted as editors count columns.
    fn columns_before(&self, offset: usize) -> usize {
        let characters = self.longer_by.partition_point(|(end, _)| *end <= offset);
        let longer_by = match characters {
            0 => 0,
            count => self.longer_by[count - 1].1,
        };
        offset - longer_by
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_count_as_in_an_editor() {
        // `é` has 2 bytes and 1 column, `€` 3 and 1, `😀` 4 and 2.
        let source = SourceText::new("a.liquid", "aé€😀b\n\n😀é".to_string());
        let places = [0, 1, 3, 6, 10, 11, 12, 13, 17, 19, 99].map(|offset| {
            let place = source.position(offset);
            (place.line, place.column)
        });
        let expected = [
            (1, 1),
            (1, 2),
            (1, 3),
            (1, 4),
            (1, 6),
            (1, 7),
            (2, 1),
            (3, 1),
            (3, 3),
            (3, 4),
            (3, 4),
        ];
        assert_eq!(places, expected);
        // In the middle of a character, it's the start of it.
        assert_eq!(source.position(8).column, 4);
    }
}

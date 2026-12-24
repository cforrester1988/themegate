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
}

impl SourceText {
    pub fn new(path: &str, text: String) -> SourceText {
        let mut line_starts = vec![0];
        line_starts.extend(text.match_indices('\n').map(|(newline, _)| newline + 1));
        SourceText {
            path: path.to_string(),
            text: text.into(),
            line_starts,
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
            column: self.text[line_start..offset].encode_utf16().count() + 1,
        }
    }
}

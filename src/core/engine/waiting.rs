//! The renders that wait for an engine. Several engines take from the same list, so one that
//! gets a slow render simply takes fewer.

use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

pub struct Waiting {
    /// Each render as the line that Ruby reads, with its place in the caller's list.
    lines: Vec<(usize, Vec<u8>)>,
    /// How many are taken.
    taken: AtomicUsize,
}

impl Waiting {
    pub fn new(lines: Vec<Vec<u8>>) -> Waiting {
        Waiting {
            lines: lines.into_iter().enumerate().collect(),
            taken: AtomicUsize::new(0),
        }
    }

    /// A list with only this one of them, taken before or not.
    pub fn only(&self, index: usize) -> Waiting {
        let lines = self.lines.iter().filter(|(place, _)| *place == index);
        Waiting {
            lines: lines.cloned().collect(),
            taken: AtomicUsize::new(0),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.taken.load(Ordering::Relaxed) >= self.lines.len()
    }

    /// The next one. No two callers get the same.
    pub fn take(&self) -> Option<(usize, Vec<u8>)> {
        let next = self.taken.fetch_add(1, Ordering::Relaxed);
        self.lines.get(next).cloned()
    }
}

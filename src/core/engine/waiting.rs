//! The renders that wait for an engine. Several engines take from the same list, so one that
//! gets a slow render simply takes fewer.
//!
//! An engine parses each file when it first needs it. So one that has rendered the header of a
//! page takes the headers of the other pages next, and other engines begin with other files.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;

/// One render for an engine.
#[derive(Clone)]
pub struct Task {
    /// Its place in the caller's list.
    pub index: usize,
    /// The file to render, such as `sections/header`.
    pub file: String,
    /// What Ruby reads.
    pub line: Vec<u8>,
}

pub struct Waiting {
    tasks: Vec<Task>,
    progress: Mutex<Progress>,
}

struct Progress {
    /// The places in `tasks` of those that nobody has taken yet.
    left: Vec<usize>,
    /// The files that an engine has taken a render of.
    begun: HashSet<String>,
}

impl Waiting {
    pub fn new(tasks: Vec<Task>) -> Waiting {
        let progress = Progress {
            left: (0..tasks.len()).collect(),
            begun: HashSet::new(),
        };
        Waiting {
            tasks,
            progress: Mutex::new(progress),
        }
    }

    /// A list with only this one of them, taken before or not.
    pub fn only(&self, index: usize) -> Waiting {
        let tasks = self.tasks.iter().filter(|task| task.index == index);
        Waiting::new(tasks.cloned().collect())
    }

    pub fn is_empty(&self) -> bool {
        self.progress().left.is_empty()
    }

    /// The next one for an engine whose last render was the one with the index `last`: the
    /// same file for another page, or else a file that no engine has begun with, or else the
    /// first that's left. No two callers get the same.
    pub fn take(&self, last: Option<usize>) -> Option<Task> {
        let mut progress = self.progress();
        let last_task = self.tasks.iter().find(|task| Some(task.index) == last);
        let last_file = last_task.map(|task| &task.file);

        let mut left = progress.left.iter();
        let same_file = left.position(|place| Some(&self.tasks[*place].file) == last_file);
        let mut left = progress.left.iter();
        let new_file = left.position(|place| !progress.begun.contains(&self.tasks[*place].file));

        let next = same_file.or(new_file).unwrap_or(0);
        if next >= progress.left.len() {
            return None;
        }
        let task = self.tasks[progress.left.remove(next)].clone();
        progress.begun.insert(task.file.clone());
        Some(task)
    }

    fn progress(&self) -> MutexGuard<'_, Progress> {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

//! Ends gate when the program that started it is gone.

use std::os::unix::process::parent_id;
use std::process::exit;
use std::thread;
use std::time::Duration;

const BETWEEN_LOOKS: Duration = Duration::from_millis(500);

/// A program that is killed can't tell those it started. But the system then gives them another
/// parent, so a new parent means that the old one is gone. This looks for it beside the work,
/// because a run or a look at a slow drive can't be interrupted.
pub fn end_with_starter() {
    let starter = parent_id();
    thread::spawn(move || {
        while parent_id() == starter {
            thread::sleep(BETWEEN_LOOKS);
        }
        // Not 0 or 1, which stand for a finished run.
        exit(2);
    });
}

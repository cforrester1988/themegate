//! Keeps track of the files that a run reads: which of them changed, and since when.

use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use crate::core::watch::look::Look;
use crate::core::watch::places::Places;

const SHORTEST_REST: Duration = Duration::from_millis(200);
/// A large theme takes 4 ms to look at. Resting this many times as long keeps gate below 2% of
/// one core while nothing happens.
const REST_PER_LOOK: u32 = 70;
/// But a rest is never longer than this, unless the look itself was.
const LONGEST_REST: Duration = Duration::from_millis(400);
/// Files saved within this time of each other belong together.
const QUIET: Duration = Duration::from_millis(100);
/// Longer silence would look like a save without mistakes.
const LONGEST_WAIT: Duration = Duration::from_secs(10);

pub struct WatchedFiles {
    /// What the user asked to check.
    path: PathBuf,
    uses_baseline: bool,
    places: Places,
    last_look: Look,
    next_look: Instant,
    /// The files that changed and that no result has named yet.
    changed: BTreeSet<String>,
    /// When the first of them did.
    changing_since: Option<Instant>,
    /// Whether `waited_too_long` has said so since then.
    has_said_too_long: bool,
}

impl WatchedFiles {
    pub fn new(path: &Path, uses_baseline: bool) -> WatchedFiles {
        let (places, last_look) = look_everywhere(path, uses_baseline);
        WatchedFiles {
            path: path.to_path_buf(),
            uses_baseline,
            places,
            last_look,
            next_look: Instant::now() + SHORTEST_REST,
            changed: BTreeSet::new(),
            changing_since: None,
            has_said_too_long: false,
        }
    }

    /// Looks now. Says whether something changed since the look before.
    pub fn look(&mut self) -> bool {
        let start = Instant::now();
        let look = Look::at(&self.places);
        self.next_look = Instant::now() + rest_after(start.elapsed());
        let differences = look.differences(&self.last_look);
        if differences.is_empty() {
            return false;
        }
        let names = differences.iter().map(|path| self.places.name_of(path));
        self.changed.extend(names);
        self.changing_since.get_or_insert(start);

        self.last_look = look;
        // The change can lead to other files, as a new name under `extends` does.
        let places = Places::of(&self.path, self.uses_baseline);
        if places != self.places {
            (self.places, self.last_look) = look_everywhere(&self.path, self.uses_baseline);
        }
        true
    }

    /// The same as `look` for a run to ask as often as it likes: between two looks it says no.
    pub fn have_changed(&mut self) -> bool {
        Instant::now() >= self.next_look && self.look()
    }

    pub fn wait_for_change(&mut self) {
        while !self.have_changed() {
            thread::sleep(self.next_look.saturating_duration_since(Instant::now()));
        }
    }

    /// Says whether nothing changed for long enough to begin a run.
    pub fn stay_quiet(&mut self) -> bool {
        thread::sleep(QUIET);
        !self.look()
    }

    pub fn changed(&self) -> Vec<String> {
        self.changed.iter().cloned().collect()
    }

    /// Whether changes have waited for a result for so long that the user should hear why. Says
    /// yes only once until there's a result.
    pub fn waited_too_long(&mut self) -> bool {
        let since = self.changing_since;
        let is_too_long = since.is_some_and(|since| since.elapsed() >= LONGEST_WAIT);
        let is_news = is_too_long && !self.has_said_too_long;
        self.has_said_too_long |= is_too_long;
        is_news
    }

    /// After a result that covers all of them.
    pub fn forget_changes(&mut self) {
        self.changed.clear();
        self.changing_since = None;
        self.has_said_too_long = false;
    }
}

/// Where a look is slow, as on a network drive, gate rests as long as it looked.
fn rest_after(look: Duration) -> Duration {
    let rest = look * REST_PER_LOOK;
    rest.clamp(SHORTEST_REST, LONGEST_REST).max(look)
}

/// Finds the places again after the look. When they aren't the same, a file that leads to them
/// changed in between, and the look can have missed something.
fn look_everywhere(path: &Path, uses_baseline: bool) -> (Places, Look) {
    loop {
        let places = Places::of(path, uses_baseline);
        let look = Look::at(&places);
        if Places::of(path, uses_baseline) == places {
            return (places, look);
        }
    }
}

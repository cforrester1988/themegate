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
/// A large theme takes 4 to 8 ms to look at. Resting this many times as long keeps gate below 2% of
/// one core while nothing happens.
const REST_PER_LOOK: u32 = 70;
/// But a rest is never longer than this, unless the look itself was.
const LONGEST_REST: Duration = Duration::from_millis(500);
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
    changed: BTreeSet<PathBuf>,
    /// When the first of them did.
    changing_since: Option<Instant>,
    /// Whether the user has heard since then that it takes long.
    has_told_user: bool,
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
            has_told_user: false,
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
        self.changed.extend(differences);
        self.changing_since.get_or_insert(start);
        self.last_look = look;
        self.follow_to_other_places();
        true
    }

    /// The change can lead to other files, as a new name under `extends` does. Those count as
    /// changed too: they can have been saved together with it.
    fn follow_to_other_places(&mut self) {
        let places = Places::of(&self.path, self.uses_baseline);
        if places == self.places {
            return;
        }
        let (places, look) = look_everywhere(&self.path, self.uses_baseline);
        let mut differences = look.differences(&self.last_look);
        // A run doesn't read the others any more, and that's all that changed about them.
        differences.retain(|path| look.covers(path) || !path.exists());
        self.changed.extend(differences);
        self.places = places;
        self.last_look = look;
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

    /// Sorted, with the paths as the findings have them. A folder is among them only when that's
    /// all there is to say, not beside the files in it.
    pub fn changed(&self) -> Vec<String> {
        let mut names = BTreeSet::new();
        for path in &self.changed {
            // What's in a folder comes right after it.
            let mut from_here = self.changed.range(path.clone()..);
            let next = from_here.nth(1);
            if !next.is_some_and(|next| next.starts_with(path)) {
                names.insert(self.places.name_of(path));
            }
        }
        names.into_iter().collect()
    }

    /// Whether changes have waited for a result for so long that the user should hear why.
    pub fn should_tell_user(&self) -> bool {
        let since = self.changing_since;
        let is_too_long = since.is_some_and(|since| since.elapsed() >= LONGEST_WAIT);
        is_too_long && !self.has_told_user
    }

    /// Once is enough until there's a result.
    pub fn remember_user_was_told(&mut self) {
        self.has_told_user = true;
    }

    /// After a result that covers all of them.
    pub fn forget_changes(&mut self) {
        self.changed.clear();
        self.changing_since = None;
        self.has_told_user = false;
    }
}

/// Where a look is slow, as on a network drive, gate rests as long as it looked.
fn rest_after(look: Duration) -> Duration {
    let rest = look * REST_PER_LOOK;
    rest.clamp(SHORTEST_REST, LONGEST_REST).max(look)
}

/// A first look at all places, which doesn't compare with an earlier one. It finds the places
/// again afterwards: when they aren't the same, a file that leads to them changed in between, and
/// the look can have missed something.
fn look_everywhere(path: &Path, uses_baseline: bool) -> (Places, Look) {
    loop {
        let places = Places::of(path, uses_baseline);
        let look = Look::at(&places);
        if Places::of(path, uses_baseline) == places {
            return (places, look);
        }
    }
}

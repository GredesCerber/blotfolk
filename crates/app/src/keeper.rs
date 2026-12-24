//! When the app writes down what it remembers: soon after a change, not on every frame, and
//! once more when it closes. What it remembers and how is in `memory.rs`.

use std::time::{Duration, Instant};

use guild_core::experience::Past;
use guild_kit::Lang;

use crate::fit::Place;
use crate::memory::{Kept, Memory, Trouble};

/// Changes that come together are written together.
const SOON: Duration = Duration::from_secs(2);
/// The same for runs: they end all the time, and are on disk for weeks anyway.
const CALMLY: Duration = Duration::from_secs(30);
/// When it could not be written.
const LATER: Duration = Duration::from_secs(60);

pub struct Keeper {
    memory: Memory,
    kept: Kept,
    /// World and language on screen. What the command line asked for is not a choice.
    shown: (usize, Lang),
    due: Option<Instant>,
    /// The person knows that nothing is saved.
    is_told: bool,
}

impl Keeper {
    /// `trouble` is what opening the memory told.
    pub fn new(memory: Memory, kept: Kept, shown: (usize, Lang), trouble: Option<Trouble>) -> Self {
        Self {
            memory,
            kept,
            shown,
            // The parts rescued from a damaged file are in no file now.
            due: (trouble == Some(Trouble::Damaged)).then(Instant::now),
            is_told: false,
        }
    }

    pub fn window(&self) -> Option<Place> {
        self.kept.window
    }

    /// Notices that the person switched the world or the language.
    pub fn look(&mut self, shown: (usize, Lang), now: Instant) {
        if self.shown.0 != shown.0 {
            self.kept.world = Some(shown.0);
            self.write_soon(now);
        }
        if self.shown.1 != shown.1 {
            self.kept.lang = Some(shown.1);
            self.write_soon(now);
        }
        self.shown = shown;
    }

    pub fn count(&mut self, past: Past, now: Instant) {
        if self.kept.past != past {
            self.kept.past = past;
            self.write_by(now + CALMLY);
        }
    }

    /// A window that is being moved is not written down on the way, only with something else,
    /// when it is left or closed.
    pub fn place(&mut self, place: Place) {
        self.kept.window = Some(place);
    }

    pub fn write_soon(&mut self, now: Instant) {
        self.write_by(now + SOON);
    }

    fn write_by(&mut self, at: Instant) {
        self.due = Some(self.due.map_or(at, |due| due.min(at)));
    }

    /// Writes if it is time to. Returns trouble the person does not know yet.
    pub fn tick(&mut self, now: Instant) -> Option<Trouble> {
        self.due.filter(|due| now >= *due)?;
        self.save(now)
    }

    pub fn save(&mut self, now: Instant) -> Option<Trouble> {
        self.due = None;
        let trouble = self.memory.save(&self.kept).err()?;
        if trouble == Trouble::NoAccess {
            self.due = Some(now + LATER);
        }
        (!std::mem::replace(&mut self.is_told, true)).then_some(trouble)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const START: (usize, Lang) = (1, Lang::Ru);

    fn open(folder: &Path) -> (Keeper, Option<Trouble>) {
        let (memory, kept, trouble) = Memory::open(folder);
        (Keeper::new(memory, kept, START, trouble), trouble)
    }

    fn kept(folder: &Path) -> Kept {
        Memory::open(folder).1
    }

    fn place(x: i32) -> Place {
        Place {
            x,
            y: 0,
            width: 1280,
            height: 720,
            is_maximized: false,
        }
    }

    #[test]
    fn only_a_choice_of_the_person_is_remembered() {
        let dir = tempfile::tempdir().unwrap();
        let (mut keeper, _) = open(dir.path());
        let now = Instant::now();
        keeper.look(START, now);
        assert_eq!(keeper.tick(now + LATER), None);
        assert_eq!(kept(dir.path()), Kept::default(), "started with --world");
        keeper.look((0, Lang::Ru), now);
        keeper.tick(now);
        assert_eq!(kept(dir.path()), Kept::default(), "not at once");
        keeper.tick(now + SOON);
        let expected = Kept {
            world: Some(0),
            ..Kept::default()
        };
        assert_eq!(kept(dir.path()), expected, "the language was not touched");
    }

    #[test]
    fn a_moved_window_is_written_when_it_closes() {
        let dir = tempfile::tempdir().unwrap();
        let (mut keeper, _) = open(dir.path());
        let now = Instant::now();
        for x in 0..100 {
            keeper.place(place(x));
            keeper.tick(now + LATER);
        }
        assert!(!dir.path().join("klyaksiki.json").exists());
        assert_eq!(keeper.save(now), None);
        assert_eq!(kept(dir.path()).window, Some(place(99)));
    }

    #[test]
    fn runs_are_written_now_and_then_and_a_choice_soon() {
        let dir = tempfile::tempdir().unwrap();
        let (mut keeper, _) = open(dir.path());
        let runs = |n| Past::from([(20_800, [n; 8])]);
        let start = Instant::now();
        let file = dir.path().join("klyaksiki.json");
        for second in 0..29 {
            let now = start + Duration::from_secs(second);
            keeper.count(runs(second as u32 + 1), now);
            keeper.tick(now);
            assert!(!file.exists(), "second {second}");
        }
        keeper.tick(start + CALMLY);
        assert_eq!(kept(dir.path()).past, runs(29));
        // Whatever comes first takes everything with it.
        let now = start + CALMLY + SOON;
        keeper.count(runs(40), now);
        keeper.look((0, Lang::Ru), now);
        keeper.tick(now + SOON);
        let all = kept(dir.path());
        assert_eq!((all.world, all.past), (Some(0), runs(40)));
    }

    #[test]
    fn trouble_is_told_once_and_ends_by_itself() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("Klyaksiki");
        let (mut keeper, trouble) = open(&folder);
        assert_eq!(trouble, None);
        std::fs::write(&folder, "").unwrap();
        let now = Instant::now();
        keeper.place(place(5));
        keeper.write_soon(now);
        assert_eq!(keeper.tick(now + SOON), Some(Trouble::NoAccess));
        let again = now + SOON + LATER;
        assert_eq!(keeper.tick(again), None, "told already");
        std::fs::remove_file(&folder).unwrap();
        assert_eq!(keeper.tick(again + LATER), None);
        assert_eq!(kept(&folder).window, Some(place(5)));
    }

    #[test]
    fn what_was_rescued_is_written_without_waiting_for_a_change() {
        let dir = tempfile::tempdir().unwrap();
        let text = r#"{"world": 5, "runs": {"2026-12-20": {"maker": 4}}}"#;
        std::fs::write(dir.path().join("klyaksiki.json"), text).unwrap();
        let (mut keeper, trouble) = open(dir.path());
        assert_eq!(trouble, Some(Trouble::Damaged));
        assert_eq!(keeper.tick(Instant::now()), None);
        let runs: u32 = kept(dir.path()).past.values().flatten().sum();
        assert_eq!(runs, 4);
    }
}

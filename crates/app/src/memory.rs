//! What the app remembers between two starts: one small file of its own with the last world
//! and language, the place of the window and the number of good runs of every day, because
//! Claude Code deletes old transcripts. Numbers only, no names of projects or chats.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use guild_core::event::{Day, Role};
use guild_core::experience::{Past, merge};
use guild_kit::Lang;
use serde_json::{Map, Value, json};

use crate::args::WORLDS;
use crate::fit::Place;

/// The version of the file. A file of a later one is read, but never written.
const VERSION: u64 = 1;
const NAME: &str = "klyaksiki.json";
/// Whatever is larger was not written by this app.
const MOST: u64 = 1024 * 1024;
/// Nobody has more good runs of one role in a day.
const MOST_RUNS: u64 = 100_000;
/// From 2020, when there was no Claude Code yet, to 2099. The clock of the computer may be
/// wrong, so "today" is no limit.
const DAYS: std::ops::RangeInclusive<Day> = 18_262..=47_481;
/// Nobody writes a small file for so long.
const OLD: Duration = Duration::from_secs(600);
/// Names of the roles in the file, in the order of [`Role::ALL`]. They never change.
const ROLES: [&str; Role::ALL.len()] = [
    "scout", "reader", "advisor", "reviewer", "fixer", "maker", "planner", "other",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub world: Option<usize>,
    pub lang: Option<Lang>,
    pub window: Option<Place>,
    pub past: Past,
}

/// Why something is not remembered. The words for the person are in `text.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The file was damaged. It is set aside, and a new one is begun.
    Damaged,
    /// Written by a later version of the app: it stays as it is.
    Later,
    /// The file or its folder cannot be read or written.
    NoAccess,
}

pub struct Memory {
    file: PathBuf,
    /// It must not be written in this session.
    is_shut: bool,
    /// What was asked to be saved last.
    saved: Kept,
}

/// The folder of the app. It belongs to this computer, like the transcripts and the screen;
/// the roaming one may lie on a network.
pub fn folder() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let base = if cfg!(windows) {
        from("LOCALAPPDATA")
    } else {
        from("XDG_STATE_HOME").or_else(|| Some(from("HOME")?.join(".local").join("state")))
    };
    base.filter(|b| b.is_absolute() && crate::open::is_on_local_disk(b))
        .map(|b| b.join("Klyaksiki"))
}

enum Found {
    Nothing,
    Good(Kept),
    /// With whatever could still be understood.
    Damaged(Kept),
    Later(Kept),
}

impl Memory {
    /// Reads what is remembered.
    pub fn open(folder: &Path) -> (Memory, Kept, Option<Trouble>) {
        let file = folder.join(NAME);
        sweep(folder);
        let (kept, trouble) = match read(&file) {
            Ok(Found::Nothing) => (Kept::default(), None),
            Ok(Found::Good(kept)) => (kept, None),
            Ok(Found::Later(kept)) => (kept, Some(Trouble::Later)),
            Ok(Found::Damaged(kept)) => match set_aside(&file) {
                Ok(()) => (kept, Some(Trouble::Damaged)),
                Err(_) => (kept, Some(Trouble::NoAccess)),
            },
            Err(_) => (Kept::default(), Some(Trouble::NoAccess)),
        };
        let memory = Memory {
            file,
            is_shut: matches!(trouble, Some(Trouble::Later | Trouble::NoAccess)),
            // What was saved from a damaged file is not in a file any more.
            saved: match trouble {
                Some(Trouble::Damaged) => Kept::default(),
                _ => kept.clone(),
            },
        };
        (memory, kept, trouble)
    }

    /// Writes it down if anything is new. The old file stays whole until the new one is ready.
    pub fn save(&mut self, kept: &Kept) -> Result<(), Trouble> {
        if self.is_shut || *kept == self.saved {
            return Ok(());
        }
        let mut all = kept.clone();
        // Another window of the app may have written in the meantime.
        match read(&self.file) {
            Ok(Found::Nothing) => {}
            Ok(Found::Good(there)) => {
                merge(&mut all.past, &there.past);
                // What was not changed here may have been changed there.
                let before = &self.saved;
                if kept.world == before.world {
                    all.world = there.world.or(kept.world);
                }
                if kept.lang == before.lang {
                    all.lang = there.lang.or(kept.lang);
                }
                if kept.window == before.window {
                    all.window = there.window.or(kept.window);
                }
            }
            Ok(Found::Later(_)) => {
                self.is_shut = true;
                return Err(Trouble::Later);
            }
            Ok(Found::Damaged(there)) => {
                merge(&mut all.past, &there.past);
                set_aside(&self.file).map_err(|_| Trouble::NoAccess)?;
            }
            Err(_) => return Err(Trouble::NoAccess),
        }
        write(&self.file, &text(&all)).map_err(|_| Trouble::NoAccess)?;
        self.saved = kept.clone();
        Ok(())
    }
}

/// Unfinished files of a crash. Another window of the app may be writing one right now.
fn sweep(folder: &Path) {
    let is_left = |e: &fs::DirEntry| {
        let name = e.file_name();
        let name = name.to_str().and_then(|n| n.strip_prefix(NAME));
        let number = name.and_then(|n| n.strip_prefix('.')?.strip_suffix(".new"));
        let is_mine = number.is_some_and(|n| n.parse::<u32>().is_ok());
        let written = e.metadata().and_then(|m| m.modified()).ok();
        is_mine && written.is_some_and(|t| t.elapsed().is_ok_and(|age| age > OLD))
    };
    for left in fs::read_dir(folder).into_iter().flatten().flatten() {
        if is_left(&left) {
            // Nothing depends on it.
            let _ = fs::remove_file(left.path());
        }
    }
}

/// Keeps a damaged file for a person to look at; only the last one.
fn set_aside(file: &Path) -> io::Result<()> {
    fs::rename(file, file.with_extension("json.damaged"))
}

fn write(file: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = file.with_extension(format!("json.{}.new", std::process::id()));
    let done = File::create(&new).and_then(|mut f| {
        f.write_all(text.as_bytes())?;
        // Without this a power cut can leave an empty file under the good name.
        f.sync_all()
    });
    let done = done.and_then(|()| fs::rename(&new, file));
    if done.is_err() {
        // Nothing depends on it: it is never read.
        let _ = fs::remove_file(&new);
    }
    done
}

fn read(file: &Path) -> io::Result<Found> {
    let mut bytes = Vec::new();
    match File::open(file) {
        Ok(f) => f.take(MOST + 1).read_to_end(&mut bytes)?,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Found::Nothing),
        Err(e) => return Err(e),
    };
    if bytes.len() as u64 > MOST {
        return Ok(Found::Damaged(Kept::default()));
    }
    // Some editors put a mark before the text.
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let Ok(Value::Object(map)) = serde_json::from_slice(text) else {
        return Ok(Found::Damaged(Kept::default()));
    };
    let (kept, is_whole) = understand(&map);
    Ok(match map.get("version").map(Value::as_u64) {
        Some(Some(version)) if version > VERSION => Found::Later(kept),
        // The first files had no version; there are no other earlier ones.
        None | Some(Some(_)) if is_whole => Found::Good(kept),
        _ => Found::Damaged(kept),
    })
}

/// Takes what makes sense. False when something of the known did not.
fn understand(map: &Map<String, Value>) -> (Kept, bool) {
    let mut kept = Kept::default();
    let mut is_whole = true;
    if let Some(world) = map.get("world") {
        let name = world.as_str();
        kept.world = WORLDS.iter().position(|w| Some(*w) == name);
        is_whole &= name.is_some();
    }
    if let Some(lang) = map.get("lang") {
        kept.lang = match lang.as_str() {
            Some("ru") => Some(Lang::Ru),
            Some("en") => Some(Lang::En),
            _ => None,
        };
        is_whole &= lang.is_string();
    }
    if let Some(window) = map.get("window") {
        kept.window = place(window);
        is_whole &= kept.window.is_some();
    }
    match map.get("runs") {
        None => {}
        Some(Value::Object(days)) => {
            for (date, runs) in days {
                match (day(date), runs) {
                    (Some(day), Value::Object(runs)) => {
                        let mut counted = Default::default();
                        is_whole &= count(runs, &mut counted);
                        if DAYS.contains(&day) {
                            kept.past.insert(day, counted);
                        }
                    }
                    _ => is_whole = false,
                }
            }
        }
        Some(_) => is_whole = false,
    }
    (kept, is_whole)
}

fn count(runs: &Map<String, Value>, into: &mut [u32; Role::ALL.len()]) -> bool {
    let mut is_whole = true;
    // A name that is not known is nobody's level.
    for (name, into) in ROLES.iter().zip(into) {
        match runs.get(*name).map(Value::as_u64) {
            None => {}
            Some(Some(n)) if n <= MOST_RUNS => *into = n as u32,
            Some(_) => is_whole = false,
        }
    }
    is_whole
}

fn place(window: &Value) -> Option<Place> {
    let number = |name: &str| window.get(name)?.as_i64();
    Some(Place {
        x: number("x")?.try_into().ok()?,
        y: number("y")?.try_into().ok()?,
        width: number("width")?.try_into().ok()?,
        height: number("height")?.try_into().ok()?,
        is_maximized: window.get("maximized")?.as_bool()?,
    })
}

fn text(kept: &Kept) -> String {
    let mut map = Map::new();
    map.insert("version".into(), VERSION.into());
    if let Some(name) = kept.world.and_then(|w| WORLDS.get(w)) {
        map.insert("world".into(), (*name).into());
    }
    if let Some(lang) = kept.lang {
        let name = match lang {
            Lang::Ru => "ru",
            Lang::En => "en",
        };
        map.insert("lang".into(), name.into());
    }
    if let Some(p) = kept.window {
        let window = json!({"x": p.x, "y": p.y, "width": p.width, "height": p.height,
            "maximized": p.is_maximized});
        map.insert("window".into(), window);
    }
    let mut days = Map::new();
    for (day, counted) in kept.past.iter().filter(|(day, _)| DAYS.contains(day)) {
        let known = ROLES.iter().zip(counted).filter(|(_, runs)| **runs > 0);
        let runs: Map<String, Value> = known
            .map(|(name, runs)| ((*name).to_string(), (*runs).into()))
            .collect();
        if let (Some(date), false) = (date(*day), runs.is_empty()) {
            days.insert(date, runs.into());
        }
    }
    map.insert("runs".into(), days.into());
    let mut text = serde_json::to_string_pretty(&map).unwrap_or_default();
    text.push('\n');
    text
}

fn date(day: Day) -> Option<String> {
    let start = jiff::civil::date(1970, 1, 1);
    let days = jiff::Span::new().try_days(day).ok()?;
    Some(start.checked_add(days).ok()?.to_string())
}

fn day(date: &str) -> Option<Day> {
    let start = jiff::civil::date(1970, 1, 1);
    let date: jiff::civil::Date = date.parse().ok()?;
    Some(i64::from(date.since(start).ok()?.get_days()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = 20_811;

    fn past(day: Day, scouts: u32) -> Past {
        Past::from([(day, [scouts, 0, 0, 0, 0, 0, 0, 0])])
    }

    fn some() -> Kept {
        Kept {
            world: Some(1),
            lang: Some(Lang::En),
            window: Some(Place {
                x: -1900,
                y: 40,
                width: 1280,
                height: 720,
                is_maximized: true,
            }),
            past: past(TODAY - 1, 7),
        }
    }

    /// Opens the memory in a folder that has this file.
    fn with(text: &[u8]) -> (tempfile::TempDir, Memory, Kept, Option<Trouble>) {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(NAME), text).unwrap();
        let (memory, kept, trouble) = Memory::open(dir.path());
        (dir, memory, kept, trouble)
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn it_is_the_same_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        // The folder of the app is made when there is something to remember.
        let folder = dir.path().join("new").join("Klyaksiki");
        let (mut memory, kept, trouble) = Memory::open(&folder);
        assert_eq!((kept, trouble), (Kept::default(), None));
        assert_eq!(memory.save(&Kept::default()), Ok(()));
        assert!(!folder.exists(), "nothing to remember yet");
        assert_eq!(memory.save(&some()), Ok(()));
        assert_eq!(files(&folder), [NAME], "no leftovers");
        let (_, kept, trouble) = Memory::open(&folder);
        assert_eq!((kept, trouble), (some(), None));
        let text = fs::read_to_string(folder.join(NAME)).unwrap();
        assert!(text.contains("\"2026-12-23\""), "{text}");
    }

    #[test]
    fn nothing_new_is_not_written_again() {
        let (dir, mut memory, kept, _) = with(text(&some()).as_bytes());
        fs::remove_file(dir.path().join(NAME)).unwrap();
        assert_eq!(memory.save(&kept), Ok(()));
        assert!(files(dir.path()).is_empty());
    }

    #[test]
    fn a_damaged_file_is_set_aside_and_a_new_one_begun() {
        let good = text(&some());
        let half = &good.as_bytes()[..good.len() / 2];
        let large = vec![b' '; MOST as usize + 1];
        let bad: [&[u8]; 7] = [
            b"",
            half,
            b"\0\0\0\0",
            b"[1, 2]",
            b"\xFF\xFE{}",
            b"null",
            &large,
        ];
        for bytes in bad {
            let (dir, mut memory, kept, trouble) = with(bytes);
            assert_eq!((kept, trouble), (Kept::default(), Some(Trouble::Damaged)));
            let aside = format!("{NAME}.damaged");
            assert_eq!(files(dir.path()), [aside.as_str()]);
            assert_eq!(fs::read(dir.path().join(&aside)).unwrap(), bytes);
            assert_eq!(memory.save(&some()), Ok(()));
            assert_eq!(files(dir.path()), [NAME.to_string(), aside]);
            assert_eq!(Memory::open(dir.path()).1, some());
        }
    }

    #[test]
    fn the_good_parts_of_a_damaged_file_are_kept() {
        let text = br#"{"version": 1, "world": 7, "lang": "en", "window": {"x": 1},
            "runs": {"2026-12-20": {"scout": 3, "maker": -1}, "soon": {}, "2026-12-21": 4}}"#;
        let (dir, mut memory, kept, trouble) = with(text);
        assert_eq!(trouble, Some(Trouble::Damaged));
        let expected = Kept {
            lang: Some(Lang::En),
            past: past(TODAY - 4, 3),
            ..Kept::default()
        };
        assert_eq!(kept, expected);
        // The rescued parts are written although nothing else has changed.
        assert_eq!(memory.save(&kept), Ok(()));
        let (_, again, trouble) = Memory::open(dir.path());
        assert_eq!((again, trouble), (kept, None));
    }

    #[test]
    fn what_is_only_odd_is_no_damage() {
        // The clock of the computer was years ahead or behind; a world that is gone.
        let text = br#"{"version": 1, "world": "moon", "lang": "tlh", "runs": {
            "2031-01-01": {"scout": 5}, "1970-01-01": {"scout": 5}, "2999-01-01": {"scout": 5},
            "2026-12-20": {"cook": 9, "scout": 1}}}"#;
        let (dir, mut memory, mut kept, trouble) = with(text);
        assert_eq!((kept.world, kept.lang, trouble), (None, None, None));
        let days: Vec<u32> = kept.past.values().map(|runs| runs[0]).collect();
        assert_eq!(days, [1, 5], "only days that can be");
        // A transcript with an impossible time does not spoil the file.
        merge(&mut kept.past, &past(-3, 1));
        merge(&mut kept.past, &past(i64::MAX / 86_400_000, 1));
        assert_eq!(memory.save(&kept), Ok(()));
        let (_, again, trouble) = Memory::open(dir.path());
        let days: Vec<u32> = again.past.values().map(|runs| runs[0]).collect();
        assert_eq!((days, trouble), (vec![1, 5], None));
    }

    #[test]
    fn numbers_out_of_all_bounds_are_not_believed() {
        for n in ["100001", "4294967296", "1e300", "1.5", "\"7\""] {
            let text = format!("{{\"runs\": {{\"2026-12-20\": {{\"scout\": {n}}}}}}}");
            let (_dir, _, kept, trouble) = with(text.as_bytes());
            let runs: u32 = kept.past.values().flatten().sum();
            assert_eq!((runs, trouble), (0, Some(Trouble::Damaged)), "{n}");
        }
        let text =
            r#"{"window": {"x": 9999999999, "y": 0, "width": 9, "height": 9, "maximized": false}}"#;
        assert_eq!(with(text.as_bytes()).2.window, None);
    }

    #[test]
    fn a_file_of_an_earlier_version_is_read_and_renewed() {
        for version in ["", "\"version\": 0,"] {
            let text = format!(
                "\u{feff}{{{version} \"world\": \"dnd\", \"runs\": {{\"2026-12-20\": {{\"scout\": 3}}}}}}"
            );
            let (dir, mut memory, mut kept, trouble) = with(text.as_bytes());
            assert_eq!((kept.world, trouble), (Some(1), None));
            assert_eq!(kept.past, past(TODAY - 4, 3));
            kept.lang = Some(Lang::Ru);
            assert_eq!(memory.save(&kept), Ok(()));
            assert_eq!(files(dir.path()), [NAME], "it was not damaged");
            let text = fs::read_to_string(dir.path().join(NAME)).unwrap();
            assert!(text.contains("\"version\": 1"), "{text}");
            assert_eq!(Memory::open(dir.path()).1, kept);
        }
    }

    #[test]
    fn a_file_of_a_later_version_is_read_but_never_changed() {
        let text = br#"{"version": 2, "world": "dnd", "lang": {"ui": "en"}, "pets": ["cat"]}"#;
        let (dir, mut memory, kept, trouble) = with(text);
        assert_eq!((kept.world, trouble), (Some(1), Some(Trouble::Later)));
        assert_eq!(memory.save(&some()), Ok(()));
        assert_eq!(files(dir.path()), [NAME]);
        assert_eq!(fs::read(dir.path().join(NAME)).unwrap(), text);
        // The same when the later version came while this one was open.
        let dir = tempfile::tempdir().unwrap();
        let (mut memory, ..) = Memory::open(dir.path());
        fs::write(dir.path().join(NAME), text).unwrap();
        assert_eq!(memory.save(&some()), Err(Trouble::Later));
        assert_eq!(memory.save(&some()), Ok(()), "told once");
        assert_eq!(fs::read(dir.path().join(NAME)).unwrap(), text);
    }

    #[test]
    fn without_access_it_goes_on_and_destroys_nothing() {
        // A folder where the file should be.
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(NAME)).unwrap();
        let (mut memory, kept, trouble) = Memory::open(dir.path());
        assert_eq!((kept, trouble), (Kept::default(), Some(Trouble::NoAccess)));
        assert_eq!(memory.save(&some()), Ok(()));
        assert_eq!(files(dir.path()), [NAME]);
        // A file where the folder should be.
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("Klyaksiki");
        let (mut memory, ..) = Memory::open(&folder);
        fs::write(&folder, "somebody's").unwrap();
        assert_eq!(memory.save(&some()), Err(Trouble::NoAccess));
        assert_eq!(fs::read(&folder).unwrap(), b"somebody's");
        // As soon as it is possible again, it is written.
        fs::remove_file(&folder).unwrap();
        assert_eq!(memory.save(&some()), Ok(()));
        assert_eq!(Memory::open(&folder).1, some());
    }

    #[test]
    fn a_locked_file_stays_whole() {
        let (dir, mut memory, mut kept, _) = with(text(&some()).as_bytes());
        let file = dir.path().join(NAME);
        let before = fs::read(&file).unwrap();
        kept.past = past(TODAY - 1, 9);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // Somebody has it open and lets others only read.
            let mut options = File::options();
            let lock = options.read(true).share_mode(1).open(&file).unwrap();
            assert_eq!(memory.save(&kept), Err(Trouble::NoAccess));
            assert_eq!(files(dir.path()), [NAME], "the unfinished one is gone");
            assert_eq!(fs::read(&file).unwrap(), before);
            drop(lock);
        }
        assert_eq!(memory.save(&kept), Ok(()));
        assert_ne!(fs::read(&file).unwrap(), before);
    }

    #[test]
    fn two_windows_of_the_app_do_not_lose_each_others_days() {
        let dir = tempfile::tempdir().unwrap();
        let (mut one, ..) = Memory::open(dir.path());
        let (mut two, ..) = Memory::open(dir.path());
        let kept = |past| Kept {
            past,
            ..Kept::default()
        };
        assert_eq!(one.save(&kept(past(TODAY - 3, 5))), Ok(()));
        assert_eq!(two.save(&kept(past(TODAY - 2, 2))), Ok(()));
        assert_eq!(one.save(&kept(past(TODAY - 3, 6))), Ok(()));
        let mut all = past(TODAY - 3, 6);
        merge(&mut all, &past(TODAY - 2, 2));
        assert_eq!(Memory::open(dir.path()).1.past, all);
    }

    #[test]
    fn each_window_of_the_app_changes_only_what_was_changed_in_it() {
        let (dir, mut one, mut first, _) = with(text(&some()).as_bytes());
        let (mut two, mut second, _) = Memory::open(dir.path());
        first.world = Some(0);
        assert_eq!(one.save(&first), Ok(()));
        second.lang = Some(Lang::Ru);
        assert_eq!(two.save(&second), Ok(()));
        let expected = Kept {
            world: Some(0),
            lang: Some(Lang::Ru),
            ..some()
        };
        assert_eq!(Memory::open(dir.path()).1, expected);
    }

    #[test]
    fn what_a_crash_left_behind_does_not_matter() {
        let (dir, mut memory, mut kept, _) = with(text(&some()).as_bytes());
        kept.world = Some(0);
        assert_eq!(memory.save(&kept), Ok(()));
        let names = ["klyaksiki.json.7.new", "klyaksiki.json.8.new", "my.new"];
        for (name, age) in names.into_iter().zip([2, 0, 2]) {
            let file = File::create(dir.path().join(name)).unwrap();
            file.set_modified(std::time::SystemTime::now() - OLD * age)
                .unwrap();
        }
        assert_eq!(Memory::open(dir.path()).1, kept);
        assert_eq!(files(dir.path()), [NAME, names[1], names[2]]);
    }

    #[test]
    fn dates_are_days() {
        assert_eq!(date(0).as_deref(), Some("1970-01-01"));
        assert_eq!(day("2020-01-01"), Some(*DAYS.start()));
        assert_eq!(day("2099-12-31"), Some(*DAYS.end()));
        assert_eq!(date(TODAY).as_deref(), Some("2026-12-24"));
        for day_now in [*DAYS.start(), TODAY, *DAYS.end()] {
            assert_eq!(date(day_now).as_deref().and_then(day), Some(day_now));
        }
        assert_eq!(day("2026-02-30"), None);
    }
}

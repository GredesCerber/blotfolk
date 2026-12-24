//! Reads a growing file line by line through one reusable buffer.

use std::fs::File;
use std::io::{self, BufRead, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use guild_core::event::Millis;

pub const CHUNK: usize = 256 * 1024;
const MIN_READ: usize = 4 * 1024;
/// Longer lines are skipped without keeping them.
const MAX_LINE: usize = 32 * 1024 * 1024;
/// How much of a line is needed to tell that it is useless.
const PREFIX: usize = 512;

/// Size and modification time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    pub size: u64,
    pub written: Millis,
}

impl Stamp {
    /// Asks the file itself: a directory listing can lag behind an open file.
    pub fn of(path: &Path) -> Option<Stamp> {
        std::fs::metadata(path).ok().map(|m| Stamp::from(&m))
    }

    pub fn from(meta: &std::fs::Metadata) -> Stamp {
        let written = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .and_then(|d| Millis::try_from(d.as_millis()).ok())
            .unwrap_or(0);
        Stamp {
            size: meta.len(),
            written,
        }
    }
}

/// A change this fresh can be followed by another one with the same time.
const FRESH: Millis = 2_000;

impl Stamp {
    /// Something may change again without changing the time: it is not to be relied on
    /// yet. By the clock of the computer, which is what files are stamped with.
    pub fn is_fresh(&self) -> bool {
        let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |d| d.as_millis() as Millis);
        (0..FRESH).contains(&(now - self.written))
    }
}

/// Where reading stopped.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cursor {
    /// Start of the first line not handed out yet.
    pos: u64,
    /// How far the file was looked at; beyond `pos` there is half a line.
    seen: u64,
    /// `pos` is inside a line that is being skipped.
    skipping: bool,
}

/// A file that is read bit by bit. It stays open in between, because a virus scanner
/// checks a changed file whenever it is opened: a second of work for a large one.
/// Opened for shared access, so nobody is kept from writing or deleting it.
#[derive(Debug, Default)]
pub struct Source {
    pub path: PathBuf,
    file: Option<File>,
    cursor: Cursor,
}

impl Source {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            ..Self::default()
        }
    }

    /// Starts `keep` bytes before the end, at the next line break.
    pub fn tail(path: PathBuf, size: u64, keep: u64) -> Self {
        let pos = size.saturating_sub(keep);
        let cursor = Cursor {
            pos,
            seen: pos,
            skipping: pos > 0,
        };
        Self {
            path,
            file: None,
            cursor,
        }
    }

    pub fn unread(&self, size: u64) -> u64 {
        size.saturating_sub(self.cursor.seen)
    }

    /// The file is shorter than what was read of it: it was written anew.
    pub fn is_beyond(&self, size: u64) -> bool {
        self.cursor.seen > size
    }

    /// Lets go of the file; the place is remembered.
    pub fn close(&mut self) {
        self.file = None;
    }
}

#[derive(Default)]
pub struct Feed {
    buf: Vec<u8>,
}

impl Feed {
    /// Hands complete lines to `on_line` until it returns false, the file ends or about
    /// `limit` bytes are read. At least one line or one chunk is passed, so a line
    /// longer than the limit cannot block the reading. Lines for which `skip` says
    /// yes (by their first bytes) are not kept. Returns the bytes read.
    pub fn pump(
        &mut self,
        source: &mut Source,
        limit: u64,
        skip: fn(&[u8]) -> bool,
        mut on_line: impl FnMut(&[u8]) -> bool,
    ) -> io::Result<u64> {
        let cur = &mut source.cursor;
        let mut file = match source.file.take() {
            Some(file) => file,
            None => File::open(&source.path)?,
        };
        file.seek(SeekFrom::Start(cur.pos))?;
        let begin = cur.pos;
        let (mut held, mut read) = (0_usize, 0_u64);
        loop {
            let want = usize::try_from(limit.saturating_sub(read))
                .unwrap_or(CHUNK)
                .clamp(MIN_READ, CHUNK);
            if self.buf.len() < held + want {
                self.buf.resize(held + want, 0);
            }
            let space = self.buf.get_mut(held..held + want).unwrap_or_default();
            let n = file.read(space)?;
            if n == 0 {
                cur.seen = cur.pos + held as u64;
                break;
            }
            read += n as u64;
            let filled = held + n;
            let data = self.buf.get(..filled).unwrap_or_default();

            let (mut start, mut from, mut stop) = (0, held, false);
            while let Some(i) = data.get(from..).and_then(newline) {
                let line = data.get(start..from + i).unwrap_or_default();
                if !cur.skipping && line.len() <= MAX_LINE && !skip(line) {
                    stop = !on_line(line);
                }
                cur.skipping = false;
                start = from + i + 1;
                from = start;
                if stop {
                    break;
                }
            }
            cur.pos += start as u64;
            cur.seen = cur.pos;
            if stop {
                break;
            }

            let rest = data.get(start..).unwrap_or_default();
            let len = rest.len();
            if cur.skipping || len > MAX_LINE || (len >= PREFIX && skip(rest)) {
                cur.skipping = true;
                cur.pos += len as u64;
                cur.seen = cur.pos;
                held = 0;
            } else {
                self.buf.copy_within(start..filled, 0);
                held = len;
            }
            if read >= limit && (held == 0 || cur.pos > begin) {
                break;
            }
        }
        // Nothing where something was expected: the file may have been replaced.
        source.file = (read > 0).then_some(file);
        Ok(read)
    }

    /// Transcript text must not stay in memory between rounds.
    pub fn wipe(&mut self) {
        self.buf.fill(0);
        self.buf.truncate(CHUNK);
        self.buf.shrink_to(2 * CHUNK);
    }
}

fn newline(bytes: &[u8]) -> Option<usize> {
    // `skip_until` on a slice is the standard library's fast byte search.
    let mut rest = bytes;
    let passed = rest.skip_until(b'\n').ok()?;
    let last = passed.checked_sub(1)?;
    (bytes.get(last) == Some(&b'\n')).then_some(last)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn lines(feed: &mut Feed, source: &mut Source, limit: u64) -> Vec<String> {
        let mut out = Vec::new();
        feed.pump(
            source,
            limit,
            |l| l.starts_with(b"SKIP"),
            |l| {
                out.push(String::from_utf8_lossy(l).into_owned());
                true
            },
        )
        .expect("the file is there");
        out
    }

    fn file(content: &[u8]) -> tempfile::NamedTempFile {
        let mut f = tempfile::NamedTempFile::new().expect("temp file");
        f.write_all(content).expect("write");
        f
    }

    #[test]
    fn half_a_line_waits_for_the_rest() {
        let mut f = file(b"one\ntw");
        let (mut feed, mut src) = (Feed::default(), Source::new(f.path().into()));
        assert_eq!(lines(&mut feed, &mut src, 1000), ["one"]);
        assert_eq!(src.unread(6), 0, "nothing more to look at yet");
        f.write_all(b"o\nthree\n").expect("write");
        assert_eq!(src.unread(14), 8);
        assert_eq!(lines(&mut feed, &mut src, 1000), ["two", "three"]);
    }

    #[test]
    fn a_skipped_line_may_span_many_chunks_and_rounds() {
        let mut content = b"a\nSKIP".to_vec();
        content.resize(3 * CHUNK, b'x');
        content.extend(b"\nb\n");
        let size = content.len() as u64;
        let f = file(&content);
        let (mut feed, mut src) = (Feed::default(), Source::new(f.path().into()));
        let mut all = Vec::new();
        let mut rounds = 0;
        while src.unread(size) > 0 {
            all.extend(lines(&mut feed, &mut src, CHUNK as u64));
            rounds += 1;
            assert!(rounds < 10, "must make progress");
        }
        assert_eq!(all, ["a", "b"]);
        assert!(rounds > 1);
        assert!(feed.buf.len() <= 2 * CHUNK, "the long line was not kept");
    }

    #[test]
    fn a_long_useful_line_is_read_even_with_a_small_limit() {
        let mut content = vec![b'y'; 2 * CHUNK];
        content.extend(b"\nend\n");
        let size = content.len() as u64;
        let f = file(&content);
        let (mut feed, mut src) = (Feed::default(), Source::new(f.path().into()));
        let mut all = Vec::new();
        for _ in 0..4 {
            if src.unread(size) > 0 {
                all.extend(lines(&mut feed, &mut src, 10));
            }
        }
        assert_eq!(all.len(), 2);
        assert_eq!(all.first().map(String::len), Some(2 * CHUNK));
    }

    #[test]
    fn a_tail_starts_at_a_line_break() {
        let f = file(b"first line\nsecond\nthird\n");
        let mut src = Source::tail(f.path().into(), 24, 10);
        let got = lines(&mut Feed::default(), &mut src, 1000);
        assert_eq!(got, ["third"]);
        let mut src = Source::tail(f.path().into(), 24, 1000);
        let got = lines(&mut Feed::default(), &mut src, 1000);
        assert_eq!(got.len(), 3);
    }

    #[test]
    fn wiping_leaves_no_text() {
        let f = file(b"a secret\n");
        let mut feed = Feed::default();
        lines(&mut feed, &mut Source::new(f.path().into()), 1000);
        feed.wipe();
        assert!(feed.buf.iter().all(|b| *b == 0));
    }
}

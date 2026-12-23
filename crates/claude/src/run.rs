//! One agent: its transcript, its meta file and what was already told about it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use guild_core::event::{AgentId, AgentIntro, ChatId, Event, EventKind, Millis, Outcome, Role};

use crate::activity::Last;
use crate::feed::{Feed, Source, Stamp};
use crate::journal::Note;
use crate::line;
use crate::meta::Meta;
use crate::names::Names;
use crate::track::{Signs, Track, verdict};

/// After this many tries an agent is shown without its meta.
const META_TRIES: u8 = 4;
/// A mark in the meta counts only if nothing was written after it: a resumed agent
/// keeps the old mark for a while.
const MARK_SLACK: Millis = 1000;
/// A transcript that cannot be opened is given up after this many tries.
const OPEN_TRIES: u8 = 5;
/// Enough to see how a transcript ends.
const PEEK: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Ended before the watched period. `Some`: counted as experience of a role.
    Old(Option<Role>),
    /// To be read and watched.
    Open,
    /// Read to the end and its end was told.
    Closed,
}

pub struct Run {
    pub id: AgentId,
    pub chat: ChatId,
    /// Folder of its Workflow run.
    pub flow: Option<Arc<Path>>,
    pub stage: Stage,
    pub stamp: Stamp,
    source: Source,
    meta: Option<Meta>,
    meta_stamp: Option<Stamp>,
    meta_tries: u8,
    pub track: Track,
    started_at: Millis,
    intro: Option<AgentIntro>,
    /// Events that wait for the start to be told.
    held: Vec<Event>,
    /// The end that was told last.
    outcome: Option<Outcome>,
    /// The first part of this transcript was already told from another copy.
    pub told_until: Option<Millis>,
    /// Failed attempts to open the transcript.
    failures: u8,
}

/// What a run needs to know about its surroundings.
pub struct Around<'a> {
    pub now: Millis,
    pub gone: bool,
    /// Its Workflow run has a result for it.
    pub result: bool,
    pub note: Option<&'a Note>,
    /// How it ended, if that was already decided.
    pub outcome: Option<Outcome>,
}

impl Run {
    pub fn new(id: AgentId, chat: ChatId, path: PathBuf, flow: Option<Arc<Path>>) -> Self {
        Self {
            id,
            chat,
            flow,
            stage: Stage::Open,
            stamp: Stamp::default(),
            source: Source::new(path),
            meta: None,
            meta_stamp: None,
            meta_tries: 0,
            track: Track::new(id),
            started_at: 0,
            intro: None,
            held: Vec::new(),
            outcome: None,
            told_until: None,
            failures: 0,
        }
    }

    /// A second look at the same transcript, from its beginning.
    pub fn fresh(&self) -> Run {
        let path = self.source.path.clone();
        let mut run = Run::new(self.id, self.chat, path, self.flow.clone());
        run.meta_tries = META_TRIES;
        run
    }

    pub fn is_started(&self) -> bool {
        self.intro.is_some()
    }

    pub fn started_at(&self) -> Millis {
        self.started_at
    }

    pub fn is_at(&self, path: &Path) -> bool {
        self.source.path == path
    }

    /// The end that was told, if nothing happened after it.
    pub fn told_end(&self) -> Option<Outcome> {
        self.outcome.filter(|_| self.track.ended)
    }

    pub fn unread(&self) -> u64 {
        if self.failures >= OPEN_TRIES {
            return 0;
        }
        self.source.unread(self.stamp.size)
    }

    /// Marked as over in its meta file, and nothing was written after that.
    pub fn is_marked(&self) -> bool {
        let marked = self.meta.as_ref().is_some_and(|m| m.finished || m.stopped);
        marked && self.stamp.written <= self.marked_at() + MARK_SLACK
    }

    /// It ended well, judged by its meta alone.
    pub fn looks_done(&self) -> bool {
        self.meta.as_ref().is_some_and(Meta::looks_done)
    }

    /// Made by a fork of its chat.
    pub fn is_copy(&self) -> bool {
        self.meta.as_ref().is_some_and(|m| m.copied)
    }

    fn marked_at(&self) -> Millis {
        self.meta_stamp.map_or(0, |s| s.written)
    }

    /// The last change of either file.
    pub fn written(&self) -> Millis {
        match self.stamp.written {
            0 => self.marked_at(),
            written => written,
        }
    }

    /// Time of the last line that matters, once one was read.
    pub fn last_line(&self) -> Option<Millis> {
        self.track.first_at.map(|_| self.track.last_at)
    }

    /// Looks at both files; opens only a meta that changed.
    pub fn look(&mut self) {
        match Stamp::of(&self.source.path) {
            Some(stamp) => self.stamp = stamp,
            // Not written yet, or deleted by a cleanup.
            None => self.stamp.size = 0,
        }
        self.look_at_meta();
    }

    pub fn look_at_meta(&mut self) {
        let path = self.source.path.with_extension("meta.json");
        let stamp = Stamp::of(&path);
        if stamp.is_some() && stamp == self.meta_stamp {
            return;
        }
        match Meta::read(&path) {
            Some(meta) => {
                self.meta = Some(meta);
                self.meta_stamp = stamp;
            }
            None => self.meta_tries = self.meta_tries.saturating_add(1),
        }
    }

    /// Reads about `limit` bytes. Returns how many were read.
    pub fn read(&mut self, feed: &mut Feed, names: &mut Names, limit: u64) -> u64 {
        let (track, held) = (&mut self.track, &mut self.held);
        let take = |raw: &[u8]| {
            if let Some(line) = line::parse(raw) {
                track.take(&line, names, held);
            }
            true
        };
        match feed.pump(&mut self.source, limit, line::useless, take) {
            Ok(read) => {
                self.failures = 0;
                read
            }
            Err(_) => {
                self.failures = self.failures.saturating_add(1);
                0
            }
        }
    }

    /// What the last lines of the transcript say, without reading the rest.
    pub fn peek(&self, feed: &mut Feed, names: &mut Names) -> Track {
        let mut last = self.fresh();
        last.source = Source::tail(self.source.path.clone(), self.stamp.size, PEEK);
        last.read(feed, names, PEEK);
        last.track
    }

    /// Moves the events of this round to `out`, the start before everything else.
    pub fn tell(&mut self, around: &Around, names: &mut Names, out: &mut Vec<Event>) {
        if self.meta.is_none() && self.meta_tries < META_TRIES {
            return;
        }
        if self.intro.is_none() && self.track.first_at.is_none() && self.unread() > 0 {
            // The start time is still ahead in the file.
            return;
        }
        if let Some(until) = self.told_until {
            self.held.retain(|e| e.at > until);
        }
        let intro = self.describe(around.note, names);
        if self.intro.as_ref() != Some(&intro) {
            let first = self.track.first_at;
            let at = if self.intro.is_none() {
                self.started_at = first.unwrap_or_else(|| self.file_time(around.now));
                self.told_until.unwrap_or(self.started_at)
            } else {
                // Told again in the middle: not earlier than what was already told.
                self.held.first().map_or(self.track.last_at, |e| e.at)
            };
            self.track.last_at = self.track.last_at.max(at);
            // Lines without a time cannot be earlier than the start.
            for event in &mut self.held {
                event.at = event.at.max(at);
            }
            let (agent, boxed) = (self.id, Box::new(intro.clone()));
            let intro_event = EventKind::Started {
                agent,
                intro: boxed,
            };
            out.push(Event::new(at, intro_event));
            self.intro = Some(intro);
        }
        out.append(&mut self.held);
        if self.unread() == 0 {
            self.close(around, out);
        }
    }

    fn file_time(&self, now: Millis) -> Millis {
        let times = [self.stamp.written, self.marked_at()];
        let known = times.into_iter().filter(|t| *t > 0);
        known.min().unwrap_or(now).min(now)
    }

    fn close(&mut self, around: &Around, out: &mut Vec<Event>) {
        if !self.track.ended {
            let judge = || verdict(self.track.activity.last, &self.signs(around));
            let Some(outcome) = around.outcome.or_else(judge) else {
                return;
            };
            self.outcome = Some(outcome);
            out.push(self.track.end(outcome));
        }
        self.held = Vec::new();
        self.source.close();
        self.stage = Stage::Closed;
    }

    fn signs(&self, around: &Around) -> Signs {
        let written = self.stamp.written.max(self.track.last_at);
        let marked = self.marked_at();
        let fresh = marked + MARK_SLACK >= self.track.last_at;
        let meta = self.meta.as_ref().filter(|_| fresh);
        Signs {
            stopped: meta.is_some_and(|m| m.stopped),
            finished: around.result || meta.is_some_and(|m| m.finished),
            gone: around.gone,
            quiet: around.now.saturating_sub(written.max(marked)),
        }
    }

    /// A tool is running, possibly for hours.
    pub fn is_waiting(&self) -> bool {
        self.track.activity.is_waiting() && self.track.activity.last == Last::Working
    }

    pub fn role(&self, note: Option<&Note>) -> Role {
        let meta = self.meta.as_ref();
        let agent_type = meta.map_or("", |m| m.agent_type.as_str());
        Role::from_type(agent_type, phase(meta, note))
    }

    fn describe(&self, note: Option<&Note>, names: &mut Names) -> AgentIntro {
        let meta = self.meta.as_ref();
        let text = |f: fn(&Meta) -> &String| meta.map(f).map_or("", String::as_str);
        let task = match (text(|m| &m.task), note) {
            ("", Some(note)) => note.label.as_str(),
            (task, _) => task,
        };
        let model = match text(|m| &m.model) {
            "" => self.track.model.as_str(),
            model => model,
        };
        AgentIntro {
            chat: self.chat,
            parent: meta.and_then(|m| m.parent.as_deref()).map(AgentId::of),
            role: self.role(note),
            type_name: names.get(text(|m| &m.agent_type)),
            task: task.into(),
            model: names.get(model),
            phase: phase(meta, note).map(|p| names.get(p)),
        }
    }
}

fn phase<'a>(meta: Option<&'a Meta>, note: Option<&'a Note>) -> Option<&'a str> {
    meta.and_then(|m| m.phase.as_deref())
        .or(note.map(|n| n.phase.as_str()).filter(|p| !p.is_empty()))
}

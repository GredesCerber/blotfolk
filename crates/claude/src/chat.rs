//! A main chat: its project, title, state and what it is doing.

use std::path::PathBuf;
use std::sync::Arc;

use guild_core::event::{Action, ChatId, ChatState, Event, EventKind, Millis, Whereabouts};

use crate::activity::Activity;
use crate::feed::{Feed, Source, Stamp};
use crate::line::{self, Row};
use crate::names::{Names, clip, project, project_folder};
use crate::sessions::Session;

/// Main transcripts reach hundreds of megabytes; only the end is of interest.
const TAIL: u64 = 256 * 1024;
/// The first working folder is within the first lines.
const HEAD: u64 = 256 * 1024;
/// A chat without a process for this long is closed. For a moment its file can be
/// missing while it is being replaced.
const GONE_AFTER: Millis = 3_000;
/// One that was silent for this long before the first look was closed already.
const LONG_CLOSED: Millis = 60_000;

pub struct Chat {
    id: ChatId,
    pub live: Option<Session>,
    was_live: bool,
    /// Since when there is no process.
    missing_since: Option<Millis>,
    /// It has an agent that was told about.
    pub has_agents: bool,
    project: Option<Arc<str>>,
    title: Arc<str>,
    custom_title: bool,
    file: Option<PathBuf>,
    size: u64,
    /// `None` until the end of the transcript was read for the first time.
    source: Option<Source>,
    activity: Activity,
    /// Time of the last sign of life.
    pub seen: Millis,
    acted_at: Millis,
    told: Option<(Arc<str>, Arc<str>)>,
    told_state: Option<ChatState>,
    told_action: Option<Action>,
    told_place: Whereabouts,
}

impl Chat {
    pub fn new(id: ChatId) -> Self {
        Self {
            id,
            live: None,
            was_live: false,
            missing_since: None,
            has_agents: false,
            project: None,
            title: "".into(),
            custom_title: false,
            file: None,
            size: 0,
            source: None,
            activity: Activity::default(),
            seen: 0,
            acted_at: 0,
            told: None,
            told_state: None,
            told_action: None,
            told_place: Whereabouts::default(),
        }
    }

    /// One look at the list of processes.
    pub fn update(&mut self, session: Option<Session>, now: Millis, names: &mut Names) {
        match &session {
            Some(s) => {
                self.missing_since = None;
                self.was_live = true;
                self.seen = self.seen.max(s.since);
                if self.project.is_none() && !s.cwd.is_empty() {
                    self.project = Some(names.get(project(&s.cwd)));
                }
                if !s.title.is_empty() {
                    self.title = s.title.clone();
                    self.custom_title = true;
                }
            }
            None => {
                self.missing_since.get_or_insert(now);
            }
        }
        self.live = session;
    }

    pub fn is_gone(&self, now: Millis) -> bool {
        self.missing_since.is_some_and(|since| {
            now - since >= GONE_AFTER || (!self.was_live && since - self.seen >= LONG_CLOSED)
        })
    }

    pub fn is_busy(&self) -> bool {
        self.live
            .as_ref()
            .is_some_and(|s| s.state == ChatState::Busy)
    }

    pub fn unread(&self) -> u64 {
        if !self.wants_reading() {
            return 0;
        }
        match &self.source {
            Some(source) => source.unread(self.size),
            None => self.size.min(TAIL),
        }
    }

    /// A busy chat is followed; a closed one is looked at once, for its title.
    fn wants_reading(&self) -> bool {
        let first = || self.source.as_ref().is_none_or(|c| c.unread(self.size) > 0);
        self.is_busy() || (self.live.is_none() && self.has_agents && first())
    }

    /// The project from the head of the transcript, for chats without a process.
    /// `guess`: the folder of one of its agents, which may work elsewhere.
    pub fn find_project(&mut self, feed: &mut Feed, names: &mut Names, guess: Option<&Arc<str>>) {
        if self.project.is_some() {
            return;
        }
        let mut found = None;
        if let Some(file) = &self.file {
            let read = |raw: &[u8]| {
                let line = line::parse(raw).filter(|l| !l.cwd.is_empty());
                found = line.map(|l| names.get(project(&l.cwd)));
                found.is_none()
            };
            // An unreadable transcript is as good as none: the guess remains.
            let mut head = Source::new(file.clone());
            let _ = feed.pump(&mut head, HEAD, line::useless, read);
        }
        self.project = found.or_else(|| guess.cloned());
    }

    pub fn file(&self) -> Option<&PathBuf> {
        self.file.as_ref()
    }

    pub fn set_file(&mut self, find: impl FnOnce() -> Option<PathBuf>) {
        if self.file.is_none() {
            self.file = find();
        }
    }

    pub fn last_write(&self) -> Millis {
        let file = self.file.as_deref().and_then(Stamp::of);
        self.seen.max(file.map_or(0, |s| s.written))
    }

    /// Reads the end of the transcript or what was added. Returns the bytes read.
    pub fn read(&mut self, feed: &mut Feed, names: &mut Names, limit: u64) -> u64 {
        if !self.wants_reading() {
            if let Some(source) = &mut self.source {
                source.close();
            }
            return 0;
        }
        let Some(file) = self.file.clone() else {
            return 0;
        };
        self.size = Stamp::of(&file).map_or(0, |s| s.size);
        if self.source.as_ref().is_some_and(|s| s.is_beyond(self.size)) {
            self.source = None;
        }
        if limit == 0 || self.unread() == 0 {
            return 0;
        }
        // Far behind after a quiet time: only the end matters again.
        let near = |s: &Source| s.unread(self.size) <= 4 * TAIL;
        let source = self.source.take().filter(near);
        let mut source = source.unwrap_or_else(|| Source::tail(file, self.size, TAIL));
        let read = self.pump(feed, &mut source, limit, names);
        self.source = Some(source);
        if read == 0 {
            // It cannot be read now; the next round tries again.
            self.size = 0;
            if self.live.is_none() {
                self.source = None;
            }
        }
        read
    }

    fn pump(&mut self, feed: &mut Feed, source: &mut Source, limit: u64, names: &mut Names) -> u64 {
        let named = self.live.as_ref().is_some_and(|s| !s.title.is_empty());
        let take = |raw: &[u8]| {
            if let Some(line) = line::parse(raw).filter(|l| !l.side) {
                if let Row::Title { text, custom } = &line.row {
                    // A name given by the person beats a made-up one.
                    if !named && (*custom || !self.custom_title) {
                        self.title = names.get(clip(text, 120));
                        self.custom_title = *custom;
                    }
                }
                self.activity.take(&line.row);
                self.acted_at = self.acted_at.max(line.at.unwrap_or(0));
            }
            true
        };
        feed.pump(source, limit, line::useless, take).unwrap_or(0)
    }

    pub fn intro(&self) -> (Arc<str>, Arc<str>) {
        let project = self.project.clone().unwrap_or_else(|| "?".into());
        (project, self.title.clone())
    }

    fn tell_place(&mut self, at: Millis, out: &mut Vec<Event>) {
        let chat = self.id;
        let place = self.live.as_ref().map(|s| Whereabouts {
            door: s.door.clone(),
            folder: s.cwd.clone(),
            root: project_folder(&s.cwd).into(),
            session: s.uuid.clone(),
            needs_permission: s.needs_permission,
        });
        // The conversation of a closed chat can still be continued.
        let place = place.unwrap_or_else(|| Whereabouts {
            door: Default::default(),
            needs_permission: false,
            ..self.told_place.clone()
        });
        if self.told_place != place {
            let kind = EventKind::ChatAt {
                chat,
                place: Box::new(place.clone()),
            };
            out.push(Event::new(at, kind));
            self.told_place = place;
        }
    }

    /// What changed since the last time.
    pub fn tell(&mut self, now: Millis, out: &mut Vec<Event>) {
        if !self.was_live && !self.has_agents {
            return;
        }
        let chat = self.id;
        let at = self.seen.min(now);
        let intro = self.intro();
        if self.told.as_ref() != Some(&intro) {
            let (project, title) = intro.clone();
            let kind = EventKind::Chat {
                chat,
                project,
                title,
            };
            out.push(Event::new(at, kind));
            self.told = Some(intro);
        }
        let state = match &self.live {
            Some(session) => session.state,
            None if self.is_gone(now) => ChatState::Closed,
            None => return,
        };
        let at = self.live.as_ref().map_or(now, |s| s.since.min(now));
        if self.told_state != Some(state) {
            // Closed before our eyes, or long ago.
            let long_ago = state == ChatState::Closed && !self.was_live;
            let at = if long_ago {
                self.last_write().min(now)
            } else {
                at
            };
            out.push(Event::new(at, EventKind::ChatState { chat, state }));
            self.told_state = Some(state);
            self.told_action = None;
        }
        self.tell_place(at, out);
        let action = self.activity.action.filter(|_| state == ChatState::Busy);
        if let Some(action) = action.filter(|a| self.told_action != Some(*a)) {
            let at = self.acted_at.max(at).min(now);
            out.push(Event::new(at, EventKind::ChatDid { chat, action }));
            self.told_action = Some(action);
        }
    }
}

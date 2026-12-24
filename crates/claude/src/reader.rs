//! One round of reading: what is new on disk, live agents first.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use guild_core::event::{AgentId, ChatId, ChatState, Day, Event, EventKind, Millis, Role, day_of};
use guild_core::experience::Past;

use crate::chat::Chat;
use crate::feed::{CHUNK, Feed, Stamp};
use crate::journal::Journal;
use crate::meta::Meta;
use crate::names::Names;
use crate::process::{self, Probe};
use crate::run::{Around, Run, Stage};
use crate::sessions::Sessions;
use crate::tree::{Found, Tree};

/// Old runs counted in one round, and more if there is time. Opening a file that a virus
/// scanner has not seen lately takes long, and live agents must not wait for all of them.
const OLD_AT_ONCE: usize = 10;
const COUNTING: Duration = Duration::from_millis(60);
/// A guess for the backlog.
const META_SIZE: u64 = 1024;
const MINUTE: Millis = 60_000;
/// A chat that became idle this recently may have started an agent before.
const JUST_NOW: Millis = 15_000;
/// Rounds come every second or faster; a longer pause was a sleeping laptop.
const PAUSE: Millis = MINUTE;
/// An agent that waits for the model is given up after this much silence.
const LOST_REQUEST: Millis = 30 * MINUTE;
/// An agent that waits for a tool is given up when its whole chat is this silent.
const STALE_CHAT: Millis = 12 * 60 * MINUTE;

pub struct Reader {
    since: Millis,
    /// Time of the last round.
    pub(crate) now: Millis,
    /// When the rounds began again after a pause: the laptop slept. The silence
    /// before says nothing about the agents.
    awake_since: Millis,
    feed: Feed,
    names: Names,
    sessions: Sessions,
    pub(crate) tree: Tree,
    pub(crate) chats: BTreeMap<ChatId, Chat>,
    pub(crate) runs: HashMap<AgentId, Run>,
    /// Runs in `Stage::Open`.
    open: Vec<AgentId>,
    pub(crate) journals: HashMap<Arc<Path>, Journal>,
    /// Old runs whose metas were not read yet. `None`: all counted and told.
    uncounted: Option<Vec<AgentId>>,
    veterans: Past,
}

impl Reader {
    /// `home` is the `.claude` folder. `since`: runs that ended before this time are
    /// not read, only counted.
    pub fn new(home: PathBuf, since: Millis) -> Reader {
        Self::with_probe(home, since, Box::new(process::is_alive))
    }

    /// The same with another way to learn which processes run, for tests.
    pub fn with_probe(home: PathBuf, since: Millis, is_alive: Probe) -> Reader {
        Reader {
            since,
            now: Millis::MAX,
            awake_since: Millis::MIN,
            feed: Feed::default(),
            names: Names::default(),
            sessions: Sessions::new(home.join("sessions"), is_alive),
            tree: Tree::new(home.join("projects")),
            chats: BTreeMap::new(),
            runs: HashMap::new(),
            open: Vec::new(),
            journals: HashMap::new(),
            uncounted: Some(Vec::new()),
            veterans: Past::new(),
        }
    }

    /// One round: looks for new files and reads at most about `budget` bytes. Live
    /// agents first, then chats, then finished runs, newest first. Returns the new
    /// events, ordered by time within an agent.
    pub fn poll(&mut self, now: Millis, budget: u64) -> Vec<Event> {
        if now.saturating_sub(self.now) > PAUSE {
            self.awake_since = now;
        }
        self.now = now;
        let mut left = budget;
        let mut out = Vec::new();
        self.look_at_chats();
        self.look_for_agents(&mut out);
        left = left.saturating_sub(self.read_journals());

        let (live, rest) = self.queue();
        for again in [false, true] {
            // The first time round every live agent gets a share.
            let mut waiting = if again { 1 } else { live.len() as u64 };
            for id in &live {
                let unread = self.runs.get(id).is_some_and(|r| r.is_readable(now));
                if again && !(unread && left > 0) {
                    continue;
                }
                let share = (left / waiting.max(1)).max(CHUNK as u64).min(left);
                left = left.saturating_sub(self.step(*id, share, &mut out));
                waiting = waiting.saturating_sub(1);
            }
        }
        left = left.saturating_sub(self.read_chats(left));
        for id in &rest {
            left = left.saturating_sub(self.step(*id, left, &mut out));
        }
        self.count_old(&mut out);
        let runs = &self.runs;
        self.open
            .retain(|id| runs.get(id).is_some_and(|r| r.stage == Stage::Open));

        // Chats come first: an agent belongs to a chat that is already known.
        let mut events = Vec::new();
        for chat in self.chats.values_mut() {
            chat.tell(now, &mut events);
        }
        events.append(&mut out);
        self.feed.wipe();
        events
    }

    /// Bytes of already known files still to be read; 0 when everything is up to date.
    pub fn backlog(&self) -> u64 {
        let runs = self.open.iter().filter_map(|id| self.runs.get(id));
        let runs = runs.filter(|r| !r.is_blocked());
        let chats = self.chats.values();
        let metas = self.uncounted.as_ref().map_or(0, Vec::len) as u64;
        runs.map(Run::unread).sum::<u64>()
            + chats.map(Chat::unread).sum::<u64>()
            + self.journals.values().map(Journal::unread).sum::<u64>()
            + metas * META_SIZE
    }

    fn look_at_chats(&mut self) {
        self.sessions.refresh();
        let mut live = self.sessions.live();
        for (id, chat) in &mut self.chats {
            let session = live.remove(id);
            if session.is_some() || self.sessions.known {
                chat.update(session, self.now, &mut self.names);
            }
        }
        for (id, session) in live {
            let mut chat = Chat::new(id);
            chat.update(Some(session), self.now, &mut self.names);
            self.chats.insert(id, chat);
        }
    }

    fn look_for_agents(&mut self, out: &mut Vec<Event>) {
        // Only a chat at work starts or resumes agents, and so does a working agent.
        let open = self.open.iter().filter_map(|id| self.runs.get(id));
        let open: BTreeSet<ChatId> = open.map(|r| r.chat).collect();
        let mut busy = BTreeMap::new();
        for (id, chat) in &self.chats {
            if let Some(session) = &chat.live
                && (session.state != ChatState::Idle
                    || self.now - session.since < JUST_NOW
                    || open.contains(id))
            {
                busy.insert(*id, session.uuid.clone());
            }
        }
        let found = self.tree.poll(self.now, &busy);
        for flow in found.iter().filter_map(|f| f.flow.as_ref()) {
            if !self.journals.contains_key(flow) {
                let mut journal = Journal::new(flow.join("journal.jsonl"));
                journal.poll(&mut self.feed, u64::MAX);
                self.journals.insert(flow.clone(), journal);
            }
        }
        for found in found {
            self.meet(found, out);
        }
    }

    /// A file from a listing: a new agent, an old one or one that was resumed.
    fn meet(&mut self, found: Found, out: &mut Vec<Event>) {
        let id = AgentId::of(&found.agent);
        let mut told_until = None;
        if let Some(run) = self.runs.get_mut(&id) {
            let same = run.is_at(&found.path);
            let (new, known) = (found.stamp, run.stamp);
            if same {
                // Shorter and younger: written anew.
                let changed =
                    new.size > known.size || (new.size < known.size && new.written > known.written);
                if !changed || new.written < self.since || run.stage == Stage::Open {
                    return;
                }
            } else {
                // A forked chat gets copies of the files of its agents. The run is the
                // longest one, and of equal ones the original.
                let original = !run.is_started() && new.size == known.size;
                if new.size < known.size
                    || (new.size == known.size && !(original && new.written < known.written))
                    || (run.stage == Stage::Open && run.is_started() && is_copy(&found.path))
                {
                    return;
                }
            }
            told_until = run.is_started().then_some(run.track.last_at);
            if let Stage::Old(Some((day, role))) = run.stage {
                // It is an agent now and must not count twice.
                run.stage = Stage::Old(None);
                if let Some(runs) = self.veterans.get_mut(&day) {
                    runs[role.index()] = runs[role.index()].saturating_sub(1);
                }
                self.tell_veterans(day, role, out);
            }
            if same {
                self.watch(id, found.stamp);
                return;
            }
        }

        let mut run = Run::new(id, found.chat, found.path, found.flow);
        run.stamp = found.stamp;
        run.told_until = told_until;
        let chat = self.chats.get(&run.chat);
        let session = chat.and_then(|c| c.live.as_ref());
        let live = session.is_some_and(|s| !s.is_younger_than(run.stamp.written));
        let over = told_until.is_none() && self.is_over(&mut run, live);
        run.stage = Stage::Old(None);
        self.runs.insert(id, run);
        if !over {
            self.watch(id, found.stamp);
        } else if let Some(uncounted) = &mut self.uncounted {
            uncounted.push(id);
        }
    }

    fn watch(&mut self, id: AgentId, stamp: Stamp) {
        if let Some(run) = self.runs.get_mut(&id) {
            run.stage = Stage::Open;
            run.stamp = stamp;
            if !self.open.contains(&id) {
                self.open.push(id);
            }
        }
    }

    /// Whether a run found on disk ended before the watched period.
    fn is_over(&mut self, run: &mut Run, live: bool) -> bool {
        let old = |written: Millis| written < self.since;
        if run.stamp.written > 0 && old(run.stamp.written) && !live {
            return true;
        }
        run.look_at_meta();
        let journal = run.flow.as_ref().and_then(|f| self.journals.get(f));
        if run.is_copy() {
            // The file is as young as the copy, the run is not.
            old(run.peek(&mut self.feed, &mut self.names).last_at)
        } else if !old(run.written()) {
            false
        } else if !live || run.is_marked() || journal.is_some_and(|j| j.done.contains(&run.id)) {
            true
        } else {
            let quiet = self.now - run.written();
            let end = run.peek(&mut self.feed, &mut self.names);
            end.activity.last.outcome(quiet).is_some()
        }
    }

    /// Experience from before the watched period, some of the old runs in each round.
    fn count_old(&mut self, out: &mut Vec<Event>) {
        let Some(uncounted) = &mut self.uncounted else {
            return;
        };
        let begin = Instant::now();
        let mut tried = 0;
        let mut changed = BTreeSet::new();
        while tried < OLD_AT_ONCE || begin.elapsed() < COUNTING {
            tried += 1;
            let Some(id) = uncounted.pop() else {
                self.uncounted = None;
                break;
            };
            let Some(run) = self.runs.get_mut(&id) else {
                continue;
            };
            if run.stage != Stage::Old(None) {
                continue;
            }
            run.look_at_meta();
            let journal = run.flow.as_ref().and_then(|f| self.journals.get(f));
            if run.looks_done() || journal.is_some_and(|j| j.done.contains(&id)) {
                let role = run.role(journal.and_then(|j| j.notes.get(&id)));
                let day = day_of(run.began(&mut self.feed));
                self.veterans.entry(day).or_default()[role.index()] += 1;
                run.stage = Stage::Old(Some((day, role)));
                changed.insert((day, role.index()));
            }
        }
        for (day, role) in changed {
            self.tell_veterans(day, Role::ALL[role], out);
        }
    }

    fn tell_veterans(&self, day: Day, role: Role, out: &mut Vec<Event>) {
        let runs = self.veterans.get(&day).map_or(0, |runs| runs[role.index()]);
        out.push(Event::new(
            self.since,
            EventKind::Veteran { role, day, runs },
        ));
    }

    /// Journals of Workflow runs with unfinished agents.
    fn read_journals(&mut self) -> u64 {
        let mut read = 0;
        let mut seen: Vec<&Arc<Path>> = Vec::new();
        let open = self.open.iter().filter_map(|id| self.runs.get(id));
        for flow in open.filter_map(|r| r.flow.as_ref()) {
            if !seen.contains(&flow) {
                seen.push(flow);
                if let Some(journal) = self.journals.get_mut(flow) {
                    read += journal.poll(&mut self.feed, u64::MAX);
                }
            }
        }
        read
    }

    /// Open runs: those working in a live chat, and the others; newest first.
    fn queue(&self) -> (Vec<AgentId>, Vec<AgentId>) {
        let mut open: Vec<&Run> = self
            .open
            .iter()
            .filter_map(|id| self.runs.get(id))
            .collect();
        open.sort_by_key(|r| (std::cmp::Reverse(r.written()), r.id));
        let (live, rest): (Vec<&Run>, Vec<&Run>) = open.into_iter().partition(|run| {
            let chat = self.chats.get(&run.chat);
            let journal = run.flow.as_ref().and_then(|f| self.journals.get(f));
            chat.is_some_and(|c| c.live.is_some())
                && !run.is_marked()
                && !journal.is_some_and(|j| j.done.contains(&run.id))
        });
        let ids = |runs: Vec<&Run>| runs.iter().map(|r| r.id).collect();
        (ids(live), ids(rest))
    }

    /// Reads on in one transcript. Returns the bytes read.
    fn step(&mut self, id: AgentId, limit: u64, out: &mut Vec<Event>) -> u64 {
        let Some(run) = self.runs.get_mut(&id) else {
            return 0;
        };
        if limit == 0 && run.is_readable(self.now) {
            return 0;
        }
        run.look();
        let (feed, names) = (&mut self.feed, &mut self.names);
        let mut read = 0;
        if limit > 0 && run.is_readable(self.now) {
            read = run.read(feed, names, limit, self.now);
        }
        let chat = self.chats.entry(run.chat).or_insert_with(|| {
            let mut chat = Chat::new(run.chat);
            if self.sessions.known {
                // This round's list of processes does not have it.
                chat.update(None, self.now, names);
            }
            chat
        });
        chat.seen = chat.seen.max(run.stamp.written);
        let journal = run.flow.as_ref().and_then(|f| self.journals.get(f));
        let around = Around {
            now: self.now,
            gone: is_gone(chat, run, self.now, self.awake_since, self.sessions.known),
            result: journal.is_some_and(|j| j.done.contains(&id)),
            note: journal.and_then(|j| j.notes.get(&id)),
            outcome: None,
            silent_since: self.awake_since,
        };
        run.tell(&around, names, out);
        if run.is_started() && !chat.has_agents {
            chat.has_agents = true;
            chat.set_file(|| self.tree.main_file(run.chat));
            chat.find_project(feed, names, run.track.project.as_ref());
            read += chat.read(feed, names, limit.saturating_sub(read));
        }
        read
    }

    /// Follows busy chats. Returns the bytes read.
    fn read_chats(&mut self, budget: u64) -> u64 {
        let mut read = 0;
        for (id, chat) in &mut self.chats {
            if chat.is_busy() {
                chat.set_file(|| self.tree.main_file(*id));
            }
            let left = budget.saturating_sub(read);
            read += chat.read(&mut self.feed, &mut self.names, left);
        }
        read
    }
}

/// Whether the file was made by a fork of its chat.
fn is_copy(path: &Path) -> bool {
    Meta::read(&path.with_extension("meta.json")).is_some_and(|m| m.copied)
}

/// Whether nobody is there any more to go on with this run. `awake`: silence before
/// this time does not count.
fn is_gone(chat: &Chat, run: &Run, now: Millis, awake: Millis, processes_known: bool) -> bool {
    if chat.is_gone(now) {
        return true;
    }
    let written = run.written();
    let last_line = run.last_line().unwrap_or(written);
    if let Some(session) = &chat.live
        && session.is_younger_than(last_line)
    {
        // The chat was closed and opened again; its agents did not come back. Also
        // the case of an unfinished run in a forked chat.
        return true;
    }
    let silent = |since: Millis, limit: Millis| now.saturating_sub(since.max(awake)) >= limit;
    if !run.is_waiting() {
        // No reply takes this long: the request was lost, perhaps with its process.
        return silent(last_line, LOST_REQUEST);
    }
    // A command may run for hours, but a crashed process leaves its session file
    // behind. It is not believed when nothing at all happens under the chat, unless
    // the chat waits for the person.
    let old_file = match &chat.live {
        Some(s) => s.state != ChatState::Asking && silent(s.written, STALE_CHAT),
        None => !processes_known,
    };
    old_file && silent(written, STALE_CHAT) && silent(chat.last_write(), STALE_CHAT)
}

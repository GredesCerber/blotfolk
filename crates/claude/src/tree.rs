//! Finds agent files under `projects/`. A folder is listed only when its modification
//! time changed; the whole tree is looked over slowly, folders of chats at work at once.

use std::collections::{BTreeMap, HashMap};
use std::fs::DirEntry;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use guild_core::event::{ChatId, Millis};

use crate::feed::Stamp;

/// The whole tree is looked over once in this time.
const SWEEP: Millis = 30_000;
/// Folders of chats at work are listed this often even when they look unchanged: a
/// resumed agent only grows its old file, which does not touch the folder.
const RELIST: Millis = 5_000;
/// The same, once a sweep, for other chats where something was written lately.
const LATELY: Millis = 24 * 3_600_000;
/// How often a chat that is not found on disk is searched for in all projects.
const SEARCH: Millis = 3_000;

/// Folder with the agents of Workflow runs.
const FLOWS: &str = "workflows";

/// An agent's transcript as seen in a listing.
pub struct Found {
    pub chat: ChatId,
    pub agent: String,
    pub path: PathBuf,
    /// Folder of its Workflow run.
    pub flow: Option<Arc<Path>>,
    pub stamp: Stamp,
}

struct Folder {
    path: Arc<Path>,
    changed: Millis,
}

impl Folder {
    fn new(path: PathBuf) -> Self {
        Self {
            path: path.into(),
            changed: 0,
        }
    }

    /// The entries, if the folder changed since the last time or `force` is set.
    fn list(&mut self, force: bool) -> Option<Vec<DirEntry>> {
        let stamp = Stamp::of(&self.path)?;
        if stamp.written == self.changed && !force {
            return None;
        }
        let entries = std::fs::read_dir(&self.path).ok()?;
        // Something can still appear in the same millisecond: then it is listed again.
        self.changed = if stamp.is_fresh() { 0 } else { stamp.written };
        Some(entries.flatten().collect())
    }
}

/// The folder of one chat inside a project.
struct Home {
    chat: ChatId,
    uuid: Arc<str>,
    project: PathBuf,
    agents: Folder,
    /// `workflows`, once a listing showed it.
    flow_root: Option<Folder>,
    flows: Vec<Folder>,
    listed_at: Millis,
    written: Millis,
}

pub struct Tree {
    root: Folder,
    projects: Vec<Folder>,
    homes: Vec<Home>,
    by_chat: HashMap<ChatId, Vec<usize>>,
    /// Where the slow look over the tree is.
    turn: usize,
    last_poll: Option<Millis>,
    searched_at: Millis,
}

impl Tree {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root: Folder::new(root),
            projects: Vec::new(),
            homes: Vec::new(),
            by_chat: HashMap::new(),
            turn: 0,
            last_poll: None,
            searched_at: Millis::MIN,
        }
    }

    /// Files that are new or may have grown. `busy`: chats where agents can appear or
    /// go on right now; the others wait for their turn.
    pub fn poll(&mut self, now: Millis, busy: &BTreeMap<ChatId, Arc<str>>) -> Vec<Found> {
        let mut out = Vec::new();
        self.list_root();
        let total = self.projects.len() + self.homes.len();
        let steps = match self.last_poll.replace(now) {
            None => self.first_look(now, &mut out),
            Some(before) => {
                let passed = usize::try_from((now - before).clamp(0, SWEEP)).unwrap_or(0);
                (total * passed).div_ceil(SWEEP as usize).min(total)
            }
        };
        for _ in 0..steps {
            self.look_at_next(now, &mut out);
        }
        self.look_at_busy(now, busy, &mut out);
        out
    }

    /// The main transcript of a chat, the one written last if there are several.
    pub fn main_file(&self, chat: ChatId) -> Option<PathBuf> {
        let homes = self.by_chat.get(&chat)?.iter();
        homes
            .filter_map(|i| self.homes.get(*i))
            .map(|h| h.project.join(format!("{}.jsonl", h.uuid)))
            .filter_map(|p| Stamp::of(&p).map(|s| (s.written, p)))
            .max()
            .map(|(_, p)| p)
    }

    fn list_root(&mut self) {
        for entry in self.root.list(false).unwrap_or_default() {
            let path = entry.path();
            let known = self.projects.iter().any(|p| *p.path == *path);
            if !known && is_dir(&entry) {
                self.projects.push(Folder::new(path));
            }
        }
    }

    /// Everything at once. Returns how many steps are left for this poll.
    fn first_look(&mut self, now: Millis, out: &mut Vec<Found>) -> usize {
        for i in 0..self.projects.len() {
            self.look_at_project(i);
        }
        for home in &mut self.homes {
            home.look(now, false, out);
        }
        0
    }

    fn look_at_next(&mut self, now: Millis, out: &mut Vec<Found>) {
        let total = self.projects.len() + self.homes.len();
        self.turn = if self.turn >= total { 0 } else { self.turn };
        match self.turn.checked_sub(self.projects.len()) {
            None => self.look_at_project(self.turn),
            Some(i) => {
                if let Some(home) = self.homes.get_mut(i) {
                    let lately = now - home.written < LATELY;
                    home.look(now, lately, out);
                }
            }
        }
        self.turn += 1;
    }

    fn look_at_project(&mut self, i: usize) {
        let Some(project) = self.projects.get_mut(i) else {
            return;
        };
        let path = project.path.clone();
        for entry in project.list(false).unwrap_or_default() {
            let name = entry.file_name();
            if let Some(uuid) = name.to_str().filter(|n| is_uuid(n))
                && is_dir(&entry)
            {
                self.add_home(&path, uuid);
            }
        }
    }

    fn add_home(&mut self, project: &Path, uuid: &str) {
        let chat = ChatId::of(uuid);
        let known = self.by_chat.entry(chat).or_default();
        let same = |i: &usize| self.homes.get(*i).is_some_and(|h| h.project == project);
        if known.iter().any(same) {
            return;
        }
        known.push(self.homes.len());
        let agents = project.join(uuid).join("subagents");
        self.homes.push(Home {
            chat,
            uuid: uuid.into(),
            project: project.to_owned(),
            flow_root: None,
            agents: Folder::new(agents),
            flows: Vec::new(),
            listed_at: 0,
            written: 0,
        });
    }

    fn look_at_busy(
        &mut self,
        now: Millis,
        busy: &BTreeMap<ChatId, Arc<str>>,
        out: &mut Vec<Found>,
    ) {
        let search = now.saturating_sub(self.searched_at) >= SEARCH;
        for (chat, uuid) in busy {
            if !self.by_chat.contains_key(chat) && search {
                self.searched_at = now;
                self.search(uuid);
            }
            for i in self.by_chat.get(chat).into_iter().flatten() {
                if let Some(home) = self.homes.get_mut(*i) {
                    let due = now - home.listed_at >= RELIST;
                    home.look(now, due, out);
                }
            }
        }
    }

    /// A chat without agents has no folder yet, only its transcript.
    fn search(&mut self, uuid: &str) {
        if !is_uuid(uuid) {
            return;
        }
        let file = format!("{uuid}.jsonl");
        let paths = self.projects.iter().map(|p| p.path.clone());
        let hits: Vec<_> = paths.filter(|p| p.join(&file).is_file()).collect();
        for project in hits {
            self.add_home(&project, uuid);
        }
    }
}

impl Home {
    fn look(&mut self, now: Millis, force: bool, out: &mut Vec<Found>) {
        if let Some(entries) = self.agents.list(force) {
            self.listed_at = now;
            if self.flow_root.is_none() && entries.iter().any(|e| e.file_name() == FLOWS) {
                self.flow_root = Some(Folder::new(self.agents.path.join(FLOWS)));
            }
            self.collect(&entries, None, out);
        }
        let flow_root = self.flow_root.as_mut();
        for entry in flow_root.and_then(|f| f.list(false)).unwrap_or_default() {
            let path = entry.path();
            if is_dir(&entry) && !self.flows.iter().any(|f| *f.path == *path) {
                self.flows.push(Folder::new(path));
            }
        }
        let mut flows = std::mem::take(&mut self.flows);
        for flow in &mut flows {
            if let Some(entries) = flow.list(force) {
                self.collect(&entries, Some(&flow.path), out);
            }
        }
        self.flows = flows;
    }

    fn collect(&mut self, entries: &[DirEntry], flow: Option<&Arc<Path>>, out: &mut Vec<Found>) {
        // An agent may have only a meta yet, so either file is enough.
        let mut agents: BTreeMap<String, Option<Stamp>> = BTreeMap::new();
        for entry in entries {
            let name = entry.file_name();
            let Some(rest) = name.to_str().and_then(|n| n.strip_prefix("agent-")) else {
                continue;
            };
            if let Some(id) = rest.strip_suffix(".meta.json") {
                agents.entry(id.to_owned()).or_default();
            } else if let Some(id) = rest.strip_suffix(".jsonl") {
                let stamp = entry.metadata().ok().map(|m| Stamp::from(&m));
                agents.insert(id.to_owned(), stamp);
            }
        }
        let folder = flow.unwrap_or(&self.agents.path).clone();
        for (agent, stamp) in agents {
            let stamp = stamp.unwrap_or_default();
            self.written = self.written.max(stamp.written);
            out.push(Found {
                chat: self.chat,
                path: folder.join(format!("agent-{agent}.jsonl")),
                agent,
                flow: flow.cloned(),
                stamp,
            });
        }
    }
}

fn is_dir(entry: &DirEntry) -> bool {
    entry.file_type().is_ok_and(|t| t.is_dir())
}

/// Also keeps odd session ids from being used as a path.
fn is_uuid(name: &str) -> bool {
    name.len() == 36 && name.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

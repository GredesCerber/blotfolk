//! `sessions/<pid>.json`: one file per live Claude Code process. The `*.key` files
//! next to them are never opened.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use guild_core::event::{ChatId, ChatState, Door, Millis};
use serde::Deserialize;

use crate::feed::Stamp;
use crate::lenient::{Count, Loose, Text};
use crate::names::clip;
use crate::process::Probe;

#[derive(Clone, Debug)]
pub struct Session {
    pub uuid: Arc<str>,
    pub cwd: Arc<str>,
    pub title: Arc<str>,
    pub state: ChatState,
    pub door: Door,
    pub needs_permission: bool,
    /// When the state changed.
    pub since: Millis,
    /// When the file itself changed.
    pub written: Millis,
    /// When the process started; it knows nothing about work from before. The earliest one
    /// when several share a chat.
    pub started: Option<Millis>,
}

impl Session {
    /// Its process started after `time`.
    pub fn is_younger_than(&self, time: Millis) -> bool {
        self.started.is_some_and(|started| started > time)
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawSession<'a> {
    #[serde(borrow, rename = "sessionId")]
    uuid: Text<'a>,
    #[serde(borrow)]
    cwd: Text<'a>,
    #[serde(borrow)]
    name: Text<'a>,
    #[serde(borrow)]
    status: Text<'a>,
    #[serde(borrow)]
    kind: Text<'a>,
    #[serde(borrow, rename = "waitingFor")]
    waiting_for: Text<'a>,
    #[serde(borrow, rename = "hostSessionId")]
    host_id: Text<'a>,
    #[serde(rename = "statusUpdatedAt")]
    status_at: Count,
    #[serde(rename = "updatedAt")]
    updated_at: Count,
    #[serde(rename = "startedAt")]
    started_at: Count,
}

fn time(count: Count) -> Option<Millis> {
    Millis::try_from(count.0).ok().filter(|t| *t > 0)
}

pub struct Sessions {
    dir: PathBuf,
    files: BTreeMap<OsString, (Stamp, Option<Session>)>,
    is_alive: Probe,
    /// False when there is no such folder: then nothing is known about processes.
    pub known: bool,
}

impl Sessions {
    pub fn new(dir: PathBuf, is_alive: Probe) -> Self {
        Self {
            dir,
            files: BTreeMap::new(),
            is_alive,
            known: false,
        }
    }

    pub fn refresh(&mut self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            self.known = self.dir.is_dir();
            if !self.known {
                self.files.clear();
            }
            return;
        };
        self.known = true;
        let mut old = std::mem::take(&mut self.files);
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            // These files are written and closed at once, so the listing is exact.
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let stamp = Stamp::from(&meta);
            let name = entry.file_name();
            let (seen, before) = old.remove(&name).unwrap_or_default();
            // "busy" and "idle" are equally long: a fresh file is read once more.
            if seen == stamp && before.is_some() && !stamp.is_fresh() {
                self.files.insert(name, (seen, before));
                continue;
            }
            // While the file is being rewritten, the last good content stands.
            let (stamp, session) = match read(&path, stamp.written) {
                Some(new) => (stamp, Some(new)),
                None => (seen, before),
            };
            self.files.insert(name, (stamp, session));
        }
    }

    /// Live chats. When two processes share one, the one that waits for its person wins,
    /// then the one at work, then the later change.
    pub fn live(&self) -> BTreeMap<ChatId, Session> {
        let mut out: BTreeMap<ChatId, Session> = BTreeMap::new();
        for (name, (_, session)) in &self.files {
            let Some(session) = session else { continue };
            let pid = name
                .to_str()
                .and_then(|n| n.split('.').next()?.parse().ok());
            if pid.is_some_and(|pid| !(self.is_alive)(pid, session.written)) {
                continue;
            }
            let rank = |s: &Session| {
                let state = match s.state {
                    ChatState::Asking => 2,
                    ChatState::Busy => 1,
                    ChatState::Idle | ChatState::Closed => 0,
                };
                (state, s.since)
            };
            let first = out.entry(ChatId::of(&session.uuid));
            let first = first.or_insert_with(|| session.clone());
            let started = first.started.min(session.started);
            if rank(first) <= rank(session) {
                *first = session.clone();
            }
            first.started = started;
        }
        out
    }
}

fn read(path: &std::path::Path, written: Millis) -> Option<Session> {
    let bytes = std::fs::read(path).ok()?;
    let Loose(raw): Loose<RawSession> = serde_json::from_slice(&bytes).ok()?;
    let uuid = raw.uuid.non_empty()?;
    let door = if raw.kind.as_str() == "bg" {
        // The commands for background sessions take the first part of the id.
        Door::Background(uuid.split('-').next().unwrap_or(uuid).into())
    } else if let Some(id) = raw.host_id.non_empty() {
        Door::App(id.into())
    } else {
        Door::Terminal
    };
    Some(Session {
        uuid: uuid.into(),
        cwd: raw.cwd.as_str().into(),
        title: clip(raw.name.as_str(), 120).into(),
        state: match raw.status.as_str() {
            "busy" => ChatState::Busy,
            "waiting" => ChatState::Asking,
            _ => ChatState::Idle,
        },
        door,
        needs_permission: raw.waiting_for.as_str().contains("permission"),
        since: time(raw.status_at)
            .or(time(raw.updated_at))
            .or(time(raw.started_at))
            .unwrap_or(written),
        written,
        started: time(raw.started_at),
    })
}

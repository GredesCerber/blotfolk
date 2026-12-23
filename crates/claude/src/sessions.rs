//! `sessions/<pid>.json`: one file per live Claude Code process. The `*.key` files
//! next to them are never opened.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use guild_core::event::{ChatId, ChatState, Millis};
use serde::Deserialize;

use crate::feed::Stamp;
use crate::lenient::{Count, Loose, Text};
use crate::names::clip;

#[derive(Clone, Debug)]
pub struct Session {
    pub uuid: Arc<str>,
    pub cwd: Arc<str>,
    pub title: Arc<str>,
    pub state: ChatState,
    /// When the state changed.
    pub since: Millis,
    /// When the file itself changed.
    pub written: Millis,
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
    #[serde(rename = "statusUpdatedAt")]
    status_at: Count,
    #[serde(rename = "updatedAt")]
    updated_at: Count,
    #[serde(rename = "startedAt")]
    started_at: Count,
}

impl RawSession<'_> {
    fn time(&self) -> Option<Millis> {
        [self.status_at, self.updated_at, self.started_at]
            .iter()
            .find(|c| c.0 > 0)
            .and_then(|c| Millis::try_from(c.0).ok())
    }
}

pub struct Sessions {
    dir: PathBuf,
    files: BTreeMap<OsString, (Stamp, Option<Session>)>,
    /// False when there is no such folder: then nothing is known about processes.
    pub known: bool,
}

impl Sessions {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            files: BTreeMap::new(),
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
            if seen == stamp && before.is_some() {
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

    /// Live chats; when two processes share one, the later change wins.
    pub fn live(&self) -> BTreeMap<ChatId, Session> {
        let mut out: BTreeMap<ChatId, Session> = BTreeMap::new();
        for session in self.files.values().filter_map(|(_, s)| s.as_ref()) {
            let id = ChatId::of(&session.uuid);
            if out.get(&id).is_none_or(|s| s.since <= session.since) {
                out.insert(id, session.clone());
            }
        }
        out
    }
}

fn read(path: &std::path::Path, written: Millis) -> Option<Session> {
    let bytes = std::fs::read(path).ok()?;
    let Loose(raw): Loose<RawSession> = serde_json::from_slice(&bytes).ok()?;
    let uuid = raw.uuid.non_empty()?;
    Some(Session {
        uuid: uuid.into(),
        cwd: raw.cwd.as_str().into(),
        title: clip(raw.name.as_str(), 120).into(),
        state: match raw.status.as_str() {
            "busy" => ChatState::Busy,
            "waiting" => ChatState::Asking,
            _ => ChatState::Idle,
        },
        since: raw.time().unwrap_or(written),
        written,
    })
}

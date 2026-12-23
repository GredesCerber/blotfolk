//! `wf_*/journal.jsonl`: the only place that says when a Workflow agent ended.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use guild_core::event::AgentId;
use serde::Deserialize;

use crate::feed::{Feed, Source, Stamp};
use crate::lenient::{Loose, Text};
use crate::names::clip;

/// What a `started` line says about an agent, for metas that lack it.
#[derive(Clone, Debug, Default)]
pub struct Note {
    pub label: String,
    pub phase: String,
}

#[derive(Default)]
pub struct Journal {
    source: Source,
    size: u64,
    pub done: HashSet<AgentId>,
    pub notes: HashMap<AgentId, Note>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawEntry<'a> {
    #[serde(borrow, rename = "type")]
    kind: Text<'a>,
    #[serde(borrow, rename = "agentId")]
    agent: Text<'a>,
    #[serde(borrow)]
    label: Text<'a>,
    #[serde(borrow)]
    phase: Text<'a>,
}

impl Journal {
    pub fn new(path: PathBuf) -> Self {
        Self {
            source: Source::new(path),
            ..Self::default()
        }
    }

    pub fn unread(&self) -> u64 {
        self.source.unread(self.size)
    }

    /// Reads what was added. Returns the bytes read.
    pub fn poll(&mut self, feed: &mut Feed, limit: u64) -> u64 {
        self.size = Stamp::of(&self.source.path).map_or(0, |s| s.size);
        if self.source.is_beyond(self.size) {
            self.source = Source::new(std::mem::take(&mut self.source.path));
        }
        if self.unread() == 0 {
            return 0;
        }
        let (done, notes) = (&mut self.done, &mut self.notes);
        let read = feed.pump(
            &mut self.source,
            limit,
            |_| false,
            |line| {
                entry(line, done, notes);
                true
            },
        );
        // Small and rarely written: not worth an open file.
        self.source.close();
        let read = read.unwrap_or(0);
        if read == 0 {
            // It cannot be read now; the next round tries again.
            self.size = 0;
        }
        read
    }
}

fn entry(line: &[u8], done: &mut HashSet<AgentId>, notes: &mut HashMap<AgentId, Note>) {
    let Ok(Loose(raw)) = serde_json::from_slice::<Loose<RawEntry>>(line) else {
        return;
    };
    let Some(agent) = raw.agent.non_empty().map(AgentId::of) else {
        return;
    };
    match raw.kind.as_str() {
        "started" => {
            // Started again: the earlier result does not count.
            done.remove(&agent);
            let note = Note {
                label: clip(raw.label.as_str(), 60).to_owned(),
                phase: clip(raw.phase.as_str(), 60).to_owned(),
            };
            notes.insert(agent, note);
        }
        "result" => {
            done.insert(agent);
        }
        _ => {}
    }
}

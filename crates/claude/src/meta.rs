//! `agent-<id>.meta.json`: what is known about an agent besides its transcript.

use std::path::Path;

use serde::Deserialize;

use crate::lenient::{Flag, Loose, Text};
use crate::names::{clip, short_model};

/// Real files are under 2 KB; anything huge is not a meta.
const MAX_SIZE: u64 = 1024 * 1024;
/// The description is 3-5 words. Longer text would be something else.
const MAX_TASK: usize = 120;

#[derive(Clone, Debug, Default)]
pub struct Meta {
    pub agent_type: String,
    pub task: String,
    pub model: String,
    pub parent: Option<String>,
    pub phase: Option<String>,
    pub finished: bool,
    pub stopped: bool,
    /// The file is a copy made for a fork of the chat; the stop is not the person's.
    pub copied: bool,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawMeta<'a> {
    #[serde(borrow, rename = "agentType")]
    agent_type: Text<'a>,
    #[serde(borrow)]
    description: Text<'a>,
    #[serde(borrow)]
    model: Text<'a>,
    #[serde(borrow, rename = "parentAgentId")]
    parent: Text<'a>,
    #[serde(borrow, rename = "workflowPhase")]
    phase: Text<'a>,
    finished: Flag,
    #[serde(rename = "stoppedByUser")]
    stopped: Flag,
    #[serde(rename = "stoppedForCopy")]
    copied: Flag,
}

impl Meta {
    /// `None` when the file is missing or not readable yet.
    pub fn read(path: &Path) -> Option<Meta> {
        let size = std::fs::metadata(path).ok()?.len();
        if size > MAX_SIZE {
            return None;
        }
        Self::parse(&std::fs::read(path).ok()?)
    }

    fn parse(bytes: &[u8]) -> Option<Meta> {
        let Loose(raw): Loose<RawMeta> = serde_json::from_slice(bytes).ok()?;
        Some(Meta {
            agent_type: clip(raw.agent_type.as_str(), 60).to_owned(),
            task: clip(raw.description.as_str(), MAX_TASK).to_owned(),
            model: short_model(raw.model.as_str()),
            parent: raw.parent.non_empty().map(str::to_owned),
            phase: raw.phase.non_empty().map(|p| clip(p, 60).to_owned()),
            finished: raw.finished.0,
            stopped: raw.stopped.0,
            copied: raw.copied.0,
        })
    }

    /// Judged without the transcript: handed over a result, as far as anyone can tell.
    pub fn looks_done(&self) -> bool {
        self.finished && (!self.stopped || self.copied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_key_may_be_missing_or_odd() {
        let empty = Meta::parse(b"{}").expect("an empty object is a meta");
        assert!(empty.agent_type.is_empty() && !empty.finished);
        let odd = br#"{"agentType":null,"model":5,"finished":"yes","description":["x"]}"#;
        let odd = Meta::parse(odd).expect("odd types are ignored");
        assert!(odd.model.is_empty() && !odd.finished);
        assert!(Meta::parse(b"{\"agentType\":\"sc").is_none());
        assert!(Meta::parse(b"").is_none());
    }

    #[test]
    fn a_stop_for_a_copy_still_counts_as_done() {
        let done = |json: &str| Meta::parse(json.as_bytes()).is_some_and(|m| m.looks_done());
        assert!(done(r#"{"finished":true}"#));
        assert!(done(
            r#"{"finished":true,"stoppedByUser":true,"stoppedForCopy":true}"#
        ));
        assert!(!done(r#"{"finished":true,"stoppedByUser":true}"#));
        assert!(!done(r#"{"stoppedByUser":true}"#));
    }
}

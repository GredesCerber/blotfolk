//! The last message of an agent or a chat. This is the only place that takes text out of
//! a transcript, and only when the person asks to read it; nothing is kept here.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use guild_core::event::{AgentId, ChatId};
use serde::Deserialize;

use crate::lenient::{Flag, Loose, Text};
use crate::reader::Reader;

/// The end of the transcript that is searched. A last message is much shorter.
const TAIL: u64 = 4 * 1024 * 1024;
/// More than this is not read on a small sheet.
const LONGEST: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Agent(AgentId),
    Chat(ChatId),
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawLine<'a> {
    #[serde(borrow, rename = "type")]
    kind: Text<'a>,
    #[serde(rename = "isSidechain")]
    side: Flag,
    #[serde(borrow)]
    message: Loose<RawMessage<'a>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawMessage<'a> {
    #[serde(borrow)]
    id: Text<'a>,
    #[serde(borrow)]
    content: Vec<Loose<RawBlock<'a>>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawBlock<'a> {
    #[serde(borrow, rename = "type")]
    kind: Text<'a>,
    #[serde(borrow)]
    text: Text<'a>,
    #[serde(borrow)]
    name: Text<'a>,
    #[serde(borrow)]
    input: Loose<RawInput<'a>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawInput<'a> {
    #[serde(borrow)]
    message: Text<'a>,
}

impl Reader {
    /// What was said last: the report of an agent, the latest reply of a chat.
    pub fn said(&self, who: Who) -> Option<String> {
        match who {
            Who::Agent(id) => last_words(self.runs.get(&id)?.path(), true),
            Who::Chat(id) => {
                let known = self.chats.get(&id).and_then(|c| c.file().cloned());
                last_words(&known.or_else(|| self.tree.main_file(id))?, false)
            }
        }
    }
}

fn last_words(path: &Path, side: bool) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let start = size.saturating_sub(TAIL);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.take(TAIL).read_to_end(&mut bytes).ok()?;
    let mut lines = bytes.split(|b| *b == b'\n');
    if start > 0 {
        // Most likely the end of a line that began earlier.
        lines.next();
    }
    let mut last: Option<(String, String)> = None;
    for line in lines.filter(|l| find(l, b"\"assistant\"")) {
        let Ok(Loose(raw)) = serde_json::from_slice::<Loose<RawLine>>(line) else {
            continue;
        };
        if raw.kind.as_str() != "assistant" || (!side && raw.side.0) {
            continue;
        }
        let Loose(message) = raw.message;
        for Loose(block) in message.content {
            let handed = block.name.as_str() == "SubagentHandback";
            let text = match block.kind.as_str() {
                "tool_use" if handed => block.input.0.message.as_str(),
                "text" => block.text.as_str(),
                _ => continue,
            };
            if text.trim().is_empty() {
                continue;
            }
            match &mut last {
                // One reply is written in several lines.
                Some((id, all)) if !handed && id == message.id.as_str() => {
                    all.push_str("\n\n");
                    all.push_str(text);
                }
                _ => last = Some((message.id.as_str().to_string(), text.to_string())),
            }
        }
    }
    let (_, mut text) = last?;
    if text.len() > LONGEST {
        let end = (0..=LONGEST).rev().find(|i| text.is_char_boundary(*i));
        text.truncate(end.unwrap_or(0));
        text.push('…');
    }
    Some(text)
}

fn find(text: &[u8], what: &[u8]) -> bool {
    text.windows(what.len()).any(|w| w == what)
}

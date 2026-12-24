//! Writes an invented `.claude` folder and reads it back. Nothing here comes from a
//! real transcript.
#![allow(dead_code, reason = "every test file uses its own part")]

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use guild_claude::Reader;
use guild_core::event::{AgentId, ChatId, Event, EventKind, Millis};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The invented present; everything happens around it.
pub const T0: Millis = 1_900_000_000_000;
pub const SEC: Millis = 1000;
pub const MIN: Millis = 60 * SEC;
pub const HOUR: Millis = 60 * MIN;
pub const PLENTY: u64 = 1 << 40;

pub const CHAT: &str = "11111111-aaaa-4bbb-8ccc-000000000001";
pub const CHAT2: &str = "22222222-aaaa-4bbb-8ccc-000000000002";

/// Put into every invented prompt, reply, command and result.
pub const SECRET: &str = "XYZZY-SECRET";

pub fn stamp(at: Millis) -> String {
    jiff::Timestamp::from_millisecond(at)
        .expect("a valid time")
        .to_string()
}

pub fn set_time(path: &Path, at: Millis) {
    let time = UNIX_EPOCH + Duration::from_millis(at as u64);
    let file = OpenOptions::new()
        .append(true)
        .open(path)
        .expect("the file exists");
    file.set_modified(time).expect("times can be set");
}

pub struct Home {
    dir: TempDir,
    /// Processes that crashed: their session files stay.
    dead: Arc<Mutex<BTreeSet<u32>>>,
}

impl Home {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temp folder");
        fs::create_dir_all(dir.path().join("sessions")).expect("a folder");
        fs::create_dir_all(dir.path().join("projects")).expect("a folder");
        Self {
            dir,
            dead: Arc::default(),
        }
    }

    pub fn crash(&self, pid: u32) {
        self.dead.lock().expect("not poisoned").insert(pid);
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn reader(&self) -> Reader {
        self.reader_since(T0 - HOUR)
    }

    pub fn reader_since(&self, since: Millis) -> Reader {
        let dead = self.dead.clone();
        let is_alive = move |pid, _| !dead.lock().expect("not poisoned").contains(&pid);
        Reader::with_probe(self.path().to_owned(), since, Box::new(is_alive))
    }

    /// A live process of a chat; again to change it.
    pub fn session(&self, pid: u32, chat: &str, status: &str, at: Millis) {
        self.session_json(
            pid,
            at,
            &json!({"pid": pid, "sessionId": chat, "cwd": "C:\\code\\bakery",
                "name": "Bread plan", "status": status, "statusUpdatedAt": at,
                "startedAt": T0 - HOUR}),
        );
    }

    pub fn session_json(&self, pid: u32, at: Millis, content: &Value) {
        let path = self.session_path(pid);
        fs::write(&path, content.to_string()).expect("written");
        set_time(&path, at);
        fs::write(path.with_extension("key"), "not for reading").expect("written");
    }

    pub fn session_path(&self, pid: u32) -> PathBuf {
        self.path().join(format!("sessions/{pid}.json"))
    }

    pub fn close_process(&self, pid: u32) {
        fs::remove_file(self.session_path(pid)).expect("there was a process");
    }

    pub fn chat_file(&self, chat: &str) -> Script {
        let folder = self.path().join("projects/C--code-bakery");
        Script::new(folder.join(format!("{chat}.jsonl")), "chat")
    }

    pub fn agent(&self, chat: &str, id: &str) -> Script {
        let folder = format!("projects/C--code-bakery/{chat}/subagents");
        Script::new(
            self.path().join(folder).join(format!("agent-{id}.jsonl")),
            id,
        )
    }

    pub fn flow_agent(&self, chat: &str, flow: &str, id: &str) -> Script {
        let folder = format!("projects/C--code-bakery/{chat}/subagents/workflows/{flow}");
        Script::new(
            self.path().join(folder).join(format!("agent-{id}.jsonl")),
            id,
        )
    }

    pub fn journal(&self, chat: &str, flow: &str) -> Script {
        let folder = format!("projects/C--code-bakery/{chat}/subagents/workflows/{flow}");
        Script::new(self.path().join(folder).join("journal.jsonl"), "journal")
    }
}

/// A transcript that is written line by line.
pub struct Script {
    pub path: PathBuf,
    pub id: String,
    pub cwd: String,
}

impl Script {
    fn new(path: PathBuf, id: &str) -> Self {
        fs::create_dir_all(path.parent().expect("a folder")).expect("created");
        Self {
            path,
            id: id.to_owned(),
            cwd: "C:\\code\\bakery".to_owned(),
        }
    }

    pub fn agent_id(&self) -> AgentId {
        AgentId::of(&self.id)
    }

    pub fn raw(&self, at: Millis, bytes: &[u8]) -> &Self {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .expect("opened");
        file.write_all(bytes).expect("written");
        drop(file);
        set_time(&self.path, at);
        self
    }

    pub fn line(&self, at: Millis, line: &Value) -> &Self {
        self.raw(at, format!("{line}\n").as_bytes())
    }

    /// Fills in what every line of a transcript has.
    pub fn row(&self, at: Millis, mut row: Value) -> &Self {
        if let Some(map) = row.as_object_mut() {
            map.insert("timestamp".into(), stamp(at).into());
            map.insert("cwd".into(), self.cwd.clone().into());
            map.insert("isSidechain".into(), (self.id != "chat").into());
        }
        self.line(at, &row)
    }

    pub fn meta(&self, at: Millis, meta: Value) -> &Self {
        let path = self.path.with_extension("meta.json");
        fs::write(&path, meta.to_string()).expect("written");
        set_time(&path, at);
        self
    }

    /// The usual meta; `extra` adds or replaces keys.
    pub fn scout(&self, at: Millis, extra: Value) -> &Self {
        let mut meta = json!({"agentType": "scout", "description": "count the loaves",
            "model": "haiku", "spawnDepth": 1, "toolUseId": "toolu_1"});
        if let (Some(meta), Some(extra)) = (meta.as_object_mut(), extra.as_object()) {
            meta.extend(extra.clone());
        }
        self.meta(at, meta)
    }

    pub fn prompt(&self, at: Millis) -> &Self {
        let content = format!("Count the loaves. {SECRET}");
        self.row(
            at,
            json!({"type": "user", "message": {"role": "user", "content": content}}),
        )
    }

    pub fn request(&self, at: Millis) -> &Self {
        let row = json!({"type": "api-request", "timestamp": stamp(at), "params": {}});
        self.line(at, &row)
    }

    pub fn reply(&self, at: Millis, id: &str, stop: &str, block: Value, tokens: u64) -> &Self {
        self.row(
            at,
            json!({"type": "assistant", "message": {"id": id, "role": "assistant",
                "model": "claude-haiku-5-5", "stop_reason": stop, "content": [block],
                "usage": {"input_tokens": 1, "output_tokens": tokens,
                    "cache_creation_input_tokens": 10, "cache_read_input_tokens": 500}}}),
        )
    }

    /// A reply that calls one tool; the call has the id of the reply.
    pub fn tool(&self, at: Millis, id: &str, name: &str, input: Value) -> &Self {
        let block = json!({"type": "tool_use", "id": id, "name": name, "input": input});
        self.reply(at, id, "tool_use", block, 5)
    }

    pub fn shell(&self, at: Millis, id: &str, command: &str) -> &Self {
        let input = json!({"command": command, "description": SECRET});
        self.tool(at, id, "Bash", input)
    }

    pub fn result(&self, at: Millis, id: &str) -> &Self {
        self.answer(at, id, false, &format!("fine {SECRET}"))
    }

    pub fn answer(&self, at: Millis, id: &str, is_error: bool, text: &str) -> &Self {
        let block = json!({"type": "tool_result", "tool_use_id": id,
            "is_error": is_error, "content": text});
        self.row(
            at,
            json!({"type": "user", "message": {"role": "user", "content": [block]}}),
        )
    }

    pub fn end_turn(&self, at: Millis, id: &str) -> &Self {
        let block = json!({"type": "text", "text": format!("Nine loaves. {SECRET}")});
        self.reply(at, id, "end_turn", block, 5)
    }

    pub fn hand_back(&self, at: Millis, id: &str) -> &Self {
        let input = json!({"message": format!("Nine loaves. {SECRET}")});
        self.tool(at, id, "SubagentHandback", input)
            .result(at + 10, id)
    }

    pub fn api_error(&self, at: Millis, error: &str) -> &Self {
        let block = json!({"type": "text", "text": format!("API Error {SECRET}")});
        self.row(
            at,
            json!({"type": "assistant", "isApiErrorMessage": true, "error": error,
                "message": {"id": format!("e{at}"), "model": "<synthetic>",
                    "stop_reason": "stop_sequence", "content": [block],
                    "usage": {"input_tokens": 0, "output_tokens": 0}}}),
        )
    }

    pub fn interrupted(&self, at: Millis) -> &Self {
        let block = json!({"type": "text", "text": "[Request interrupted by user]"});
        self.row(
            at,
            json!({"type": "user", "message": {"role": "user", "content": [block]}}),
        )
    }

    /// Prompt, one file read, and the next request in flight.
    pub fn working(&self, at: Millis) -> &Self {
        self.prompt(at)
            .request(at + 10)
            .tool(at + 2 * SEC, "m1", "Read", json!({"file_path": SECRET}))
            .result(at + 3 * SEC, "m1")
            .request(at + 3 * SEC + 10)
    }

    pub fn delete(&self) {
        fs::remove_file(&self.path).expect("it was there");
    }

    pub fn create_empty(&self, at: Millis) -> &Self {
        File::create(&self.path).expect("created");
        set_time(&self.path, at);
        self
    }
}

/// The events of one agent in short: `start`, `think`, `Read`, `used 15`, `check ok`,
/// `end Done`. Tokens are left out unless asked for.
pub fn story(events: &[Event], agent: AgentId) -> Vec<String> {
    full_story(events, agent)
        .into_iter()
        .filter(|s| !s.starts_with("used"))
        .collect()
}

pub fn full_story(events: &[Event], id: AgentId) -> Vec<String> {
    let mut out = Vec::new();
    for event in events {
        out.push(match &event.kind {
            EventKind::Started { agent, .. } if *agent == id => "start".to_owned(),
            EventKind::Did { agent, tool, .. } if *agent == id => match tool.as_ref() {
                "" => "think".to_owned(),
                tool => tool.to_owned(),
            },
            EventKind::Used { agent, tokens } if *agent == id => {
                format!("used {}", tokens.headline())
            }
            EventKind::Checked { agent, passed } if *agent == id => {
                format!("check {}", if *passed { "ok" } else { "failed" })
            }
            EventKind::Ended { agent, outcome } if *agent == id => format!("end {outcome:?}"),
            _ => continue,
        });
    }
    out
}

/// Polls twice a minute, as if the app was running all the time.
pub fn watch(reader: &mut Reader, from: Millis, to: Millis) -> Vec<Event> {
    let mut events = Vec::new();
    let mut now = from;
    while now < to {
        events.extend(reader.poll(now, PLENTY));
        now += 30 * SEC;
    }
    events.extend(reader.poll(to, PLENTY));
    events
}

/// Times must not go back within an agent.
pub fn assert_ordered(events: &[Event], id: AgentId) {
    let mut last = Millis::MIN;
    for event in events {
        let ours = match &event.kind {
            EventKind::Started { agent, .. }
            | EventKind::Did { agent, .. }
            | EventKind::Used { agent, .. }
            | EventKind::Checked { agent, .. }
            | EventKind::Ended { agent, .. } => *agent == id,
            _ => false,
        };
        if ours {
            assert!(event.at >= last, "{event:?} is before {last}");
            last = event.at;
        }
    }
}

pub fn end_time(events: &[Event], id: AgentId) -> Option<Millis> {
    events
        .iter()
        .rev()
        .find(|e| matches!(e.kind, EventKind::Ended { agent, .. } if agent == id))
        .map(|e| e.at)
}

/// Short lines about a chat: `chat bakery/Bread plan`, `Busy`, `did Reading`.
pub fn chat_story(events: &[Event], id: &str) -> Vec<String> {
    let id = ChatId::of(id);
    let mut out = Vec::new();
    for event in events {
        out.push(match &event.kind {
            EventKind::Chat {
                chat,
                project,
                title,
            } if *chat == id => format!("chat {project}/{title}"),
            EventKind::ChatState { chat, state } if *chat == id => format!("{state:?}"),
            EventKind::ChatDid { chat, action } if *chat == id => format!("did {action:?}"),
            _ => continue,
        });
    }
    out
}

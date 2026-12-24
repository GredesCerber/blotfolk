//! The one set of events. Live transcripts, the demo and a replay all produce a
//! list of these; everything after this point cannot tell them apart.

use std::sync::Arc;

/// Unix time in milliseconds.
pub type Millis = i64;

/// FNV-1a: stable between runs, so ids survive a restart.
pub fn stable_hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AgentId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChatId(pub u64);

impl AgentId {
    pub fn of(text: &str) -> Self {
        Self(stable_hash(text))
    }
}

impl ChatId {
    pub fn of(text: &str) -> Self {
        Self(stable_hash(text))
    }
}

/// What kind of worker an agent is. Decides its look and where it likes to sit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    Scout,
    Reader,
    Advisor,
    Reviewer,
    Fixer,
    Maker,
    Planner,
    Other,
}

impl Role {
    pub const ALL: [Role; 8] = [
        Role::Scout,
        Role::Reader,
        Role::Advisor,
        Role::Reviewer,
        Role::Fixer,
        Role::Maker,
        Role::Planner,
        Role::Other,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Maps an agent type (`scout`, `ecc:rust-reviewer`, `general-purpose`...) to a
    /// role. `phase` is the phase of a Workflow run, whose agents share one type.
    pub fn from_type(agent_type: &str, phase: Option<&str>) -> Role {
        let full = agent_type.to_ascii_lowercase();
        let name = full.rsplit(':').next().unwrap_or(&full);
        if name == "workflow-subagent" {
            return phase.map_or(Role::Maker, Role::from_phase);
        }
        let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
        if has(&["advisor"]) {
            Role::Advisor
        } else if has(&["resolver", "cleaner", "optimizer", "debug", "fixer"]) {
            Role::Fixer
        } else if has(&[
            "review", "critic", "verif", "audit", "hunter", "evaluat", "sanitiz", "analyzer",
        ]) {
            Role::Reviewer
        } else if has(&["scout", "explore", "search", "miner"]) {
            Role::Scout
        } else if has(&["reader", "fetch", "lookup", "guide", "analyst", "research"])
            && !name.contains("tdd")
        {
            Role::Reader
        } else if has(&["plan", "architect", "chief"]) {
            Role::Planner
        } else if has(&[
            "general",
            "implement",
            "claude",
            "tdd",
            "writer",
            "editor",
            "generator",
            "runner",
            "simplif",
            "updater",
            "fork",
            "packag",
            "operator",
            "work",
            "code",
        ]) {
            Role::Maker
        } else {
            Role::Other
        }
    }

    fn from_phase(phase: &str) -> Role {
        let p = phase.to_ascii_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| p.contains(w));
        if has(&["review", "verif", "check", "judge", "proof", "audit"]) {
            Role::Reviewer
        } else if has(&["find", "survey", "scan", "search", "explore"]) {
            Role::Scout
        } else if has(&["read", "research", "extract", "summar"]) {
            Role::Reader
        } else if has(&["plan", "design"]) {
            Role::Planner
        } else if has(&["fix", "repair"]) {
            Role::Fixer
        } else {
            Role::Maker
        }
    }
}

/// What someone is doing right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    /// Waiting for the model's next reply.
    Thinking,
    Reading,
    Searching,
    /// Web search, web pages, a browser.
    Browsing,
    Writing,
    /// A shell command.
    Running,
    /// Started or steers other agents, keeps a task list.
    Delegating,
    /// Waits for a person, a timer or another agent.
    Waiting,
    /// Hands the result over.
    Reporting,
}

impl Action {
    pub const ALL: [Action; 9] = [
        Action::Thinking,
        Action::Reading,
        Action::Searching,
        Action::Browsing,
        Action::Writing,
        Action::Running,
        Action::Delegating,
        Action::Waiting,
        Action::Reporting,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Maps a tool name to an action. Unknown tools count as running something.
    pub fn from_tool(tool: &str) -> Action {
        let lower = tool.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("mcp__") {
            let has = |words: &[&str]| words.iter().any(|w| rest.contains(w));
            return if has(&["browser", "chrome", "navigate", "fetch", "web"]) {
                Action::Browsing
            } else if has(&["search", "find", "list", "query"]) {
                Action::Searching
            } else if has(&["read", "get", "docs"]) {
                Action::Reading
            } else if has(&["write", "create", "update", "edit"]) {
                Action::Writing
            } else {
                Action::Running
            };
        }
        match lower.as_str() {
            "read" | "notebookread" | "readmcpresourcetool" | "skill" => Action::Reading,
            "grep" | "glob" | "ls" | "toolsearch" => Action::Searching,
            "webfetch" | "websearch" => Action::Browsing,
            "write" | "edit" | "multiedit" | "notebookedit" => Action::Writing,
            "agent" | "task" | "workflow" | "todowrite" | "taskcreate" | "taskupdate"
            | "taskstop" | "sendmessage" => Action::Delegating,
            "monitor" | "schedulewakeup" | "askuserquestion" | "taskoutput" => Action::Waiting,
            "subagenthandback" | "structuredoutput" => Action::Reporting,
            _ => Action::Running,
        }
    }
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Outcome {
    Done,
    /// The API returned an error the agent did not recover from.
    Failed,
    /// A plan limit cut it off.
    Limit,
    /// A person stopped it.
    Stopped,
    /// The transcript just ends: the chat was closed or crashed.
    Vanished,
}

impl Outcome {
    pub fn is_good(self) -> bool {
        self == Outcome::Done
    }
}

/// State of a main chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChatState {
    Busy,
    Idle,
    /// Needs the person: a question or a permission prompt.
    Asking,
    /// Its process is gone.
    Closed,
}

/// Where a chat is open, so that its person can go there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Door {
    /// Its process is gone.
    #[default]
    Closed,
    /// In the desktop app, under this id.
    App(Arc<str>),
    /// A background session that can be attached to by this id.
    Background(Arc<str>),
    /// In somebody's terminal: it cannot be reached from outside.
    Terminal,
}

/// Where a chat lives. For actions only: nothing of it is shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Whereabouts {
    pub door: Door,
    /// The folder it works in.
    pub folder: Arc<str>,
    /// The folder of its project: the same, or the repository of a worktree.
    pub root: Arc<str>,
    /// Id of the conversation.
    pub session: Arc<str>,
    /// It waits for a permission, not for an answer.
    pub needs_permission: bool,
}

/// Token totals. Cache reads are kept apart: they dominate and cost little.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

impl Tokens {
    /// The number shown: everything except cache reads.
    pub fn headline(&self) -> u64 {
        self.input + self.output + self.cache_write
    }

    pub fn add(&mut self, other: &Tokens) {
        self.input += other.input;
        self.output += other.output;
        self.cache_write += other.cache_write;
        self.cache_read += other.cache_read;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentIntro {
    pub chat: ChatId,
    /// The agent that started this one, if it was not the main chat.
    pub parent: Option<AgentId>,
    pub role: Role,
    /// The type as written in the transcript, e.g. `ecc:rust-reviewer`.
    pub type_name: Arc<str>,
    /// The short description given at launch (3-5 words), never the prompt.
    pub task: Arc<str>,
    /// Short model name (`opus`, `sonnet`...); empty when unknown.
    pub model: Arc<str>,
    /// Phase name when the agent belongs to a Workflow run.
    pub phase: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    /// A main chat exists. Sent again when its title or project changes.
    Chat {
        chat: ChatId,
        project: Arc<str>,
        title: Arc<str>,
    },
    ChatState {
        chat: ChatId,
        state: ChatState,
    },
    /// Where the chat can be reached. Sent again when something changes.
    ChatAt {
        chat: ChatId,
        place: Box<Whereabouts>,
    },
    ChatDid {
        chat: ChatId,
        action: Action,
    },
    /// An agent exists. Sent again when more becomes known about it.
    Started {
        agent: AgentId,
        intro: Box<AgentIntro>,
    },
    Did {
        agent: AgentId,
        action: Action,
        /// Tool name, empty for thinking.
        tool: Arc<str>,
    },
    /// Totals so far, not a difference: repeating the event is harmless.
    Used {
        agent: AgentId,
        tokens: Tokens,
    },
    /// A test, lint or build command finished.
    Checked {
        agent: AgentId,
        passed: bool,
    },
    Ended {
        agent: AgentId,
        outcome: Outcome,
    },
    /// So many good runs of a role that began on this day ended before the watched
    /// period. They are not told one by one.
    Veteran {
        role: Role,
        day: Day,
        runs: u32,
    },
}

/// A day by universal time, counted from the first one of 1970.
pub type Day = i64;

pub fn day_of(at: Millis) -> Day {
    at.div_euclid(24 * 3_600_000)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub at: Millis,
    pub kind: EventKind,
}

impl Event {
    pub fn new(at: Millis, kind: EventKind) -> Self {
        Self { at, kind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_come_from_agent_types() {
        let cases = [
            ("scout", Role::Scout),
            ("Explore", Role::Scout),
            ("ecc:code-explorer", Role::Scout),
            ("reader", Role::Reader),
            ("web-fetch", Role::Reader),
            ("claude-code-guide", Role::Reader),
            ("ecc:docs-lookup", Role::Reader),
            ("advisor", Role::Advisor),
            ("ecc:rust-reviewer", Role::Reviewer),
            ("apw-critic", Role::Reviewer),
            ("ecc:silent-failure-hunter", Role::Reviewer),
            ("ecc:rust-build-resolver", Role::Fixer),
            ("ecc:refactor-cleaner", Role::Fixer),
            ("general-purpose", Role::Maker),
            ("implementer", Role::Maker),
            ("ecc:tdd-guide", Role::Maker),
            ("Plan", Role::Planner),
            ("ecc:architect", Role::Planner),
            ("statusline-setup", Role::Other),
            ("", Role::Other),
        ];
        for (name, role) in cases {
            assert_eq!(Role::from_type(name, None), role, "{name}");
        }
    }

    #[test]
    fn workflow_agents_get_the_role_of_their_phase() {
        let t = "workflow-subagent";
        assert_eq!(Role::from_type(t, Some("Verify")), Role::Reviewer);
        assert_eq!(Role::from_type(t, Some("Survey")), Role::Scout);
        assert_eq!(Role::from_type(t, Some("Fix")), Role::Fixer);
        assert_eq!(Role::from_type(t, None), Role::Maker);
    }

    #[test]
    fn tools_map_to_actions() {
        assert_eq!(Action::from_tool("Read"), Action::Reading);
        assert_eq!(Action::from_tool("Bash"), Action::Running);
        assert_eq!(Action::from_tool("PowerShell"), Action::Running);
        assert_eq!(Action::from_tool("SubagentHandback"), Action::Reporting);
        assert_eq!(
            Action::from_tool("mcp__Claude_Browser__navigate"),
            Action::Browsing
        );
        assert_eq!(Action::from_tool("SomethingNew"), Action::Running);
    }
}

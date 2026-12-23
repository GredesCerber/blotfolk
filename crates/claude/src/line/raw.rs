//! The JSON of a line. Texts are reduced to answers while they are being read.

use serde::de::{IgnoredAny, MapAccess, SeqAccess};
use serde::{Deserialize, Deserializer};

use crate::check::{self, Check, Shell};
use crate::lenient::{Count, Flag, Loose, Take, Text, take};

const INTERRUPTED: &str = "[Request interrupted by user";

/// How the result of a command that never ran begins: refused by a hook, a rule or a
/// person. Not a failed check.
const REFUSED: [&str; 6] = [
    "<tool_use_error>",
    "PreToolUse",
    "Permission ",
    "The user doesn",
    "This agent is",
    "This is not a",
];

/// How the result of a command begins that was still running when it was written.
const UNFINISHED: [&str; 3] = [
    "Command was moved",
    "Command did not complete within",
    "Command running in background",
];

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct RawLine<'a> {
    #[serde(borrow, rename = "type")]
    pub kind: Text<'a>,
    #[serde(borrow)]
    pub timestamp: Text<'a>,
    #[serde(borrow)]
    pub cwd: Text<'a>,
    #[serde(rename = "isSidechain")]
    pub side: Flag,
    #[serde(rename = "isApiErrorMessage")]
    pub api_error: Flag,
    #[serde(borrow)]
    pub error: Text<'a>,
    #[serde(borrow, rename = "customTitle")]
    pub custom_title: Text<'a>,
    #[serde(borrow, rename = "aiTitle")]
    pub ai_title: Text<'a>,
    #[serde(borrow)]
    pub message: Loose<RawMessage<'a>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct RawMessage<'a> {
    #[serde(borrow)]
    pub id: Text<'a>,
    #[serde(borrow)]
    pub model: Text<'a>,
    #[serde(borrow)]
    pub stop_reason: Text<'a>,
    pub usage: Loose<RawUsage>,
    #[serde(borrow)]
    pub content: Content<'a>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct RawUsage {
    pub input_tokens: Count,
    pub output_tokens: Count,
    pub cache_creation_input_tokens: Count,
    pub cache_read_input_tokens: Count,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct RawBlock<'a> {
    #[serde(borrow, rename = "type")]
    pub kind: Text<'a>,
    #[serde(borrow)]
    pub id: Text<'a>,
    #[serde(borrow)]
    pub name: Text<'a>,
    pub input: RawInput,
    #[serde(borrow)]
    pub tool_use_id: Text<'a>,
    pub is_error: Flag,
    pub text: Interruption,
    pub content: Opening,
}

/// Message content: a plain string or a list of blocks.
#[derive(Default)]
pub struct Content<'a> {
    pub interrupted: bool,
    pub blocks: Vec<Loose<RawBlock<'a>>>,
}

impl<'de: 'a, 'a> Take<'de> for Content<'a> {
    fn text(text: &str) -> Self {
        Content {
            interrupted: text.starts_with(INTERRUPTED),
            blocks: Vec::new(),
        }
    }

    fn list<A: SeqAccess<'de>>(mut list: A) -> Result<Self, A::Error> {
        let mut content = Content::default();
        while let Some(block) = list.next_element::<Loose<RawBlock<'a>>>()? {
            content.interrupted |= block.0.kind.as_str() == "text" && block.0.text.0;
            content.blocks.push(block);
        }
        Ok(content)
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for Content<'a> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// Whether a text says that the person interrupted the work.
#[derive(Default)]
pub struct Interruption(bool);

impl Take<'_> for Interruption {
    fn text(text: &str) -> Self {
        Interruption(text.starts_with(INTERRUPTED))
    }
}

impl<'de> Deserialize<'de> for Interruption {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// How a tool result begins.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Opening {
    #[default]
    Other,
    /// The tool was not allowed to run.
    Refused,
    /// The command goes on in the background; how it ends is not known here.
    Unfinished,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct OpeningBlock {
    text: Opening,
}

impl<'de> Take<'de> for Opening {
    fn text(text: &str) -> Self {
        let begins = |starts: &[&str]| starts.iter().any(|start| text.starts_with(start));
        if begins(&REFUSED) {
            Opening::Refused
        } else if begins(&UNFINISHED) {
            Opening::Unfinished
        } else {
            Opening::Other
        }
    }

    fn list<A: SeqAccess<'de>>(mut list: A) -> Result<Self, A::Error> {
        let first = list.next_element::<Loose<OpeningBlock>>()?;
        while list.next_element::<IgnoredAny>()?.is_some() {}
        Ok(first.map(|b| b.0.text).unwrap_or_default())
    }
}

impl<'de> Deserialize<'de> for Opening {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// Tool results once more, for what their text says about a check.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct RawReports<'a> {
    #[serde(borrow)]
    pub message: Loose<RawReportList<'a>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct RawReportList<'a> {
    #[serde(borrow)]
    pub content: Vec<Loose<RawReport<'a>>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct RawReport<'a> {
    #[serde(borrow)]
    pub tool_use_id: Text<'a>,
    pub content: Report,
}

/// Passed, failed, or nothing certain.
#[derive(Default)]
pub struct Report(pub Option<bool>);

#[derive(Default, Deserialize)]
#[serde(default)]
struct ReportBlock {
    text: Report,
}

impl<'de> Take<'de> for Report {
    fn text(text: &str) -> Self {
        Report(check::verdict(text))
    }

    fn list<A: SeqAccess<'de>>(mut list: A) -> Result<Self, A::Error> {
        let mut all = None;
        while let Some(block) = list.next_element::<Loose<ReportBlock>>()? {
            // One failure outweighs everything.
            all = match (all, block.0.text.0) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (a, b) => a.or(b),
            };
        }
        Ok(Report(all))
    }
}

impl<'de> Deserialize<'de> for Report {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// Tool input: only what its command has to do with checks, read as either shell.
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub bash: Check,
    pub powershell: Check,
}

impl Take<'_> for Input {
    fn text(text: &str) -> Self {
        Input {
            bash: check::judge(text, Shell::Bash),
            powershell: check::judge(text, Shell::PowerShell),
        }
    }
}

/// The input object around the command.
#[derive(Default)]
pub struct RawInput(pub Input);

struct Command(Input);

impl<'de> Deserialize<'de> for Command {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d).map(Command)
    }
}

impl<'de> Take<'de> for RawInput {
    fn map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
        let (mut input, mut background) = (Input::default(), false);
        while let Some(key) = map.next_key::<Text>()? {
            match key.as_str() {
                "command" => input = map.next_value::<Command>()?.0,
                // Its result only says that the command was started.
                "run_in_background" => background = map.next_value::<Flag>()?.0,
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(RawInput(if background { Input::default() } else { input }))
    }
}

impl<'de> Deserialize<'de> for RawInput {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

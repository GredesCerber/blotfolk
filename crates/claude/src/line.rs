//! One transcript line. Texts are turned into yes/no answers while the JSON is being
//! read, so nothing past this module can see a prompt, a reply or a command.

use std::borrow::Cow;

use guild_core::event::{Millis, Outcome, Tokens, stable_hash};
use serde::de::{IgnoredAny, MapAccess, SeqAccess};
use serde::{Deserialize, Deserializer};

use crate::check;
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

#[derive(Debug)]
pub struct Line<'a> {
    pub at: Option<Millis>,
    pub cwd: Cow<'a, str>,
    /// Belongs to an agent, not to the main chat.
    pub side: bool,
    pub row: Row<'a>,
}

#[derive(Debug)]
pub enum Row<'a> {
    /// A request to the model is in flight.
    Request,
    Reply(Reply<'a>),
    /// Tool results.
    Answers(Vec<Answer>),
    /// Something was said to the agent.
    Prompt,
    Interrupted,
    Title {
        text: Cow<'a, str>,
        /// Given by the person, not made up by the model.
        custom: bool,
    },
    Other,
}

#[derive(Debug)]
pub struct Reply<'a> {
    /// One reply spans several lines with the same id.
    pub id: u64,
    pub model: Cow<'a, str>,
    /// Nothing for messages made up locally.
    pub tokens: Option<Tokens>,
    pub ends_turn: bool,
    pub error: Option<Outcome>,
    pub tools: Vec<ToolUse<'a>>,
}

#[derive(Debug)]
pub struct ToolUse<'a> {
    pub id: u64,
    pub name: Cow<'a, str>,
    /// A shell command that looks like a test, lint or build.
    pub check: bool,
}

#[derive(Debug)]
pub struct Answer {
    pub id: u64,
    pub failed: bool,
    /// The tool did not run at all.
    pub refused: bool,
}

/// Tells by the first bytes that a line is not worth parsing. Most of a transcript
/// is such lines.
pub fn useless(line: &[u8]) -> bool {
    if let Some(rest) = line.strip_prefix(b"{\"type\":\"") {
        let end = rest.iter().take(64).position(|b| *b == b'"');
        return match end.and_then(|end| rest.get(..end)) {
            Some(kind) => !matches!(
                kind,
                b"user" | b"assistant" | b"api-request" | b"custom-title" | b"ai-title"
            ),
            None => rest.len() >= 64,
        };
    }
    // Quotes inside a JSON string are escaped, so these can only be real keys.
    let head = line.get(..512).unwrap_or(line);
    let attachment = find(head, b"\"attachment\":{");
    attachment.is_some_and(|at| find(head, b"\"message\":").is_none_or(|m| at < m))
}

fn find(text: &[u8], what: &[u8]) -> Option<usize> {
    text.windows(what.len()).position(|w| w == what)
}

/// `None` for a line that is not valid JSON.
pub fn parse(line: &[u8]) -> Option<Line<'_>> {
    let Loose(raw): Loose<RawLine> = serde_json::from_slice(line).ok()?;
    let at = raw.timestamp.as_str().parse::<jiff::Timestamp>().ok();
    let row = match raw.kind.as_str() {
        "api-request" => Row::Request,
        "assistant" => Row::Reply(reply(raw.message.0, raw.api_error.0, &raw.error)),
        "user" => said(raw.message.0.content),
        "custom-title" => Row::Title {
            text: raw.custom_title.0,
            custom: true,
        },
        "ai-title" => Row::Title {
            text: raw.ai_title.0,
            custom: false,
        },
        _ => Row::Other,
    };
    Some(Line {
        at: at.map(|t| t.as_millisecond()),
        cwd: raw.cwd.0,
        side: raw.side.0,
        row,
    })
}

fn reply<'a>(message: RawMessage<'a>, api_error: bool, error: &Text) -> Reply<'a> {
    let error = api_error.then(|| match error.as_str() {
        "rate_limit" => Outcome::Limit,
        _ => Outcome::Failed,
    });
    let local = message.model.as_str() == "<synthetic>";
    let u = message.usage.0;
    let tools = message.content.blocks.into_iter().map(|b| b.0);
    Reply {
        id: stable_hash(message.id.as_str()),
        tokens: (!local && error.is_none()).then_some(Tokens {
            input: u.input_tokens.0,
            output: u.output_tokens.0,
            cache_write: u.cache_creation_input_tokens.0,
            cache_read: u.cache_read_input_tokens.0,
        }),
        ends_turn: message.stop_reason.as_str() == "end_turn",
        error,
        tools: tools
            .filter(|b| b.kind.as_str() == "tool_use")
            .map(|b| ToolUse {
                id: stable_hash(b.id.as_str()),
                check: b.input.check && matches!(b.name.as_str(), "Bash" | "PowerShell"),
                name: b.name.0,
            })
            .collect(),
        model: message.model.0,
    }
}

fn said<'a>(content: Content) -> Row<'a> {
    if content.interrupted {
        return Row::Interrupted;
    }
    let answers: Vec<Answer> = content
        .blocks
        .iter()
        .map(|b| &b.0)
        .filter(|b| b.kind.as_str() == "tool_result")
        .map(|b| Answer {
            id: stable_hash(b.tool_use_id.as_str()),
            failed: b.is_error.0,
            refused: b.is_error.0 && b.content.0,
        })
        .collect();
    if answers.is_empty() {
        Row::Prompt
    } else {
        Row::Answers(answers)
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawLine<'a> {
    #[serde(borrow, rename = "type")]
    kind: Text<'a>,
    #[serde(borrow)]
    timestamp: Text<'a>,
    #[serde(borrow)]
    cwd: Text<'a>,
    #[serde(rename = "isSidechain")]
    side: Flag,
    #[serde(rename = "isApiErrorMessage")]
    api_error: Flag,
    #[serde(borrow)]
    error: Text<'a>,
    #[serde(borrow, rename = "customTitle")]
    custom_title: Text<'a>,
    #[serde(borrow, rename = "aiTitle")]
    ai_title: Text<'a>,
    #[serde(borrow)]
    message: Loose<RawMessage<'a>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawMessage<'a> {
    #[serde(borrow)]
    id: Text<'a>,
    #[serde(borrow)]
    model: Text<'a>,
    #[serde(borrow)]
    stop_reason: Text<'a>,
    usage: Loose<RawUsage>,
    #[serde(borrow)]
    content: Content<'a>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawUsage {
    input_tokens: Count,
    output_tokens: Count,
    cache_creation_input_tokens: Count,
    cache_read_input_tokens: Count,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawBlock<'a> {
    #[serde(borrow, rename = "type")]
    kind: Text<'a>,
    #[serde(borrow)]
    id: Text<'a>,
    #[serde(borrow)]
    name: Text<'a>,
    input: Input,
    #[serde(borrow)]
    tool_use_id: Text<'a>,
    is_error: Flag,
    text: Interruption,
    content: Refusal,
}

/// Message content: a plain string or a list of blocks.
#[derive(Default)]
struct Content<'a> {
    interrupted: bool,
    blocks: Vec<Loose<RawBlock<'a>>>,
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
struct Interruption(bool);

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

/// Whether a tool result says that the tool was not allowed to run.
#[derive(Default)]
struct Refusal(bool);

#[derive(Default, Deserialize)]
#[serde(default)]
struct RefusalBlock {
    text: Refusal,
}

impl<'de> Take<'de> for Refusal {
    fn text(text: &str) -> Self {
        Refusal(REFUSED.iter().any(|start| text.starts_with(start)))
    }

    fn list<A: SeqAccess<'de>>(mut list: A) -> Result<Self, A::Error> {
        let first = list.next_element::<Loose<RefusalBlock>>()?;
        while list.next_element::<IgnoredAny>()?.is_some() {}
        Ok(first.map(|b| b.0.text).unwrap_or_default())
    }
}

impl<'de> Deserialize<'de> for Refusal {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// Tool input: only whether its command is a check whose result will be known.
#[derive(Default)]
struct Input {
    check: bool,
}

#[derive(Default)]
struct IsCheck(bool);

impl Take<'_> for IsCheck {
    fn text(text: &str) -> Self {
        IsCheck(check::is_check(text))
    }
}

impl<'de> Deserialize<'de> for IsCheck {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

impl<'de> Take<'de> for Input {
    fn map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
        let (mut check, mut background) = (false, false);
        while let Some(key) = map.next_key::<Text>()? {
            match key.as_str() {
                "command" => check = map.next_value::<IsCheck>()?.0,
                // Its result only says that the command was started.
                "run_in_background" => background = map.next_value::<Flag>()?.0,
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(Input {
            check: check && !background,
        })
    }
}

impl<'de> Deserialize<'de> for Input {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(json: &str) -> Row<'_> {
        parse(json.as_bytes()).expect("valid JSON").row
    }

    #[test]
    fn useless_lines_are_seen_by_their_start() {
        let cases: [(&str, bool); 9] = [
            (r#"{"type":"api-request-blob","message":{}}"#, true),
            (r#"{"type":"data-flow-records","v":1}"#, true),
            (r#"{"type":"something-new","v":1}"#, true),
            (r#"{"type":"api-request","id":"x"}"#, false),
            (r#"{"type":"user","message":{}}"#, false),
            (
                r#"{"parentUuid":"x","attachment":{"a":1},"type":"attachment"}"#,
                true,
            ),
            (
                r#"{"parentUuid":"x","type":"user","message":{"attachment":{}}}"#,
                false,
            ),
            (r#"{"a":"\"attachment\":{","type":"user"}"#, false),
            ("", false),
        ];
        for (line, expected) in cases {
            assert_eq!(useless(line.as_bytes()), expected, "{line}");
        }
    }

    #[test]
    fn unexpected_types_do_not_lose_the_line() {
        let odd = r#"{"type":"assistant","timestamp":5,"cwd":null,"isSidechain":"yes",
            "message":{"id":7,"usage":null,"stop_reason":["x"],"content":[3,null,"x",
            {"type":"tool_use","id":"t1","name":"Read","input":"text"}]}}"#;
        let Row::Reply(reply) = row(odd) else {
            panic!("a reply")
        };
        assert_eq!(reply.tools.len(), 1);
        assert_eq!(reply.tokens, Some(Tokens::default()));
        assert!(matches!(row(r#"{"type":"user","message":4}"#), Row::Prompt));
        assert!(matches!(row(r#"{"type":{}}"#), Row::Other));
        assert!(matches!(row("{}"), Row::Other));
        assert!(parse(b"{\"type\":\"us").is_none());
        assert!(matches!(row("[1]"), Row::Other));
    }

    #[test]
    fn interruptions_come_as_text_or_blocks() {
        for json in [
            r#"{"type":"user","message":{"content":"[Request interrupted by user]"}}"#,
            r#"{"type":"user","message":{"content":[{"type":"text",
                "text":"[Request interrupted by user for tool use]"}]}}"#,
        ] {
            assert!(matches!(row(json), Row::Interrupted));
        }
    }

    #[test]
    fn a_refused_command_is_not_a_failed_one() {
        let result = |content: &str| {
            format!(
                r#"{{"type":"user","message":{{"content":[{{"type":"tool_result",
                "tool_use_id":"t","is_error":true,"content":{content}}}]}}}}"#
            )
        };
        let cases = [
            (r#""Exit code 1\nboom""#, false),
            (r#""Permission to use Bash was denied""#, true),
            (r#"[{"type":"text","text":"<tool_use_error>no"}]"#, true),
            (r#"[{"type":"image"}]"#, false),
            ("[]", false),
        ];
        for (content, refused) in cases {
            let json = result(content);
            let Row::Answers(a) = row(&json) else {
                panic!("answers")
            };
            assert_eq!(
                a.first().map(|a| (a.failed, a.refused)),
                Some((true, refused))
            );
        }
    }

    #[test]
    fn only_shell_commands_in_the_foreground_are_checks() {
        let tool = |name: &str, input: &str| {
            let json = format!(
                r#"{{"type":"assistant","message":{{"id":"m","content":[
                {{"type":"tool_use","id":"t","name":"{name}","input":{input}}}]}}}}"#
            );
            match row(&json) {
                Row::Reply(r) => r.tools.first().is_some_and(|t| t.check),
                _ => false,
            }
        };
        assert!(tool("Bash", r#"{"command":"cargo test"}"#));
        assert!(tool(
            "PowerShell",
            r#"{"timeout":5,"command":"npm run lint"}"#
        ));
        assert!(!tool(
            "Bash",
            r#"{"command":"cargo test","run_in_background":true}"#
        ));
        assert!(!tool("Other", r#"{"command":"cargo test"}"#));
        assert!(!tool("Bash", r#"{"command":["cargo test"]}"#));
    }

    #[test]
    fn times_are_milliseconds() {
        let line = br#"{"type":"user","timestamp":"2026-01-02T03:04:05.678Z"}"#;
        assert_eq!(parse(line).and_then(|l| l.at), Some(1_767_323_045_678));
        assert_eq!(parse(br#"{"timestamp":"soon"}"#).and_then(|l| l.at), None);
    }
}

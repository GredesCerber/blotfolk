//! One transcript line. Texts are turned into yes/no answers while the JSON is being
//! read, so nothing past this module can see a prompt, a reply or a command.

mod raw;

use std::borrow::Cow;

use guild_core::event::{Millis, Outcome, Tokens, stable_hash};

use crate::check::Check;
use crate::lenient::{Loose, Text};
use raw::{Content, Opening, RawLine, RawMessage, RawReports};

#[derive(Debug)]
pub struct Line<'a> {
    pub at: Option<Millis>,
    pub cwd: Cow<'a, str>,
    /// Belongs to an agent, not to the main chat.
    pub side: bool,
    pub row: Row<'a>,
}

impl Line<'_> {
    /// Not a note of Claude Code about something else.
    pub fn is_of_the_run(&self) -> bool {
        !matches!(self.row, Row::Other | Row::Title { .. })
    }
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
    /// Whether it is a shell command that runs a test, lint or build.
    pub check: Check,
}

#[derive(Debug)]
pub struct Answer {
    pub id: u64,
    pub failed: bool,
    /// The tool did not run or has not finished: nothing is known about its result.
    pub unknown: bool,
    /// What the text says about a check, if somebody asked: see `add_reports`.
    pub report: Option<bool>,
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
                check: match b.name.as_str() {
                    "Bash" => b.input.0.bash,
                    "PowerShell" => b.input.0.powershell,
                    _ => Check::No,
                },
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
            unknown: match b.content {
                Opening::Refused => b.is_error.0,
                Opening::Unfinished => true,
                Opening::Other => false,
            },
            report: None,
        })
        .collect();
    if answers.is_empty() {
        Row::Prompt
    } else {
        Row::Answers(answers)
    }
}

/// Looks into the texts of tool results for the result of a check. Only for lines
/// that answer one whose exit code is lost.
pub fn add_reports(line: &[u8], answers: &mut [Answer]) {
    let Ok(Loose(raw)) = serde_json::from_slice::<Loose<RawReports>>(line) else {
        return;
    };
    for Loose(report) in raw.message.0.content {
        let id = stable_hash(report.tool_use_id.as_str());
        if let Some(answer) = answers.iter_mut().find(|a| a.id == id) {
            answer.report = report.content.0;
        }
    }
}

#[cfg(test)]
mod tests;

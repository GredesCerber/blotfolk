//! What somebody is doing, followed line by line. The same for agents and chats.

use guild_core::event::{Action, Outcome, Tokens};

use crate::check::Check;
use crate::line::{Answer, Reply, Row};

/// A tool call without a result yet.
#[derive(Debug)]
struct Pending {
    id: u64,
    check: Check,
    report: bool,
}

/// What the last line that matters says about the end of the work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Last {
    #[default]
    Nothing,
    Working,
    /// The result was handed over or the reply ended the turn.
    Finished,
    Interrupted,
    /// An API error, final unless the work goes on.
    Broken(Outcome),
}

/// What a row brought.
#[derive(Debug, Default)]
pub struct Change {
    /// Thinking began.
    pub thinks: bool,
    /// Results of tests, lints and builds, as far as they are certain.
    pub checks: Vec<bool>,
}

#[derive(Debug, Default)]
pub struct Activity {
    pending: Vec<Pending>,
    reply: Option<u64>,
    /// The current action; `None` until something is known.
    pub action: Option<Action>,
    pub last: Last,
    /// This transcript has `api-request` lines, so thinking need not be guessed.
    requests: bool,
}

impl Activity {
    /// A command is running, or somebody else is waited for.
    pub fn is_waiting(&self) -> bool {
        !self.pending.is_empty()
    }

    /// The next results have to be searched for words like `1 failed`.
    pub fn wants_reports(&self) -> bool {
        let lost = |p: &Pending| matches!(p.check, Check::Hidden | Check::Partly);
        self.pending.iter().any(lost)
    }

    /// The work goes on after an end: whatever comes next is news.
    pub fn restart(&mut self) {
        self.action = None;
        self.pending.clear();
        self.last = Last::Working;
    }

    pub fn take(&mut self, row: &Row) -> Change {
        let mut change = Change::default();
        match row {
            Row::Request => {
                self.requests = true;
                self.last = Last::Working;
                change.thinks = self.think();
            }
            Row::Reply(reply) => self.reply(reply),
            Row::Answers(answers) => {
                self.last = Last::Working;
                for answer in answers {
                    change.checks.extend(self.answer(answer));
                }
                change.thinks = !self.requests && self.think();
            }
            Row::Prompt => self.last = Last::Working,
            Row::Interrupted => {
                self.pending.clear();
                self.last = Last::Interrupted;
            }
            Row::Title { .. } | Row::Other => {}
        }
        change
    }

    fn think(&mut self) -> bool {
        let begins = self.pending.is_empty() && self.action != Some(Action::Thinking);
        if begins {
            self.action = Some(Action::Thinking);
        }
        begins
    }

    fn reply(&mut self, reply: &Reply) {
        if self.reply != Some(reply.id) {
            // The model answers only when it has every result.
            self.reply = Some(reply.id);
            self.pending.clear();
        }
        self.last = match reply.error {
            Some(outcome) => Last::Broken(outcome),
            None if reply.ends_turn && reply.tools.is_empty() => Last::Finished,
            None => Last::Working,
        };
        for tool in &reply.tools {
            let action = Action::from_tool(&tool.name);
            self.action = Some(action);
            self.pending.push(Pending {
                id: tool.id,
                check: tool.check,
                report: action == Action::Reporting,
            });
        }
    }

    fn answer(&mut self, answer: &Answer) -> Option<bool> {
        let at = self.pending.iter().position(|p| p.id == answer.id)?;
        let tool = self.pending.swap_remove(at);
        if tool.report && !answer.failed {
            self.last = Last::Finished;
        }
        if answer.unknown {
            return None;
        }
        match tool.check {
            Check::No => None,
            Check::Telling => Some(!answer.failed),
            Check::Partly if answer.failed => Some(false),
            Check::Hidden | Check::Partly => answer.report,
        }
    }
}

/// Totals over replies; one reply spans several lines and the last one counts.
#[derive(Debug, Default)]
pub struct Usage {
    reply: Option<u64>,
    before: Tokens,
    current: Tokens,
    sent: Tokens,
}

impl Usage {
    /// The new total, if it changed.
    pub fn take(&mut self, reply: &Reply) -> Option<Tokens> {
        let tokens = reply.tokens?;
        if self.reply != Some(reply.id) {
            self.reply = Some(reply.id);
            self.before.add(&self.current);
        }
        self.current = tokens;
        let mut total = self.before;
        total.add(&self.current);
        let changed = total != self.sent;
        self.sent = total;
        changed.then_some(total)
    }
}

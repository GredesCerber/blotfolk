//! Turns the rows of one agent's transcript into events and judges how it ended.

use std::sync::Arc;

use guild_core::event::{Action, AgentId, Event, EventKind, Millis, Outcome};

use crate::activity::{Activity, Last, Usage};
use crate::line::{Line, Row};
use crate::names::{Names, project, short_model, short_tool};

const SECOND: Millis = 1000;
/// A finished turn without a `finished` mark is final after this long.
const QUIET_DONE: Millis = 60 * SECOND;
/// Claude Code retries API errors by itself.
const QUIET_ERROR: Millis = 120 * SECOND;
/// The `finished` mark can overtake the last lines of the transcript.
const SETTLE: Millis = 8 * SECOND;

impl Last {
    /// How the work ended, judged by its last line and the silence after it.
    pub fn outcome(self, quiet: Millis) -> Option<Outcome> {
        match self {
            Last::Finished => (quiet >= QUIET_DONE).then_some(Outcome::Done),
            Last::Broken(outcome) => (quiet >= QUIET_ERROR).then_some(outcome),
            Last::Interrupted => Some(Outcome::Stopped),
            Last::Nothing | Last::Working => None,
        }
    }
}

/// Everything known about the end of a run besides its transcript.
#[derive(Clone, Copy, Debug, Default)]
pub struct Signs {
    pub stopped: bool,
    pub finished: bool,
    /// Its chat has no process.
    pub gone: bool,
    /// How long nothing was written.
    pub quiet: Millis,
}

/// `None`: still working.
pub fn verdict(last: Last, signs: &Signs) -> Option<Outcome> {
    // A person can also stop an agent after it handed over the result.
    if signs.stopped && !(signs.finished && last == Last::Finished) {
        return Some(Outcome::Stopped);
    }
    // Nobody will write more once the process is gone.
    let quiet = if signs.gone { Millis::MAX } else { signs.quiet };
    if signs.finished {
        return match last {
            Last::Broken(outcome) => Some(outcome),
            Last::Interrupted => Some(Outcome::Stopped),
            Last::Nothing | Last::Working if quiet < SETTLE => None,
            _ => Some(Outcome::Done),
        };
    }
    last.outcome(quiet)
        .or(signs.gone.then_some(Outcome::Vanished))
}

pub struct Track {
    agent: AgentId,
    pub activity: Activity,
    usage: Usage,
    /// Time of the first line that matters. Attachments do not: they carry the time
    /// of the attached thing, which can be days earlier.
    pub first_at: Option<Millis>,
    /// Never goes back, although lines of parallel tools do by a few seconds.
    pub last_at: Millis,
    pub model: String,
    pub project: Option<Arc<str>>,
    /// An end was reported and nothing happened since.
    pub ended: bool,
}

impl Track {
    pub fn new(agent: AgentId) -> Self {
        Self {
            agent,
            activity: Activity::default(),
            usage: Usage::default(),
            first_at: None,
            last_at: Millis::MIN,
            model: String::new(),
            project: None,
            ended: false,
        }
    }

    pub fn take(&mut self, line: &Line, names: &mut Names, out: &mut Vec<Event>) {
        if self.project.is_none() && !line.cwd.is_empty() {
            self.project = Some(names.get(project(&line.cwd)));
        }
        if matches!(line.row, Row::Other | Row::Title { .. }) {
            return;
        }
        let at = line.at.unwrap_or(self.last_at).max(self.last_at);
        if self.first_at.is_none() {
            self.first_at = line.at;
        }
        if !self.ended {
            // An agent that was resumed later had ended before.
            let quiet = at.saturating_sub(self.last_at);
            if let Some(outcome) = self.activity.last.outcome(quiet) {
                out.push(self.end(outcome));
            }
        }
        if std::mem::take(&mut self.ended) {
            self.activity.restart();
        }
        self.last_at = at;

        let change = self.activity.take(&line.row);
        let agent = self.agent;
        let mut send = |kind| out.push(Event::new(at, kind));
        if let Row::Reply(reply) = &line.row {
            for tool in &reply.tools {
                send(EventKind::Did {
                    agent,
                    action: Action::from_tool(&tool.name),
                    tool: names.get(short_tool(&tool.name)),
                });
            }
            if self.model.is_empty() {
                self.model = short_model(&reply.model);
            }
            if let Some(tokens) = self.usage.take(reply) {
                send(EventKind::Used { agent, tokens });
            }
        }
        for passed in change.checks {
            send(EventKind::Checked { agent, passed });
        }
        if change.thinks {
            send(EventKind::Did {
                agent,
                action: Action::Thinking,
                tool: names.get(""),
            });
        }
    }

    pub fn end(&mut self, outcome: Outcome) -> Event {
        self.ended = true;
        let agent = self.agent;
        Event::new(self.last_at, EventKind::Ended { agent, outcome })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_of_the_end_rules() {
        use Last::*;
        use Outcome::*;
        let limit = Broken(Limit);
        // last, stopped, finished, gone, quiet seconds, expected
        let cases = [
            (Working, false, false, false, 100_000, None),
            (Working, false, false, true, 0, Some(Vanished)),
            (Nothing, false, false, true, 0, Some(Vanished)),
            (Working, true, false, false, 0, Some(Stopped)),
            (Working, true, true, false, 0, Some(Stopped)),
            (Finished, true, true, false, 0, Some(Done)),
            (Finished, true, false, false, 0, Some(Stopped)),
            (Finished, false, true, false, 0, Some(Done)),
            (Working, false, true, false, 0, None),
            (Working, false, true, false, 10, Some(Done)),
            (Working, false, true, true, 0, Some(Done)),
            (limit, false, true, false, 0, Some(Limit)),
            (Broken(Failed), false, true, false, 0, Some(Failed)),
            (Interrupted, false, true, false, 0, Some(Stopped)),
            (limit, false, false, false, 100, None),
            (limit, false, false, false, 121, Some(Limit)),
            (limit, false, false, true, 0, Some(Limit)),
            (Finished, false, false, false, 30, None),
            (Finished, false, false, false, 61, Some(Done)),
            (Finished, false, false, true, 0, Some(Done)),
            (Interrupted, false, false, false, 0, Some(Stopped)),
            (Interrupted, false, false, true, 0, Some(Stopped)),
        ];
        for (last, stopped, finished, gone, quiet, expected) in cases {
            let signs = Signs {
                stopped,
                finished,
                gone,
                quiet: quiet * SECOND,
            };
            assert_eq!(verdict(last, &signs), expected, "{last:?} {signs:?}");
        }
    }
}

//! Where events come from while the app runs: the demo or a thread that reads the disk.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

use guild_claude::Reader;
use guild_core::event::{AgentId, Event, Millis};

use crate::demo::Demo;

/// At most this many bytes are read in one go; the rest waits for the next round.
const BUDGET: u64 = 6 * 1024 * 1024;
/// Pause between rounds when everything is read.
const REST: Duration = Duration::from_millis(800);
/// Pause while old records are being read: the thread must not take a whole core.
const BREATH: Duration = Duration::from_millis(25);

pub enum Message {
    Events(Vec<Event>),
    /// Bytes still to be read.
    Backlog(u64),
    Replay(AgentId, Vec<Event>),
}

pub enum Feed {
    Demo(Box<Demo>, Vec<Message>),
    Live {
        messages: Receiver<Message>,
        orders: Sender<AgentId>,
    },
}

/// Time now, in unix milliseconds.
pub fn now() -> Millis {
    jiff::Timestamp::now().as_millisecond()
}

/// Difference between local time and UTC at the moment.
pub fn local_offset() -> Millis {
    let zone = jiff::tz::TimeZone::system();
    i64::from(zone.to_offset(jiff::Timestamp::now()).seconds()) * 1000
}

impl Feed {
    pub fn demo(demo: Demo) -> Self {
        Feed::Demo(Box::new(demo), Vec::new())
    }

    /// Starts the reading thread. It ends together with the feed.
    pub fn live(home: PathBuf, since: Millis) -> Self {
        let (tell, messages) = channel();
        let (orders, told) = channel::<AgentId>();
        thread::spawn(move || read(home, since, &tell, &told));
        Feed::Live { messages, orders }
    }

    /// Everything new since the last call; never waits.
    pub fn take(&mut self, now: Millis) -> Vec<Message> {
        match self {
            Feed::Demo(demo, answers) => {
                let mut out = std::mem::take(answers);
                out.push(Message::Events(demo.poll(now)));
                out
            }
            Feed::Live { messages, .. } => messages.try_iter().collect(),
        }
    }

    /// Asks for all events of a run; the answer comes with [`Feed::take`].
    pub fn order(&mut self, agent: AgentId) {
        match self {
            Feed::Demo(demo, answers) => {
                answers.push(Message::Replay(agent, demo.replay(agent)));
            }
            // The thread ends only with the app, so nobody would miss the answer.
            Feed::Live { orders, .. } => drop(orders.send(agent)),
        }
    }
}

fn read(home: PathBuf, since: Millis, tell: &Sender<Message>, orders: &Receiver<AgentId>) {
    let mut reader = Reader::new(home, since);
    let mut told_backlog = None;
    loop {
        let events = reader.poll(now(), BUDGET);
        if !events.is_empty() && tell.send(Message::Events(events)).is_err() {
            return;
        }
        let backlog = reader.backlog();
        if told_backlog != Some(backlog) {
            told_backlog = Some(backlog);
            if tell.send(Message::Backlog(backlog)).is_err() {
                return;
            }
        }
        let pause = if backlog > 0 { BREATH } else { REST };
        match orders.recv_timeout(pause) {
            Ok(agent) => {
                let events = reader.replay(agent).unwrap_or_default();
                if tell.send(Message::Replay(agent, events)).is_err() {
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

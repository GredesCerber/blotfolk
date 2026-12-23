//! Where events come from while the app runs: the demo or a thread that reads the disk.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::thread;
use std::time::Duration;

use guild_claude::{Reader, Who};
use guild_core::event::{AgentId, Event, Millis};

use crate::demo::Demo;
use crate::report::Report;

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
    /// The last words somebody asked to read; `None` when there are none.
    Said(Who, Option<Report>),
    /// The reading thread is gone; nothing more will come.
    Lost,
}

/// What the person wants to see and the thread has to fetch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Replay(AgentId),
    /// The last message; files it names are looked for in the folder.
    Said(Who, Arc<str>),
}

pub enum Feed {
    Demo(Box<Demo>, Vec<Message>),
    Live {
        messages: Receiver<Message>,
        orders: Sender<Order>,
        lost: bool,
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
        let (orders, told) = channel::<Order>();
        thread::spawn(move || read(home, since, &tell, &told));
        Feed::Live {
            messages,
            orders,
            lost: false,
        }
    }

    /// Everything new since the last call; never waits.
    pub fn take(&mut self, now: Millis) -> Vec<Message> {
        match self {
            Feed::Demo(demo, answers) => {
                let mut out = std::mem::take(answers);
                out.push(Message::Events(demo.poll(now)));
                out
            }
            Feed::Live { messages, lost, .. } => {
                let mut out = Vec::new();
                loop {
                    match messages.try_recv() {
                        Ok(message) => out.push(message),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            if !std::mem::replace(lost, true) {
                                out.push(Message::Lost);
                            }
                            break;
                        }
                    }
                }
                out
            }
        }
    }

    /// Asks for something; the answer comes with [`Feed::take`].
    pub fn order(&mut self, order: Order) {
        match self {
            Feed::Demo(demo, answers) => answers.push(match order {
                Order::Replay(agent) => Message::Replay(agent, demo.replay(agent)),
                Order::Said(who, _) => Message::Said(who, Some(demo.said(who))),
            }),
            // The thread ends only with the app, so nobody would miss the answer.
            Feed::Live { orders, .. } => drop(orders.send(order)),
        }
    }
}

fn read(home: PathBuf, since: Millis, tell: &Sender<Message>, orders: &Receiver<Order>) {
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
            Ok(order) => {
                let answer = match order {
                    Order::Replay(agent) => {
                        Message::Replay(agent, reader.replay(agent).unwrap_or_default())
                    }
                    Order::Said(who, folder) => {
                        let report = reader.said(who).map(|text| Report::new(&text, &folder));
                        Message::Said(who, report)
                    }
                };
                if tell.send(answer).is_err() {
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dead_reader_is_reported_once() {
        let (tell, messages) = channel();
        let (orders, _told) = channel();
        let mut feed = Feed::Live {
            messages,
            orders,
            lost: false,
        };
        assert!(feed.take(0).is_empty());
        assert!(tell.send(Message::Backlog(3)).is_ok());
        drop(tell);
        let list = feed.take(0);
        assert!(matches!(list[..], [Message::Backlog(3), Message::Lost]));
        assert!(feed.take(0).is_empty());
    }
}

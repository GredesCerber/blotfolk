//! Made-up chats and agents: for showing the app, for pictures and for tests. Uses the
//! same events as real transcripts.

use std::sync::Arc;

use guild_claude::Who;
use guild_core::event::*;
use guild_kit::Lang;

use crate::report::Report;

mod texts;

/// The story repeats after this many seconds, with new agents.
pub const LOOP: i64 = 200;
const SECOND: Millis = 1000;
const HOUR: Millis = 3_600 * SECOND;
/// Events kept for replays; three hours of the story are about 40,000.
const MOST_TOLD: usize = 60_000;

/// 15 January 2027, 14:20 UTC: the clock of pictures drawn to files.
pub const PICTURE_TIME: Millis = 1_800_022_800_000;

struct Chat {
    project: &'static str,
    ru: &'static str,
    en: &'static str,
    /// (second, state) through one round of the story.
    states: &'static [(i64, ChatState)],
}

use ChatState::{Asking, Busy, Idle};

const CHATS: [Chat; 6] = [
    Chat {
        project: "tea-shop",
        ru: "Корзина и оплата",
        en: "Cart and checkout",
        states: &[(0, Busy)],
    },
    Chat {
        project: "weather-owl",
        ru: "Прогноз на неделю",
        en: "Weekly forecast",
        states: &[(0, Busy), (150, Idle), (170, Busy)],
    },
    Chat {
        project: "moon-rover",
        ru: "Объезд камней",
        en: "Rock avoidance",
        states: &[(0, Busy), (34, Asking), (140, Busy)],
    },
    Chat {
        project: "tea-shop",
        ru: "Тексты для витрины",
        en: "Shop window texts",
        states: &[(0, Idle), (90, Busy), (140, Idle)],
    },
    Chat {
        project: "moon-rover",
        ru: "Журнал поломок",
        en: "Breakdown log",
        states: &[(0, Busy), (16, Idle)],
    },
    Chat {
        project: "pocket-zoo",
        ru: "Звуки для ежа",
        en: "Hedgehog sounds",
        states: &[(0, Idle)],
    },
];

#[derive(Clone, Copy)]
enum Do {
    Read,
    Grep,
    Web,
    Edit,
    Bash,
    Ask,
    Wait,
    /// A check command and how it ends.
    Check(bool),
}

use Do::{Ask, Bash, Check, Edit, Grep, Read, Wait, Web};

struct Run {
    /// Second of the story.
    start: i64,
    chat: usize,
    kind: &'static str,
    model: &'static str,
    ru: &'static str,
    en: &'static str,
    phase: Option<&'static str>,
    /// Seconds and what is done in them.
    steps: &'static [(i64, Do)],
    end: Outcome,
}

const fn run(
    start: i64,
    chat: usize,
    kind: &'static str,
    model: &'static str,
    (ru, en): (&'static str, &'static str),
    steps: &'static [(i64, Do)],
    end: Outcome,
) -> Run {
    Run {
        start,
        chat,
        kind,
        model,
        ru,
        en,
        phase: None,
        steps,
        end,
    }
}

const fn flow(
    start: i64,
    phase: &'static str,
    ru: &'static str,
    en: &'static str,
    steps: &'static [(i64, Do)],
) -> Run {
    Run {
        start,
        chat: 1,
        kind: "workflow-subagent",
        model: "sonnet",
        ru,
        en,
        phase: Some(phase),
        steps,
        end: Outcome::Done,
    }
}

use Outcome::{Done, Failed, Limit, Stopped, Vanished};

/// One round of the story. The best moment for a picture is around second 40.
#[rustfmt::skip]
const STORY: &[Run] = &[
    run(0, 0, "scout", "haiku", ("Найти, где считается скидка", "Find where discounts are counted"),
        &[(9, Grep), (7, Read), (8, Grep), (6, Read)], Done),
    run(2, 0, "general-purpose", "sonnet", ("Собрать корзину заново", "Rebuild the cart"),
        &[(12, Read), (22, Edit), (10, Bash), (30, Edit), (14, Check(true))], Done),
    run(4, 2, "advisor", "fable", ("Выбрать способ объезда", "Choose the way around rocks"),
        &[(20, Read), (30, Read), (25, Read)], Done),
    run(6, 1, "reader", "sonnet", ("Понять, почему прогноз опаздывает", "Learn why the forecast is late"),
        &[(14, Read), (12, Web), (18, Read), (14, Web)], Done),
    run(8, 2, "ecc:rust-build-resolver", "sonnet", ("Починить сборку датчиков", "Repair the sensor build"),
        &[(8, Bash), (8, Check(false)), (12, Bash), (12, Check(false)), (14, Edit), (9, Check(true)), (5, Bash)], Done),
    run(12, 0, "ecc:security-reviewer", "opus", ("Проверить оплату на дыры", "Check payments for holes"),
        &[(18, Read), (12, Grep), (22, Read)], Done),
    run(15, 1, "Plan", "opus", ("План карты осадков", "Plan the rain map"),
        &[(12, Read), (22, Ask), (14, Edit)], Done),
    run(18, 2, "Explore", "haiku", ("Собрать все настройки колёс", "Collect all wheel settings"),
        &[(12, Grep), (14, Grep), (10, Read)], Done),
    run(20, 1, "general-purpose", "sonnet", ("Нарисовать значки погоды", "Draw the weather icons"),
        &[(8, Read), (28, Edit), (12, Bash), (16, Edit)], Done),
    run(24, 2, "general-purpose", "opus", ("Научить марсоход разворачиваться", "Teach the rover to turn around"),
        &[(10, Read), (30, Edit), (10, Bash), (20, Edit), (12, Check(true))], Done),
    run(26, 0, "button-namer", "haiku", ("Подписать кнопки в кассе", "Name the checkout buttons"),
        &[(14, Wait), (20, Edit), (10, Bash)], Done),
    run(28, 1, "web-fetch", "haiku", ("Прочитать правила метеосервиса", "Read the weather service rules"),
        &[(30, Web), (12, Read)], Done),
    run(58, 2, "scout", "haiku", ("Найти старые маршруты", "Find the old routes"),
        &[(10, Grep), (8, Read)], Vanished),
    run(66, 0, "ecc:code-reviewer", "opus", ("Посмотреть новую корзину", "Review the new cart"),
        &[(20, Read), (10, Grep), (16, Read)], Done),
    flow(74, "Survey", "Города на А-Ж", "Towns A-F", &[(14, Grep), (16, Web)]),
    flow(75, "Survey", "Города на З-О", "Towns G-M", &[(12, Grep), (20, Web)]),
    flow(76, "Survey", "Города на П-Я", "Towns N-Z", &[(16, Grep), (15, Web)]),
    flow(110, "Verify", "Сверить температуры", "Check temperatures", &[(20, Read), (10, Check(true))]),
    flow(111, "Verify", "Сверить ветер", "Check the wind", &[(24, Read), (9, Check(true))]),
    flow(112, "Fix", "Исправить влажность", "Repair humidity", &[(10, Read), (16, Edit), (8, Check(true))]),
    run(92, 3, "general-purpose", "sonnet", ("Описать двенадцать чаёв", "Describe twelve teas"),
        &[(8, Read), (30, Edit)], Limit),
    run(96, 0, "reader", "sonnet", ("Сравнить способы доставки", "Compare delivery options"),
        &[(20, Web), (16, Read)], Failed),
    run(104, 2, "ecc:rust-build-resolver", "sonnet", ("Починить тест поворота", "Repair the turning test"),
        &[(8, Check(false)), (14, Bash), (12, Edit), (10, Check(true))], Done),
    run(120, 0, "general-purpose", "sonnet", ("Переписать письмо о заказе", "Rewrite the order letter"),
        &[(8, Read), (18, Edit)], Stopped),
    run(126, 0, "advisor", "fable", ("Стоит ли хранить корзину", "Should the cart be stored"),
        &[(24, Read), (16, Read)], Done),
    run(146, 2, "general-purpose", "opus", ("Записать поездку для показа", "Record a trip for the show"),
        &[(12, Read), (18, Edit), (14, Bash)], Done),
];

/// Runs earlier in the day, minutes before the start and how much slower they went.
const EARLIER: &[(i64, usize, i64)] = &[
    (412, 0, 6),
    (396, 1, 9),
    (351, 5, 8),
    (322, 3, 10),
    (290, 4, 12),
    (244, 20, 9),
    (231, 9, 7),
    (187, 2, 8),
    (150, 13, 6),
    (121, 21, 5),
    (96, 14, 8),
    (95, 15, 7),
    (60, 7, 9),
    (31, 11, 7),
];

/// Work done on the days before.
const VETERANS: [(Role, u32); 8] = [
    (Role::Scout, 17),
    (Role::Reader, 12),
    (Role::Advisor, 26),
    (Role::Reviewer, 19),
    (Role::Fixer, 8),
    (Role::Maker, 41),
    (Role::Planner, 5),
    (Role::Other, 2),
];

fn chat_id(n: usize) -> ChatId {
    ChatId::of(&format!("demo-chat-{n}"))
}

fn tool(what: Do) -> (Action, &'static str) {
    match what {
        Do::Read => (Action::Reading, "Read"),
        Do::Grep => (Action::Searching, "Grep"),
        Do::Web => (Action::Browsing, "WebFetch"),
        Do::Edit => (Action::Writing, "Edit"),
        Do::Bash | Do::Check(_) => (Action::Running, "Bash"),
        Do::Ask => (Action::Delegating, "TodoWrite"),
        Do::Wait => (Action::Waiting, "Monitor"),
    }
}

/// All events of one run that starts at `at`; `slow` stretches every step.
fn play(run: &Run, id: AgentId, at: Millis, slow: i64, lang: Lang, out: &mut Vec<Event>) {
    let mut push = |at, kind| out.push(Event::new(at, kind));
    let task = match lang {
        Lang::Ru => run.ru,
        Lang::En => run.en,
    };
    push(
        at,
        EventKind::Started {
            agent: id,
            intro: Box::new(AgentIntro {
                chat: chat_id(run.chat),
                parent: None,
                role: Role::from_type(run.kind, run.phase),
                type_name: run.kind.into(),
                task: task.into(),
                model: run.model.into(),
                phase: run.phase.map(Arc::from),
            }),
        },
    );
    let mut now = at;
    let mut tokens = Tokens::default();
    let mut dice = id.0 | 1;
    let mut roll = |limit: u64| {
        // xorshift: small, and the same numbers everywhere.
        dice ^= dice << 13;
        dice ^= dice >> 7;
        dice ^= dice << 17;
        dice % limit
    };
    for (seconds, what) in run.steps {
        let (action, name) = tool(*what);
        let long = seconds * SECOND * slow;
        let end = now + long;
        // Several calls of the same kind with a thought between them.
        let calls = (long / 5_000).clamp(1, 14);
        for n in 0..calls {
            let from = now + long * n / calls;
            let thought = from + (long / calls * 7 / 10);
            push(
                from,
                EventKind::Did {
                    agent: id,
                    action,
                    tool: name.into(),
                },
            );
            tokens.input += 3;
            tokens.output += 180 + roll(900);
            tokens.cache_write += 900 + roll(4200);
            tokens.cache_read += 22_000 + roll(30_000);
            push(thought, EventKind::Used { agent: id, tokens });
            if n + 1 < calls {
                push(
                    thought,
                    EventKind::Did {
                        agent: id,
                        action: Action::Thinking,
                        tool: "".into(),
                    },
                );
            }
        }
        if let Do::Check(passed) = what {
            push(
                end - 200,
                EventKind::Checked {
                    agent: id,
                    passed: *passed,
                },
            );
        }
        now = end;
    }
    if run.end == Outcome::Done {
        push(
            now,
            EventKind::Did {
                agent: id,
                action: Action::Reporting,
                tool: "SubagentHandback".into(),
            },
        );
    }
    push(
        now + 900,
        EventKind::Ended {
            agent: id,
            outcome: run.end,
        },
    );
}

/// What is known before the story begins at `start`: chats, levels and the runs of the
/// day so far.
pub fn past(start: Millis, lang: Lang) -> Vec<Event> {
    let mut out = Vec::new();
    let first = start - 8 * 3_600 * SECOND;
    for (role, runs) in VETERANS {
        let day = day_of(first);
        out.push(Event::new(first, EventKind::Veteran { role, day, runs }));
    }
    for (n, chat) in CHATS.iter().enumerate() {
        let title = match lang {
            Lang::Ru => chat.ru,
            Lang::En => chat.en,
        };
        out.push(Event::new(
            first,
            EventKind::Chat {
                chat: chat_id(n),
                project: chat.project.into(),
                title: title.into(),
            },
        ));
    }
    for (n, chat) in CHATS.iter().enumerate() {
        let place = Box::new(Whereabouts {
            folder: format!("C:\\demo\\{}", chat.project).into(),
            root: format!("C:\\demo\\{}", chat.project).into(),
            ..Whereabouts::default()
        });
        let chat = chat_id(n);
        out.push(Event::new(first, EventKind::ChatAt { chat, place }));
    }
    // When the chats answered last, minutes before the start.
    for (n, minutes) in [(1, 65), (3, 12), (4, 48), (5, 130)] {
        let (chat, end) = (chat_id(n), start - minutes * 60 * SECOND);
        for (at, state) in [(end - 90 * SECOND, Busy), (end, Idle)] {
            out.push(Event::new(at, EventKind::ChatState { chat, state }));
        }
    }
    for (n, (minutes, which, slow)) in EARLIER.iter().enumerate() {
        let id = AgentId::of(&format!("demo-past-{n}"));
        let at = start - minutes * 60 * SECOND;
        play(&STORY[*which], id, at, *slow, lang, &mut out);
    }
    out.sort_by_key(|e| e.at);
    out
}

/// Events of round number `round` of the story.
pub fn round(start: Millis, round: i64, lang: Lang) -> Vec<Event> {
    let base = start + round * LOOP * SECOND;
    let mut out = Vec::new();
    for (n, chat) in CHATS.iter().enumerate() {
        for (second, state) in chat.states {
            let at = base + second * SECOND;
            let chat = chat_id(n);
            out.push(Event::new(
                at,
                EventKind::ChatState {
                    chat,
                    state: *state,
                },
            ));
            if *state == ChatState::Busy {
                let action = [Action::Thinking, Action::Reading, Action::Delegating][n % 3];
                out.push(Event::new(at + 1, EventKind::ChatDid { chat, action }));
            }
        }
    }
    for (n, run) in STORY.iter().enumerate() {
        let id = AgentId::of(&format!("demo-{round}-{n}"));
        play(run, id, base + run.start * SECOND, 1, lang, &mut out);
    }
    out.sort_by_key(|e| e.at);
    out
}

/// The endless demo.
pub struct Demo {
    start: Millis,
    lang: Lang,
    round: i64,
    /// Events of the current round that have not happened yet, last first.
    ahead: Vec<Event>,
    /// Everything that happened, for replays.
    told: Vec<Event>,
}

impl Demo {
    pub fn new(start: Millis, lang: Lang) -> Self {
        let mut ahead = round(start, 0, lang);
        ahead.reverse();
        Self {
            start,
            lang,
            round: 0,
            ahead,
            told: past(start, lang),
        }
    }

    pub fn past(&self) -> Vec<Event> {
        self.told.clone()
    }

    /// Events up to `now` that were not given yet.
    pub fn poll(&mut self, now: Millis) -> Vec<Event> {
        let mut out = Vec::new();
        loop {
            while self.ahead.last().is_some_and(|e| e.at <= now) {
                out.extend(self.ahead.pop());
            }
            if now < self.start + (self.round + 1) * LOOP * SECOND {
                break;
            }
            self.round += 1;
            let mut next = round(self.start, self.round, self.lang);
            next.append(&mut self.ahead);
            next.sort_by_key(|e| -e.at);
            self.ahead = next;
        }
        self.told.extend(out.iter().cloned());
        if self.told.len() > MOST_TOLD {
            // Replays of the last hours stay, and who did what: results are looked up by it.
            let (old, start) = (now - 3 * HOUR, self.start);
            self.told.retain(|e| match e.kind {
                EventKind::Chat { .. } => true,
                EventKind::Started { .. } => e.at >= old - 6 * HOUR,
                _ => e.at >= old || (e.at < start && now - start < 9 * HOUR),
            });
        }
        out
    }

    /// A made-up last message: every task and every chat has its own.
    pub fn said(&self, who: Who) -> Report {
        let (ru, en) = match who {
            Who::Agent(id) => {
                let task = self.told.iter().find_map(|e| match &e.kind {
                    EventKind::Started { agent, intro } if *agent == id => Some(&intro.task),
                    _ => None,
                });
                let same = |run: &&Run| task.is_some_and(|t| **t == *run.ru || **t == *run.en);
                let run = STORY.iter().find(same);
                run.map_or(("", ""), |run| texts::of_task(run.en))
            }
            Who::Chat(id) => {
                let n = (0..CHATS.len()).find(|n| chat_id(*n) == id);
                let last = self.told.iter().rev().find_map(|e| match &e.kind {
                    EventKind::ChatState { chat, state } if *chat == id => Some(*state),
                    _ => None,
                });
                n.map_or(("", ""), |n| texts::of_chat(n, last == Some(Busy)))
            }
        };
        let text = match self.lang {
            Lang::Ru => ru,
            Lang::En => en,
        };
        Report::new(text, "")
    }

    /// How many events are kept for replays.
    pub fn remembered(&self) -> usize {
        self.told.len()
    }

    /// Events of one finished run with its chat.
    pub fn replay(&self, agent: AgentId) -> Vec<Event> {
        let chat = self.told.iter().find_map(|e| match &e.kind {
            EventKind::Started { agent: a, intro } if *a == agent => Some((intro.chat, e.at)),
            _ => None,
        });
        let Some((chat, begin)) = chat else {
            return Vec::new();
        };
        let mut out: Vec<Event> = self
            .told
            .iter()
            .filter(|e| match &e.kind {
                EventKind::Chat { chat: c, .. } => *c == chat,
                EventKind::Started { agent: a, .. }
                | EventKind::Did { agent: a, .. }
                | EventKind::Used { agent: a, .. }
                | EventKind::Checked { agent: a, .. }
                | EventKind::Ended { agent: a, .. } => *a == agent,
                _ => false,
            })
            .cloned()
            .collect();
        out.push(Event::new(
            begin,
            EventKind::ChatState {
                chat,
                state: ChatState::Busy,
            },
        ));
        out.sort_by_key(|e| e.at);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guild_core::model::{Filter, Guild};

    #[test]
    fn the_story_has_every_kind_of_end_and_role() {
        let events = round(0, 0, Lang::En);
        for outcome in [Done, Failed, Limit, Stopped, Vanished] {
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e.kind, EventKind::Ended { outcome: o, .. } if o == outcome)),
                "{outcome:?}"
            );
        }
        for role in Role::ALL {
            assert!(
                events.iter().any(
                    |e| matches!(&e.kind, EventKind::Started { intro, .. } if intro.role == role)
                ),
                "{role:?}"
            );
        }
    }

    #[test]
    fn everybody_says_something_of_their_own() {
        for lang in [Lang::Ru, Lang::En] {
            let mut demo = Demo::new(1_000_000_000, lang);
            demo.poll(1_000_000_000 + LOOP * SECOND);
            let agents = (0..STORY.len()).map(|n| Who::Agent(AgentId::of(&format!("demo-0-{n}"))));
            let chats = (0..CHATS.len()).map(|n| Who::Chat(chat_id(n)));
            let mut texts: Vec<String> = agents.chain(chats).map(|w| demo.said(w).text).collect();
            assert!(texts.iter().all(|t| !t.is_empty()), "{texts:?}");
            texts.sort();
            texts.dedup();
            assert_eq!(texts.len(), STORY.len() + CHATS.len());
        }
    }

    #[test]
    fn the_demo_goes_on_for_ever() {
        let mut demo = Demo::new(0, Lang::Ru);
        let mut guild = Guild::new();
        let mut most = 0;
        for second in 0..(LOOP * 5 / 2) {
            for e in demo.poll(second * SECOND) {
                guild.apply(&e);
            }
            let now = guild.counters(&Filter::All, 0, second * SECOND).working;
            most = most.max(now);
        }
        assert!(most >= 9, "crowded enough: {most}");
        let c = guild.counters(&Filter::All, 0, LOOP * 5 / 2 * SECOND);
        assert!(c.done > STORY.len() as u32, "{c:?}");
    }

    #[test]
    fn a_replay_holds_one_run() {
        let mut demo = Demo::new(1_000_000_000, Lang::En);
        demo.poll(1_000_000_000 + LOOP * SECOND);
        let agent = AgentId::of("demo-0-0");
        let events = demo.replay(agent);
        let mut guild = Guild::new();
        events.iter().for_each(|e| guild.apply(e));
        assert_eq!(guild.agents.len(), 1);
        assert!(!guild.agents[&agent].is_working());
        assert_eq!(guild.chats.len(), 1);
    }
}

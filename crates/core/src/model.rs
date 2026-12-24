//! What is known right now, built only from events. The same list of events always
//! gives the same state, so a replay is simply another list.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use crate::event::{
    Action, AgentId, AgentIntro, ChatId, ChatState, Day, Event, EventKind, Millis, Outcome, Role,
    Tokens, Whereabouts,
};

/// How many recent actions the card can show.
pub const LOG_LEN: usize = 60;

/// So many runs show what is usual.
const ENOUGH: usize = 3;

/// One finished run is worth this much experience.
const RUN_XP: u32 = 10;

#[derive(Clone, Debug)]
pub struct Chat {
    pub id: ChatId,
    pub project: Arc<str>,
    pub title: Arc<str>,
    pub state: ChatState,
    pub action: Action,
    pub seen: Millis,
    /// When it got into its present state.
    pub since: Millis,
    /// Its state was told, not only guessed.
    pub is_known: bool,
    pub at: Whereabouts,
}

/// One line of an agent's log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deed {
    pub at: Millis,
    pub action: Action,
    pub tool: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct Agent {
    pub id: AgentId,
    pub intro: AgentIntro,
    pub started: Millis,
    /// Time of the last sign of life.
    pub seen: Millis,
    pub ended: Option<(Millis, Outcome)>,
    pub action: Action,
    pub action_since: Millis,
    pub tokens: Tokens,
    /// How many times each action was started.
    pub counts: [u32; Action::ALL.len()],
    pub checks_failed: u32,
    pub checks_passed: u32,
    /// The last check failed and has not passed since.
    pub in_trouble: bool,
    pub log: VecDeque<Deed>,
}

impl Agent {
    fn new(id: AgentId, intro: AgentIntro, at: Millis) -> Self {
        Self {
            id,
            intro,
            started: at,
            seen: at,
            ended: None,
            action: Action::Thinking,
            action_since: at,
            tokens: Tokens::default(),
            counts: [0; Action::ALL.len()],
            checks_failed: 0,
            checks_passed: 0,
            in_trouble: false,
            log: VecDeque::new(),
        }
    }

    pub fn is_working(&self) -> bool {
        self.ended.is_none()
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.ended.map(|(_, o)| o)
    }

    pub fn duration(&self, now: Millis) -> Millis {
        (self.ended.map_or(now, |(at, _)| at) - self.started).max(0)
    }
}

/// Which agents are on screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Project(Arc<str>),
    Chat(ChatId),
}

/// The numbers in the top bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub working: u32,
    pub done: u32,
    /// Error, limit, stop or vanished.
    pub failed: u32,
    /// Work time of all agents together.
    pub time: Millis,
    pub tokens: Tokens,
}

/// Experience of a role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skill {
    pub runs: u32,
    pub level: u32,
    /// Runs since the current level began, and runs needed for the next one.
    pub step: u32,
    pub step_len: u32,
}

impl Skill {
    /// Level n+1 needs n more runs than level n did: 1, 3, 6, 10, 15...
    pub fn from_runs(runs: u32) -> Self {
        let (mut level, mut left) = (1, runs);
        while left >= level {
            left -= level;
            level += 1;
        }
        Self {
            runs,
            level,
            step: left,
            step_len: level,
        }
    }

    pub fn xp(&self) -> u32 {
        self.runs * RUN_XP
    }
}

/// Good runs of every role by the day they ended.
pub type Past = BTreeMap<Day, [u32; Role::ALL.len()]>;

/// Takes the larger number of every day. The transcripts of a day only become fewer, so a
/// day that was counted twice is still counted once, in any order.
pub fn merge(into: &mut Past, other: &Past) {
    for (day, runs) in other {
        let mine = into.entry(*day).or_default();
        for (mine, runs) in mine.iter_mut().zip(runs) {
            *mine = (*mine).max(*runs);
        }
    }
}

/// A project with its chats, for the list on the left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectRow {
    pub name: Arc<str>,
    pub working: u32,
    pub total: u32,
    pub asking: bool,
    pub busy: bool,
    pub chats: Vec<ChatId>,
}

#[derive(Clone, Debug, Default)]
pub struct Guild {
    pub chats: BTreeMap<ChatId, Chat>,
    pub agents: BTreeMap<AgentId, Agent>,
    /// Runs from before the watched period whose transcripts are still there.
    veterans: Past,
    /// The same as it was known in earlier days: some of the transcripts are deleted now.
    remembered: Past,
    /// Both together, a sum for every role.
    base: [u32; Role::ALL.len()],
    /// Good runs that were let go of by [`Guild::forget`].
    forgotten: BTreeMap<AgentId, Role>,
    /// Projects in the order they appeared; the position picks the banner colour.
    banners: Vec<Arc<str>>,
    /// Time of the newest event.
    pub now: Millis,
}

impl Guild {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, event: &Event) {
        let at = event.at;
        self.now = self.now.max(at);
        match &event.kind {
            EventKind::Chat {
                chat,
                project,
                title,
            } => {
                let c = self.chat_mut(*chat, at);
                c.project = project.clone();
                c.title = title.clone();
                c.seen = c.seen.max(at);
                if !self.banners.contains(project) {
                    self.banners.push(project.clone());
                }
            }
            EventKind::ChatState { chat, state } => {
                let c = self.chat_mut(*chat, at);
                if c.state != *state {
                    c.since = at;
                }
                c.state = *state;
                c.is_known = true;
                c.seen = c.seen.max(at);
                if *state != ChatState::Busy {
                    c.action = Action::Waiting;
                } else if c.action == Action::Waiting {
                    c.action = Action::Thinking;
                }
            }
            EventKind::ChatAt { chat, place } => {
                self.chat_mut(*chat, at).at = (**place).clone();
            }
            EventKind::ChatDid { chat, action } => {
                let c = self.chat_mut(*chat, at);
                c.action = *action;
                c.seen = c.seen.max(at);
            }
            EventKind::Started { agent, intro } => {
                self.chat_mut(intro.chat, at);
                // Somebody goes on with it: it must not count twice.
                self.forgotten.remove(agent);
                self.agents
                    .entry(*agent)
                    .and_modify(|a| {
                        a.intro = (**intro).clone();
                        a.started = a.started.min(at);
                    })
                    .or_insert_with(|| Agent::new(*agent, (**intro).clone(), at));
            }
            EventKind::Did {
                agent,
                action,
                tool,
            } => {
                let Some(a) = self.agents.get_mut(agent) else {
                    return;
                };
                a.seen = a.seen.max(at);
                // Somebody continued it: a stopped or finished agent can be resumed.
                if a.ended.is_some_and(|(end, _)| at > end) {
                    a.ended = None;
                }
                if a.action != *action {
                    a.action = *action;
                    a.action_since = at;
                }
                a.counts[action.index()] += 1;
                if *action != Action::Thinking {
                    if a.log.len() == LOG_LEN {
                        a.log.pop_front();
                    }
                    a.log.push_back(Deed {
                        at,
                        action: *action,
                        tool: tool.clone(),
                    });
                }
            }
            EventKind::Used { agent, tokens } => {
                if let Some(a) = self.agents.get_mut(agent) {
                    a.tokens = *tokens;
                    a.seen = a.seen.max(at);
                }
            }
            EventKind::Checked { agent, passed } => {
                if let Some(a) = self.agents.get_mut(agent) {
                    a.in_trouble = !passed;
                    if *passed {
                        a.checks_passed += 1;
                    } else {
                        a.checks_failed += 1;
                    }
                    a.seen = a.seen.max(at);
                }
            }
            EventKind::Ended { agent, outcome } => {
                if let Some(a) = self.agents.get_mut(agent) {
                    a.ended = Some((at.max(a.started), *outcome));
                }
            }
            EventKind::Veteran { role, day, runs } => {
                self.veterans.entry(*day).or_default()[role.index()] = *runs;
                self.add_up();
            }
        }
    }

    /// Adds what is known from earlier days, so that a level does not fall with the
    /// transcripts.
    pub fn remember(&mut self, past: &Past) {
        merge(&mut self.remembered, past);
        self.add_up();
    }

    /// Everything known about the runs before the watched period.
    pub fn past(&self) -> Past {
        let mut past = self.remembered.clone();
        merge(&mut past, &self.veterans);
        past
    }

    fn add_up(&mut self) {
        self.base = [0; Role::ALL.len()];
        for runs in self.past().values() {
            for (sum, runs) in self.base.iter_mut().zip(runs) {
                *sum = sum.saturating_add(*runs);
            }
        }
    }

    fn chat_mut(&mut self, id: ChatId, at: Millis) -> &mut Chat {
        self.chats.entry(id).or_insert_with(|| Chat {
            id,
            project: "?".into(),
            title: "".into(),
            state: ChatState::Idle,
            action: Action::Waiting,
            seen: at,
            since: at,
            is_known: false,
            at: Whereabouts::default(),
        })
    }

    pub fn project_of(&self, chat: ChatId) -> Arc<str> {
        self.chats
            .get(&chat)
            .map_or_else(|| "?".into(), |c| c.project.clone())
    }

    /// Number of the project's banner: 0, 1, 2... in order of appearance.
    pub fn banner(&self, project: &str) -> usize {
        self.banners
            .iter()
            .position(|p| p.as_ref() == project)
            .unwrap_or_default()
    }

    pub fn chat_matches(&self, chat: ChatId, filter: &Filter) -> bool {
        match filter {
            Filter::All => true,
            Filter::Project(name) => self.chats.get(&chat).is_some_and(|c| c.project == *name),
            Filter::Chat(id) => *id == chat,
        }
    }

    /// Agents that pass the filter and were alive at or after `since`.
    pub fn visible<'a>(
        &'a self,
        filter: &'a Filter,
        since: Millis,
    ) -> impl Iterator<Item = &'a Agent> {
        self.agents.values().filter(move |a| {
            a.ended.is_none_or(|(end, _)| end >= since) && self.chat_matches(a.intro.chat, filter)
        })
    }

    pub fn counters(&self, filter: &Filter, since: Millis, now: Millis) -> Counters {
        let mut c = Counters::default();
        for a in self.visible(filter, since) {
            match a.outcome() {
                None => c.working += 1,
                Some(o) if o.is_good() => c.done += 1,
                Some(_) => c.failed += 1,
            }
            c.time += a.duration(now);
            c.tokens.add(&a.tokens);
        }
        c
    }

    pub fn skill(&self, role: Role) -> Skill {
        let live = self
            .agents
            .values()
            .filter(|a| a.intro.role == role && a.outcome().is_some_and(Outcome::is_good))
            .count() as u32;
        let gone = self.forgotten.values().filter(|r| **r == role).count() as u32;
        Skill::from_runs(self.base[role.index()].saturating_add(gone + live))
    }

    /// Lets go of runs that ended before `since`; their work still counts as experience.
    pub fn forget(&mut self, since: Millis) {
        let forgotten = &mut self.forgotten;
        self.agents.retain(|id, a| match a.ended {
            Some((end, outcome)) if end < since => {
                if outcome.is_good() {
                    forgotten.insert(*id, a.intro.role);
                }
                false
            }
            _ => true,
        });
    }

    /// Names and folders of the projects whose folder is known, the latest used first.
    /// Two folders can have the same name.
    pub fn folders(&self) -> Vec<(Arc<str>, Arc<str>)> {
        let mut chats: Vec<&Chat> = self.chats.values().collect();
        chats.sort_by_key(|c| (-c.seen, c.id));
        let mut out: Vec<(Arc<str>, Arc<str>)> = Vec::new();
        for c in chats {
            let known = !c.at.root.is_empty() && c.project.as_ref() != "?";
            // The letter of a drive is written both ways.
            let same = |(_, root): &(_, Arc<str>)| root.eq_ignore_ascii_case(&c.at.root);
            if known && !out.iter().any(same) {
                out.push((c.project.clone(), c.at.root.clone()));
            }
        }
        out
    }

    /// Agent types seen so far with the number of runs, the most used first.
    pub fn kinds(&self) -> Vec<(Arc<str>, usize)> {
        let mut out: BTreeMap<Arc<str>, usize> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.intro.phase.is_none()) {
            if !a.intro.type_name.is_empty() {
                *out.entry(a.intro.type_name.clone()).or_default() += 1;
            }
        }
        let mut out: Vec<_> = out.into_iter().collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }

    /// Middle values of time and tokens of finished runs of an agent type. `None` when
    /// there are too few to say what is usual.
    pub fn usual(&self, kind: &str) -> Option<(Millis, u64)> {
        let runs = self.agents.values().filter(|a| {
            a.intro.type_name.as_ref() == kind && a.outcome().is_some_and(Outcome::is_good)
        });
        let (mut times, mut tokens): (Vec<_>, Vec<_>) = runs
            .map(|a| (a.duration(self.now), a.tokens.headline()))
            .unzip();
        if times.len() < ENOUGH {
            return None;
        }
        times.sort_unstable();
        tokens.sort_unstable();
        Some((*times.get(times.len() / 2)?, *tokens.get(tokens.len() / 2)?))
    }

    /// Chats that wait for their person, the longest wait first.
    pub fn waiting(&self) -> Vec<&Chat> {
        let mut out: Vec<&Chat> = self
            .chats
            .values()
            .filter(|c| c.state == ChatState::Asking)
            .collect();
        out.sort_by_key(|c| (c.since, c.id));
        out
    }

    /// Chats that finished their turn at or after `since`, the latest first.
    pub fn answered(&self, since: Millis) -> Vec<&Chat> {
        let idle = |c: &&Chat| c.is_known && c.state == ChatState::Idle && c.since >= since;
        let mut out: Vec<&Chat> = self.chats.values().filter(idle).collect();
        out.sort_by_key(|c| (-c.since, c.id));
        out
    }

    /// Projects with something to show since `since`, busiest first.
    pub fn projects(&self, since: Millis) -> Vec<ProjectRow> {
        let mut teams: BTreeMap<ChatId, (u32, u32)> = BTreeMap::new();
        for a in self.agents.values() {
            let (working, total) = teams.entry(a.intro.chat).or_default();
            *working += u32::from(a.is_working());
            *total += u32::from(a.ended.is_none_or(|(end, _)| end >= since));
        }
        let mut rows: BTreeMap<Arc<str>, ProjectRow> = BTreeMap::new();
        for c in self.chats.values() {
            let (working, total) = teams.get(&c.id).copied().unwrap_or_default();
            if c.state == ChatState::Closed && total == 0 {
                continue;
            }
            let row = rows.entry(c.project.clone()).or_insert_with(|| ProjectRow {
                name: c.project.clone(),
                working: 0,
                total: 0,
                asking: false,
                busy: false,
                chats: Vec::new(),
            });
            row.working += working;
            row.total += total;
            row.asking |= c.state == ChatState::Asking;
            row.busy |= c.state == ChatState::Busy;
            row.chats.push(c.id);
        }
        let mut rows: Vec<_> = rows.into_values().collect();
        rows.sort_by(|a, b| {
            (b.working, b.asking, b.busy, b.total)
                .cmp(&(a.working, a.asking, a.busy, a.total))
                .then_with(|| a.name.cmp(&b.name))
        });
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn intro(chat: ChatId, role: Role) -> Box<AgentIntro> {
        Box::new(AgentIntro {
            chat,
            parent: None,
            role,
            type_name: "scout".into(),
            task: "look around".into(),
            model: "haiku".into(),
            phase: None,
        })
    }

    fn feed(events: Vec<(Millis, EventKind)>) -> Guild {
        let mut g = Guild::new();
        for (at, kind) in events {
            g.apply(&Event::new(at, kind));
        }
        g
    }

    const C1: ChatId = ChatId(1);
    const C2: ChatId = ChatId(2);
    const A: AgentId = AgentId(10);
    const B: AgentId = AgentId(11);

    fn two_chats() -> Vec<(Millis, EventKind)> {
        vec![
            (
                0,
                EventKind::Chat {
                    chat: C1,
                    project: "alpha".into(),
                    title: "one".into(),
                },
            ),
            (
                0,
                EventKind::Chat {
                    chat: C2,
                    project: "beta".into(),
                    title: "two".into(),
                },
            ),
            (
                100,
                EventKind::Started {
                    agent: A,
                    intro: intro(C1, Role::Scout),
                },
            ),
            (
                200,
                EventKind::Started {
                    agent: B,
                    intro: intro(C2, Role::Reader),
                },
            ),
        ]
    }

    #[test]
    fn counts_follow_the_filter() {
        let mut ev = two_chats();
        ev.push((
            1100,
            EventKind::Ended {
                agent: A,
                outcome: Outcome::Done,
            },
        ));
        ev.push((
            1200,
            EventKind::Ended {
                agent: B,
                outcome: Outcome::Limit,
            },
        ));
        let g = feed(ev);
        let all = g.counters(&Filter::All, 0, 5000);
        assert_eq!((all.working, all.done, all.failed), (0, 1, 1));
        assert_eq!(all.time, 2000);
        let alpha = g.counters(&Filter::Project("alpha".into()), 0, 5000);
        assert_eq!((alpha.done, alpha.failed), (1, 0));
        let chat = g.counters(&Filter::Chat(C2), 0, 5000);
        assert_eq!((chat.done, chat.failed), (0, 1));
        assert_eq!(g.counters(&Filter::All, 1150, 5000).done, 0, "too old");
    }

    #[test]
    fn tokens_are_totals_so_repeats_do_no_harm() {
        let mut ev = two_chats();
        let tokens = Tokens {
            input: 5,
            output: 10,
            cache_write: 100,
            cache_read: 9000,
        };
        for at in [300, 400] {
            ev.push((at, EventKind::Used { agent: A, tokens }));
        }
        let g = feed(ev);
        let c = g.counters(&Filter::All, 0, 400);
        assert_eq!(c.tokens.headline(), 115);
        assert_eq!(c.tokens.cache_read, 9000);
    }

    #[test]
    fn a_resumed_agent_works_again() {
        let mut ev = two_chats();
        ev.push((
            500,
            EventKind::Ended {
                agent: A,
                outcome: Outcome::Stopped,
            },
        ));
        ev.push((
            900,
            EventKind::Did {
                agent: A,
                action: Action::Reading,
                tool: "Read".into(),
            },
        ));
        let g = feed(ev);
        assert!(g.agents[&A].is_working());
        assert_eq!(g.agents[&A].log.len(), 1);
    }

    #[test]
    fn trouble_lasts_until_a_check_passes() {
        let mut g = feed(two_chats());
        let check = |passed| Event::new(300, EventKind::Checked { agent: A, passed });
        g.apply(&check(false));
        assert!(g.agents[&A].in_trouble);
        g.apply(&check(true));
        assert!(!g.agents[&A].in_trouble);
        assert_eq!(g.agents[&A].checks_failed, 1);
    }

    #[test]
    fn levels_grow_slower_and_slower() {
        let level = |runs| Skill::from_runs(runs).level;
        assert_eq!(level(0), 1);
        assert_eq!(level(1), 2);
        assert_eq!(level(2), 2);
        assert_eq!(level(3), 3);
        assert_eq!(level(6), 4);
        let s = Skill::from_runs(4);
        assert_eq!((s.level, s.step, s.step_len), (3, 1, 3));
    }

    #[test]
    fn events_about_unknown_agents_are_ignored() {
        let g = feed(vec![(
            1,
            EventKind::Did {
                agent: A,
                action: Action::Running,
                tool: "Bash".into(),
            },
        )]);
        assert!(g.agents.is_empty());
    }

    #[test]
    fn forgotten_runs_keep_their_experience() {
        let mut ev = two_chats();
        ev.push((
            300,
            EventKind::Ended {
                agent: A,
                outcome: Outcome::Done,
            },
        ));
        let mut g = feed(ev);
        let before = g.skill(Role::Scout);
        assert_eq!(before.runs, 1);
        g.forget(300);
        assert!(g.agents.contains_key(&A), "ended exactly at the border");
        g.forget(301);
        assert!(!g.agents.contains_key(&A));
        assert!(g.agents.contains_key(&B), "still works");
        assert_eq!(g.skill(Role::Scout), before);
        let role = Role::Scout;
        let (day, runs) = (0, 5);
        g.apply(&Event::new(400, EventKind::Veteran { role, day, runs }));
        assert_eq!(g.skill(role).runs, 6, "a new base does not undo the work");
    }

    #[test]
    fn a_level_does_not_fall_with_the_transcripts() {
        let role = Role::Scout;
        let veteran = |day, runs| Event::new(1, EventKind::Veteran { role, day, runs });
        let one = |day, runs| {
            let mut past = Past::new();
            past.entry(day).or_insert([0; Role::ALL.len()])[role.index()] = runs;
            past
        };
        let mut g = Guild::new();
        g.remember(&one(10, 6));
        assert_eq!(g.skill(role).runs, 6, "nothing is read yet");
        g.apply(&veteran(10, 2));
        assert_eq!(g.skill(role).runs, 6, "most of that day is deleted");
        g.apply(&veteran(11, 3));
        assert_eq!(g.skill(role).runs, 9, "a new day counts at once");
        g.apply(&veteran(10, 8));
        assert_eq!(g.skill(role).runs, 11, "more than was known");
        g.apply(&veteran(11, 0));
        assert_eq!(g.skill(role).runs, 8, "the only ones of a day went on");
        // What is written down can be read again and again.
        let past = g.past();
        g.remember(&past);
        g.remember(&past);
        assert_eq!(g.past(), past);
        assert_eq!(g.skill(role).runs, 8);
    }

    #[test]
    fn two_counts_of_the_past_agree_in_any_order() {
        let roles = |a, b| [a, b, 0, 0, 0, 0, 0, 0];
        let a = Past::from([(1, roles(3, 0)), (2, roles(1, 1))]);
        let b = Past::from([(2, roles(0, 4)), (3, roles(2, 2))]);
        let (mut ab, mut ba) = (a.clone(), b.clone());
        merge(&mut ab, &b);
        merge(&mut ba, &a);
        assert_eq!(ab, ba);
        let both = [(1, roles(3, 0)), (2, roles(1, 4)), (3, roles(2, 2))];
        assert_eq!(ab, Past::from(both));
        merge(&mut ab, &a);
        assert_eq!(ab, ba);
    }

    #[test]
    fn a_run_that_goes_on_after_it_was_forgotten_counts_once() {
        let mut g = feed(two_chats());
        let end = |at| {
            Event::new(
                at,
                EventKind::Ended {
                    agent: A,
                    outcome: Outcome::Done,
                },
            )
        };
        g.apply(&end(300));
        g.forget(301);
        let intro = intro(C1, Role::Scout);
        g.apply(&Event::new(900, EventKind::Started { agent: A, intro }));
        assert_eq!(g.skill(Role::Scout).runs, 0, "at work again");
        g.apply(&end(1000));
        assert_eq!(g.skill(Role::Scout).runs, 1);
    }

    #[test]
    fn only_a_chat_that_was_heard_of_has_answered() {
        let mut g = feed(two_chats());
        assert!(g.answered(0).is_empty(), "nothing is known about them");
        for (chat, at) in [(C1, 500), (C2, 700)] {
            for (at, state) in [(at - 100, ChatState::Busy), (at, ChatState::Idle)] {
                g.apply(&Event::new(at, EventKind::ChatState { chat, state }));
            }
        }
        let ids = |since| -> Vec<ChatId> { g.answered(since).iter().map(|c| c.id).collect() };
        assert_eq!(ids(0), [C2, C1]);
        assert_eq!(ids(600), [C2]);
    }

    #[test]
    fn projects_with_the_same_name_keep_their_folders() {
        let mut ev = Vec::new();
        for (n, root) in ["C:/a/web", "C:/b/web", "c:/a/web"].into_iter().enumerate() {
            let chat = ChatId(n as u64);
            let (project, title) = ("web".into(), "".into());
            ev.push((
                n as Millis,
                EventKind::Chat {
                    chat,
                    project,
                    title,
                },
            ));
            let place = Box::new(Whereabouts {
                root: root.into(),
                ..Whereabouts::default()
            });
            ev.push((n as Millis, EventKind::ChatAt { chat, place }));
        }
        let folders = feed(ev).folders();
        let roots: Vec<&str> = folders.iter().map(|(_, root)| root.as_ref()).collect();
        assert_eq!(roots, ["c:/a/web", "C:/b/web"]);
    }

    #[test]
    fn projects_are_sorted_by_work() {
        let mut ev = two_chats();
        ev.push((
            300,
            EventKind::Ended {
                agent: A,
                outcome: Outcome::Done,
            },
        ));
        let g = feed(ev);
        let rows = g.projects(0);
        assert_eq!(rows[0].name.as_ref(), "beta");
        assert_eq!((rows[1].working, rows[1].total), (0, 1));
    }
}

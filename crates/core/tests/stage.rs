//! The stage follows the state: people come, work, bring results and leave.

use guild_core::event::*;
use guild_core::layout::{FLOORS, Place};
use guild_core::model::{Filter, Guild};
use guild_core::stage::{Act, ActorId, Spark, Stage};

const CHAT: ChatId = ChatId(1);
const OTHER: ChatId = ChatId(2);

struct Show {
    guild: Guild,
    stage: Stage,
    at: Millis,
    filter: Filter,
    sparks: Vec<Spark>,
}

impl Show {
    fn new() -> Self {
        let mut show = Self {
            guild: Guild::new(),
            stage: Stage::new(),
            at: 0,
            filter: Filter::All,
            sparks: Vec::new(),
        };
        for (chat, project) in [(CHAT, "alpha"), (OTHER, "beta")] {
            show.send(EventKind::Chat {
                chat,
                project: project.into(),
                title: "chat".into(),
            });
        }
        show.send(EventKind::ChatState {
            chat: CHAT,
            state: ChatState::Busy,
        });
        show
    }

    fn send(&mut self, kind: EventKind) {
        self.guild.apply(&Event::new(self.at, kind));
        self.stage.sync(&self.guild, &self.filter);
    }

    fn start(&mut self, n: u64, chat: ChatId, role: Role) -> AgentId {
        let agent = AgentId(n);
        self.send(EventKind::Started {
            agent,
            intro: Box::new(AgentIntro {
                chat,
                parent: None,
                role,
                type_name: "x".into(),
                task: "t".into(),
                model: "opus".into(),
                phase: None,
            }),
        });
        agent
    }

    fn does(&mut self, agent: AgentId, action: Action) {
        self.send(EventKind::Did {
            agent,
            action,
            tool: "T".into(),
        });
    }

    fn wait(&mut self, seconds: f32) {
        let steps = (seconds * 20.0) as i32;
        for _ in 0..steps {
            self.at += 50;
            self.stage.tick(0.05);
            for e in &self.stage.effects {
                if e.age < 0.051 {
                    self.sparks.push(e.spark);
                }
            }
            self.stage.sync(&self.guild, &self.filter);
        }
    }

    fn place(&self, agent: AgentId) -> Place {
        self.stage
            .actor(ActorId::Worker(agent))
            .expect("on stage")
            .place
    }

    fn is_here(&self, agent: AgentId) -> bool {
        self.stage.actor(ActorId::Worker(agent)).is_some()
    }
}

#[test]
fn an_agent_comes_works_reports_and_leaves() {
    let mut show = Show::new();
    show.wait(12.0);
    let a = show.start(10, CHAT, Role::Reader);
    show.does(a, Action::Reading);
    let actor = show.stage.actor(ActorId::Worker(a)).unwrap();
    assert_eq!(actor.act, Act::Walk);
    assert_eq!(actor.y as i32, FLOORS[0], "comes in at the ground floor");
    show.wait(15.0);
    let actor = show.stage.actor(ActorId::Worker(a)).unwrap();
    assert_eq!((actor.act, actor.place), (Act::Work, Place::Read));
    assert_eq!(actor.y as i32, FLOORS[2]);

    show.does(a, Action::Reporting);
    show.send(EventKind::Ended {
        agent: a,
        outcome: Outcome::Done,
    });
    show.wait(40.0);
    assert!(!show.is_here(a), "went home");
    assert!(show.sparks.contains(&Spark::Delivered));
    assert!(show.sparks.contains(&Spark::LevelUp(Role::Reader)));
}

#[test]
fn quick_tool_changes_do_not_make_anybody_run() {
    let mut show = Show::new();
    let a = show.start(10, CHAT, Role::Maker);
    show.does(a, Action::Writing);
    show.wait(20.0);
    assert_eq!(show.place(a), Place::Write);
    for action in [
        Action::Reading,
        Action::Writing,
        Action::Running,
        Action::Writing,
    ] {
        show.does(a, action);
        show.wait(0.4);
        assert_eq!(show.place(a), Place::Write);
        let seen = show.stage.actor(ActorId::Worker(a)).unwrap().action;
        assert_eq!(seen, action, "the bubble shows the truth at once");
    }
    show.does(a, Action::Running);
    show.wait(12.0);
    assert_eq!(show.place(a), Place::Run);
}

#[test]
fn a_failed_check_brings_the_monster_until_it_passes() {
    let mut show = Show::new();
    let a = show.start(10, CHAT, Role::Fixer);
    show.does(a, Action::Running);
    show.wait(10.0);
    show.send(EventKind::Checked {
        agent: a,
        passed: false,
    });
    show.wait(6.0);
    assert_eq!(show.place(a), Place::Fight);
    assert!(show.stage.monster.unwrap().fought);
    show.does(a, Action::Writing);
    show.wait(15.0);
    assert_eq!(show.place(a), Place::Write, "goes to repair the code");
    assert!(show.stage.monster.is_some(), "but the monster waits");
    show.send(EventKind::Checked {
        agent: a,
        passed: true,
    });
    assert!(show.stage.monster.unwrap().beaten.is_some());
    show.wait(3.0);
    assert!(show.stage.monster.is_none());
}

#[test]
fn bad_ends_look_different() {
    for (outcome, stays_after_15_s) in [(Outcome::Limit, true), (Outcome::Vanished, false)] {
        let mut show = Show::new();
        let a = show.start(10, CHAT, Role::Scout);
        show.wait(15.0);
        show.send(EventKind::Ended { agent: a, outcome });
        show.wait(1.0);
        assert_eq!(
            show.stage.actor(ActorId::Worker(a)).unwrap().outcome(),
            Some(outcome)
        );
        show.wait(14.0);
        assert_eq!(show.is_here(a), stays_after_15_s, "{outcome:?}");
    }
}

#[test]
fn the_filter_clears_the_others_off() {
    let mut show = Show::new();
    let a = show.start(10, CHAT, Role::Maker);
    let b = show.start(11, OTHER, Role::Maker);
    assert!(show.is_here(a) && show.is_here(b));
    show.filter = Filter::Project("alpha".into());
    show.stage.snap(&show.guild, &show.filter);
    assert!(show.is_here(a) && !show.is_here(b));
    let actor = show.stage.actor(ActorId::Worker(a)).unwrap();
    assert_eq!(actor.act, Act::Work, "no walking in after a jump");
}

#[test]
fn a_crowd_is_counted_not_stacked() {
    let mut show = Show::new();
    for n in 0..60 {
        show.start(100 + n, CHAT, Role::Maker);
    }
    let workers = show
        .stage
        .actors
        .iter()
        .filter(|a| matches!(a.id, ActorId::Worker(_)))
        .count();
    assert_eq!(workers, guild_core::stage::MAX_WORKERS);
    assert_eq!(show.stage.hidden, 60 - workers);
    show.wait(30.0);
    let mut spots: Vec<_> = show
        .stage
        .actors
        .iter()
        .map(|a| (a.place, a.index))
        .collect();
    spots.sort();
    let all = spots.len();
    spots.dedup();
    assert_eq!(spots.len(), all, "nobody shares a spot");
}

#[test]
fn idle_chats_rest_and_a_question_brings_them_to_the_table() {
    let mut show = Show::new();
    show.send(EventKind::ChatState {
        chat: OTHER,
        state: ChatState::Idle,
    });
    show.wait(15.0);
    let lead = |s: &Show| s.stage.actor(ActorId::Lead(OTHER)).unwrap().clone();
    assert_eq!(lead(&show).place, Place::Rest);
    show.send(EventKind::ChatState {
        chat: OTHER,
        state: ChatState::Asking,
    });
    show.wait(20.0);
    assert_eq!(lead(&show).place, Place::Lead);
    assert!(lead(&show).asking);
    show.send(EventKind::ChatState {
        chat: OTHER,
        state: ChatState::Closed,
    });
    show.wait(20.0);
    assert!(show.stage.actor(ActorId::Lead(OTHER)).is_none());
}

#[test]
fn a_resumed_agent_turns_back() {
    let mut show = Show::new();
    let a = show.start(10, CHAT, Role::Maker);
    show.wait(15.0);
    show.send(EventKind::Ended {
        agent: a,
        outcome: Outcome::Stopped,
    });
    show.wait(2.0);
    show.does(a, Action::Reading);
    show.wait(40.0);
    assert_eq!(show.place(a), Place::Read);
}

#[test]
fn a_nap_ends_when_the_agent_goes_on() {
    let mut show = Show::new();
    let a = show.start(10, CHAT, Role::Maker);
    show.does(a, Action::Writing);
    show.wait(15.0);
    show.send(EventKind::Ended {
        agent: a,
        outcome: Outcome::Limit,
    });
    show.wait(2.0);
    let act = |s: &Show| s.stage.actor(ActorId::Worker(a)).unwrap().act;
    assert!(matches!(act(&show), Act::Grief(..)));
    show.does(a, Action::Writing);
    show.wait(0.1);
    assert_eq!(act(&show), Act::Work, "awake at once");
}

#[test]
fn the_monster_is_not_beaten_by_giving_up() {
    let mut show = Show::new();
    let a = show.start(10, CHAT, Role::Fixer);
    show.does(a, Action::Running);
    show.send(EventKind::Checked {
        agent: a,
        passed: false,
    });
    show.wait(15.0);
    assert!(show.stage.monster.is_some());
    show.send(EventKind::Ended {
        agent: a,
        outcome: Outcome::Limit,
    });
    show.wait(1.0);
    assert!(show.stage.monster.is_none());
    assert!(!show.sparks.contains(&Spark::Victory));
}

#[test]
fn a_check_that_passes_in_time_saves_the_walk_to_the_fight() {
    let mut show = Show::new();
    let a = show.start(10, CHAT, Role::Fixer);
    show.does(a, Action::Running);
    show.wait(15.0);
    show.does(a, Action::Thinking);
    for passed in [false, true] {
        show.send(EventKind::Checked { agent: a, passed });
        show.wait(0.2);
    }
    for _ in 0..20 {
        show.wait(0.5);
        assert_ne!(show.place(a), Place::Fight);
    }
}

fn many_chats(n: u64, state: impl Fn(u64) -> ChatState) -> Show {
    let mut show = Show::new();
    for chat in 1..=n {
        show.at += 10;
        show.send(EventKind::Chat {
            chat: ChatId(chat),
            project: format!("p{chat}").into(),
            title: "t".into(),
        });
        show.send(EventKind::ChatState {
            chat: ChatId(chat),
            state: state(chat),
        });
    }
    show
}

fn leads(show: &Show) -> Vec<(ActorId, Place)> {
    let mut all: Vec<_> = show.stage.actors.iter().map(|a| (a.id, a.place)).collect();
    all.sort();
    all
}

#[test]
fn a_crowd_of_chats_does_not_push_each_other_around() {
    // More busy chats than tables.
    let mut show = many_chats(9, |_| ChatState::Busy);
    show.wait(40.0);
    let before = leads(&show);
    for second in 0..60 {
        show.send(EventKind::ChatDid {
            chat: ChatId(1 + second % 9),
            action: Action::Reading,
        });
        show.wait(1.0);
        assert_eq!(leads(&show), before, "second {second}");
    }
    // One chat goes back and forth between work and rest; the others stay.
    let mut show = many_chats(8, |_| ChatState::Idle);
    show.wait(40.0);
    let others = |show: &Show| -> Vec<_> {
        let mut all = leads(show);
        all.retain(|(id, _)| *id != ActorId::Lead(ChatId(3)));
        all
    };
    let before = others(&show);
    for n in 0..10 {
        let state = [ChatState::Busy, ChatState::Idle][n % 2];
        show.send(EventKind::ChatState {
            chat: ChatId(3),
            state,
        });
        show.wait(12.0);
        assert_eq!(others(&show), before, "round {n}");
    }
}

#[test]
fn a_lead_that_comes_back_does_not_take_a_foreign_table() {
    let mut show = Show::new();
    let state = |show: &mut Show, chat, state| show.send(EventKind::ChatState { chat, state });
    show.wait(1.0);
    state(&mut show, OTHER, ChatState::Closed);
    show.wait(20.0);
    state(&mut show, CHAT, ChatState::Closed);
    show.wait(0.2);
    state(&mut show, OTHER, ChatState::Busy);
    show.wait(0.2);
    state(&mut show, CHAT, ChatState::Busy);
    show.wait(40.0);
    let tables: Vec<_> = show
        .stage
        .actors
        .iter()
        .map(|a| (a.place, a.index))
        .collect();
    assert_eq!(tables.len(), 2, "{tables:?}");
    assert_ne!(tables[0], tables[1]);
}

#[test]
fn animations_go_on_after_weeks() {
    let mut show = Show::new();
    for _ in 0..(14 * 24 * 120) {
        show.stage.tick(30.0);
    }
    let before = show.stage.time;
    show.stage.tick(0.016);
    let step = show.stage.time - before;
    assert!((step - 0.016).abs() < 0.001, "{step}");
}

#[test]
fn the_same_events_give_the_same_stage() {
    let run = || {
        let mut show = Show::new();
        for n in 0..12 {
            let a = show.start(n + 10, if n % 2 == 0 { CHAT } else { OTHER }, Role::Maker);
            show.does(a, Action::ALL[n as usize % 9]);
            show.wait(1.3);
        }
        show.wait(5.0);
        let state: Vec<_> = show
            .stage
            .actors
            .iter()
            .map(|a| (a.id, a.x.to_bits(), a.y.to_bits()))
            .collect();
        state
    };
    assert_eq!(run(), run());
}

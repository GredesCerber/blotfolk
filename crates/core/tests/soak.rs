//! Long random runs: whatever happens, nobody gets stuck, shares a spot or leaves the house.

use std::collections::BTreeSet;

use guild_core::event::*;
use guild_core::layout::{FLOORS, HEIGHT, Place, WIDTH, spots};
use guild_core::model::{Filter, Guild};
use guild_core::stage::{Act, ActorId, Stage};

struct Dice(u64);

impl Dice {
    fn roll(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }

    fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.roll(list.len() as u64) as usize]
    }
}

fn check(stage: &Stage, seed: u64) {
    let mut taken = BTreeSet::new();
    for a in &stage.actors {
        assert!(a.x >= 0.0 && a.x <= WIDTH as f32, "seed {seed}: {a:?}");
        assert!(a.y >= 0.0 && a.y <= HEIGHT as f32, "seed {seed}: {a:?}");
        if a.act == Act::Work {
            assert!(
                FLOORS.contains(&(a.y as i32)),
                "seed {seed}: works between floors {a:?}"
            );
            assert!(
                taken.insert((a.place, a.index)),
                "seed {seed}: two at one spot {a:?}"
            );
        }
    }
    let ids: BTreeSet<_> = stage.actors.iter().map(|a| a.id).collect();
    assert_eq!(ids.len(), stage.actors.len(), "seed {seed}: doubles");
}

// Four tests instead of one: they run side by side.
#[test]
fn random_days_end_with_an_empty_house_1() {
    random_days(1..=3);
}

#[test]
fn random_days_end_with_an_empty_house_2() {
    random_days(4..=6);
}

#[test]
fn random_days_end_with_an_empty_house_3() {
    random_days(7..=9);
}

#[test]
#[ignore = "takes a quarter of a minute; run after changes of the stage"]
fn many_random_days() {
    random_days(10..=50);
}

fn random_days(seeds: std::ops::RangeInclusive<u64>) {
    let outcomes = [
        Outcome::Done,
        Outcome::Done,
        Outcome::Done,
        Outcome::Failed,
        Outcome::Limit,
        Outcome::Stopped,
        Outcome::Vanished,
    ];
    let states = [
        ChatState::Busy,
        ChatState::Idle,
        ChatState::Asking,
        ChatState::Closed,
    ];
    for seed in seeds {
        let mut dice = Dice(seed * 0x9E37_79B9);
        let mut guild = Guild::new();
        let mut stage = Stage::new();
        let mut now = 0;
        let mut next = 0;
        for chat in 0..6 {
            guild.apply(&Event::new(
                0,
                EventKind::Chat {
                    chat: ChatId(chat),
                    project: format!("p{}", chat % 4).into(),
                    title: "t".into(),
                },
            ));
        }
        for _ in 0..2500 {
            now += 200;
            let agent = AgentId(100 + dice.roll(next + 1));
            let kind = match dice.roll(24) {
                0..=2 => {
                    next += 1;
                    EventKind::Started {
                        agent: AgentId(100 + next),
                        intro: Box::new(AgentIntro {
                            chat: ChatId(dice.roll(6)),
                            parent: None,
                            role: dice.pick(&Role::ALL),
                            type_name: "x".into(),
                            task: "t".into(),
                            model: "m".into(),
                            phase: None,
                        }),
                    }
                }
                3..=5 => EventKind::Ended {
                    agent,
                    outcome: dice.pick(&outcomes),
                },
                6 => EventKind::Checked {
                    agent,
                    passed: dice.roll(2) == 0,
                },
                7 => EventKind::ChatState {
                    chat: ChatId(dice.roll(6)),
                    state: dice.pick(&states),
                },
                8..=16 => EventKind::Did {
                    agent,
                    action: dice.pick(&Action::ALL),
                    tool: "T".into(),
                },
                _ => EventKind::ChatDid {
                    chat: ChatId(dice.roll(6)),
                    action: dice.pick(&Action::ALL),
                },
            };
            guild.apply(&Event::new(now, kind));
            for _ in 0..2 {
                stage.sync(&guild, &Filter::All);
                stage.tick(0.1);
            }
            check(&stage, seed);
        }
        // Everything ends; everybody goes home.
        let all: Vec<AgentId> = guild.agents.keys().copied().collect();
        for agent in all {
            guild.apply(&Event::new(
                now,
                EventKind::Ended {
                    agent,
                    outcome: Outcome::Done,
                },
            ));
        }
        for chat in 0..6 {
            guild.apply(&Event::new(
                now,
                EventKind::ChatState {
                    chat: ChatId(chat),
                    state: ChatState::Closed,
                },
            ));
        }
        for _ in 0..1200 {
            stage.sync(&guild, &Filter::All);
            stage.tick(0.1);
            check(&stage, seed);
        }
        assert!(stage.actors.is_empty(), "seed {seed}: {:?}", stage.actors);
        assert!(stage.monster.is_none(), "seed {seed}: the monster stays");
        assert_eq!(stage.hidden, 0);
    }
}

#[test]
fn everybody_reaches_the_place_of_a_lasting_action() {
    for action in Action::ALL {
        for role in Role::ALL {
            let mut guild = Guild::new();
            let mut stage = Stage::new();
            let agent = AgentId(7);
            let intro = Box::new(AgentIntro {
                chat: ChatId(1),
                parent: None,
                role,
                type_name: "x".into(),
                task: "t".into(),
                model: "m".into(),
                phase: None,
            });
            guild.apply(&Event::new(0, EventKind::Started { agent, intro }));
            guild.apply(&Event::new(
                1,
                EventKind::Did {
                    agent,
                    action,
                    tool: "T".into(),
                },
            ));
            for _ in 0..300 {
                stage.sync(&guild, &Filter::All);
                stage.tick(0.1);
            }
            let a = stage.actor(ActorId::Worker(agent)).expect("still here");
            let want = match action {
                // Handed over, but the run is not over yet: has a rest.
                Action::Reporting => Place::Rest,
                _ => Place::of(action, role).unwrap_or(Place::home(role)),
            };
            assert_eq!((a.place, a.act), (want, Act::Work), "{role:?} {action:?}");
            assert!(a.index < spots(want).len());
        }
    }
}

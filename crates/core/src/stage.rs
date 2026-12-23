//! Actors on the stage: who walks where and what it looks busy with. Follows the
//! state of the [`Guild`] but never changes it.
//!
//! Tools change every second, legs cannot: an actor moves to a new place only when the
//! new kind of work lasts, while its `action` always shows the truth.

use std::collections::BTreeSet;

use crate::event::{Action, AgentId, ChatId, ChatState, Outcome, Role};
use crate::layout::{DOOR_X, FLOORS, Place, STAIRS, Spot, spot_at, spots};
use crate::model::{Agent, Filter, Guild};

/// Walking speed, pixels per second.
const SPEED: f32 = 62.0;
const STAIR_SPEED: f32 = 58.0;
/// An actor works at a place at least this long before it moves on.
const MIN_STAY: f32 = 3.5;
/// New work must last this long before it is worth a walk.
const SETTLE: f32 = 0.7;
const HAND_OVER: f32 = 1.4;
/// How long a run that ended badly stays visible before it leaves.
const GRIEF: f32 = 7.0;
const LIMIT_NAP: f32 = 25.0;
const POOF: f32 = 1.6;
/// Workers on the stage at once; the rest are counted in [`Stage::hidden`].
pub const MAX_WORKERS: usize = 34;
/// Main chats on the stage, at their tables and at rest together: one that changes
/// between work and rest must not push another one out.
const MAX_LEADS: usize = 8;
/// The animation clock starts again after this many seconds. Adding a frame to a much
/// larger `f32` would change nothing, and everybody would freeze.
const CLOCK: f32 = 4096.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ActorId {
    /// A main chat.
    Lead(ChatId),
    Worker(AgentId),
}

impl ActorId {
    /// A stable number for small differences between actors.
    pub fn seed(self) -> u64 {
        match self {
            ActorId::Lead(c) => c.0,
            ActorId::Worker(a) => a.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Lead,
    Worker(Role),
}

/// What an actor is going through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// On the way somewhere.
    Walk,
    /// Busy at its place with its current action.
    Work,
    /// Gives the result to its chat; the time since it began.
    HandOver(f32),
    /// Ended badly and shows it; the time since it began.
    Grief(Outcome, f32),
    /// Fades away.
    Poof(f32),
}

#[derive(Clone, Debug)]
pub struct Actor {
    pub id: ActorId,
    pub figure: Figure,
    /// Number of the project's banner.
    pub banner: usize,
    /// Position of the feet.
    pub x: f32,
    pub y: f32,
    pub left: bool,
    /// Behind the furniture of its spot.
    pub behind: bool,
    pub on_stairs: bool,
    pub act: Act,
    pub action: Action,
    /// The chat needs its person.
    pub asking: bool,
    pub in_trouble: bool,
    /// Carries the result.
    pub parcel: bool,
    pub place: Place,
    pub index: usize,
    /// Seconds since it appeared.
    pub age: f32,
    /// Seconds in the current act, for animation.
    pub act_age: f32,
    path: Vec<Step>,
    want: Place,
    want_age: f32,
    /// The result is handed over, but the run goes on.
    reported: bool,
    /// Set once the run is over.
    farewell: Option<Outcome>,
    leaving: bool,
    boss: ChatId,
    gone: bool,
}

#[derive(Clone, Copy, Debug)]
struct Step {
    x: f32,
    y: f32,
    stairs: bool,
}

/// Short things that happen on the stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spark {
    Enter,
    /// A result was handed over.
    Delivered,
    /// A role reached a new level.
    LevelUp(Role),
    /// The failed check passed at last.
    Victory,
    Poof,
}

#[derive(Clone, Copy, Debug)]
pub struct Effect {
    pub spark: Spark,
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

impl Effect {
    pub const LIFE: f32 = 1.8;
}

/// The monster of failed checks: one for everybody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monster {
    pub age: f32,
    /// Seconds since it was beaten.
    pub beaten: Option<f32>,
    /// Somebody is fighting it right now.
    pub fought: bool,
}

impl Monster {
    pub const DEATH: f32 = 1.6;
}

#[derive(Clone, Debug, Default)]
pub struct Stage {
    pub actors: Vec<Actor>,
    pub effects: Vec<Effect>,
    pub monster: Option<Monster>,
    /// Agents that work but did not fit on the stage.
    pub hidden: usize,
    /// Seconds for animations; starts again now and then.
    pub time: f32,
    levels: Option<[u32; Role::ALL.len()]>,
    /// Agents whose last check failed.
    troubled: Vec<AgentId>,
}

impl Stage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn actor(&self, id: ActorId) -> Option<&Actor> {
        self.actors.iter().find(|a| a.id == id)
    }

    /// Something other than breathing goes on: a higher frame rate is worth it.
    pub fn is_lively(&self) -> bool {
        !self.effects.is_empty()
            || self.monster.is_some_and(|m| m.fought || m.beaten.is_some())
            || self
                .actors
                .iter()
                .any(|a| !matches!(a.act, Act::Work | Act::Grief(..)))
    }

    /// Puts everybody straight to their places, for a start, a filter or a jump in time.
    pub fn snap(&mut self, guild: &Guild, filter: &Filter) {
        self.actors.clear();
        self.effects.clear();
        self.monster = None;
        self.levels = None;
        self.sync(guild, filter);
        for a in &mut self.actors {
            let spot = spot_at(a.place, a.index);
            a.stand_on(spot);
            a.age = 100.0;
        }
        self.effects.clear();
    }

    /// Takes over the current state: who came, who left, who does what.
    pub fn sync(&mut self, guild: &Guild, filter: &Filter) {
        self.sync_leads(guild, filter);
        self.sync_workers(guild, filter);
        self.sync_monster(guild, filter);
        self.sync_levels(guild);
    }

    fn sync_leads(&mut self, guild: &Guild, filter: &Filter) {
        let bosses: BTreeSet<ChatId> = guild
            .agents
            .values()
            .filter(|a| a.is_working())
            .map(|a| a.intro.chat)
            .chain(self.actors.iter().filter_map(|a| match a.id {
                ActorId::Worker(_) => Some(a.boss),
                ActorId::Lead(_) => None,
            }))
            .collect();
        let mut active = Vec::new();
        let mut idle = Vec::new();
        for c in guild.chats.values() {
            if !guild.chat_matches(c.id, filter) {
                continue;
            }
            let on_duty = matches!(c.state, ChatState::Busy | ChatState::Asking);
            if on_duty || bosses.contains(&c.id) {
                active.push(c);
            } else if c.state == ChatState::Idle {
                idle.push(c);
            }
        }
        // Those who are already here stay; new ones come in order of their last activity.
        let here = |s: &Self, id| s.actor(ActorId::Lead(id)).is_some_and(|a| !a.leaving);
        active.sort_by_key(|c| (c.state != ChatState::Asking, !here(self, c.id), -c.seen));
        active.truncate(MAX_LEADS);
        idle.sort_by_key(|c| (!here(self, c.id), -c.seen));
        idle.truncate(MAX_LEADS - active.len());

        let mut keep = BTreeSet::new();
        for (c, duty) in active
            .iter()
            .map(|c| (*c, true))
            .chain(idle.iter().map(|c| (*c, false)))
        {
            let id = ActorId::Lead(c.id);
            keep.insert(id);
            let want = if duty { Place::Lead } else { Place::Rest };
            if self.actor(id).is_none() {
                let banner = guild.banner(&c.project);
                self.enter(id, Figure::Lead, banner, c.id, want);
            }
            if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
                a.action = match c.state {
                    ChatState::Busy => c.action,
                    _ if duty && c.state != ChatState::Asking => Action::Thinking,
                    _ => Action::Waiting,
                };
                a.asking = c.state == ChatState::Asking;
                a.banner = guild.banner(&c.project);
                a.wish(want);
                a.leaving = false;
            }
        }
        for a in &mut self.actors {
            if matches!(a.id, ActorId::Lead(_)) && !keep.contains(&a.id) {
                a.leaving = true;
            }
        }
    }

    fn sync_workers(&mut self, guild: &Guild, filter: &Filter) {
        let mut on_stage = self
            .actors
            .iter()
            .filter(|a| matches!(a.id, ActorId::Worker(_)))
            .count();
        self.hidden = 0;
        let mut working: Vec<&Agent> = guild
            .agents
            .values()
            .filter(|a| a.is_working() && guild.chat_matches(a.intro.chat, filter))
            .collect();
        working.sort_by_key(|a| (a.started, a.id));
        for agent in working {
            let id = ActorId::Worker(agent.id);
            if self.actor(id).is_some() {
                continue;
            }
            if on_stage >= MAX_WORKERS {
                self.hidden += 1;
                continue;
            }
            on_stage += 1;
            let role = agent.intro.role;
            let banner = guild.banner(&guild.project_of(agent.intro.chat));
            let place = if fights(agent) {
                Place::Fight
            } else {
                Place::of(agent.action, role).unwrap_or(Place::home(role))
            };
            self.enter(id, Figure::Worker(role), banner, agent.intro.chat, place);
        }
        for a in &mut self.actors {
            let ActorId::Worker(id) = a.id else { continue };
            let Some(agent) = guild.agents.get(&id) else {
                a.gone = true;
                continue;
            };
            if !guild.chat_matches(agent.intro.chat, filter) {
                a.gone = true;
                continue;
            }
            let role = agent.intro.role;
            a.figure = Figure::Worker(role);
            a.banner = guild.banner(&guild.project_of(agent.intro.chat));
            a.in_trouble = agent.in_trouble;
            match agent.outcome() {
                Some(outcome) => {
                    if a.farewell.is_none() {
                        a.farewell = Some(outcome);
                    }
                }
                None => {
                    if a.farewell.take().is_some() {
                        a.leaving = false;
                        a.parcel = false;
                        if matches!(a.act, Act::Grief(..) | Act::Poof(_)) {
                            a.set_act(Act::Work);
                        }
                    }
                    a.action = agent.action;
                    if agent.action != Action::Reporting {
                        a.reported = false;
                        if a.act == Act::Work {
                            a.parcel = false;
                        }
                    }
                    if agent.action == Action::Reporting {
                        a.parcel = !a.reported;
                        a.wish(Place::Rest);
                    } else if fights(agent) {
                        a.wish(Place::Fight);
                    } else if let Some(place) = Place::of(agent.action, role) {
                        a.wish(place);
                    } else if a.place == Place::Fight || a.want == Place::Fight {
                        a.wish(Place::home(role));
                    }
                }
            }
        }
    }

    fn sync_monster(&mut self, guild: &Guild, filter: &Filter) {
        let troubled: Vec<AgentId> = guild
            .agents
            .values()
            .filter(|a| a.in_trouble && a.is_working())
            .filter(|a| guild.chat_matches(a.intro.chat, filter))
            .map(|a| a.id)
            .collect();
        // It is beaten by a check that passes, not by a fighter who drops out.
        let fixed = |id: &AgentId| guild.agents.get(id).is_some_and(|a| !a.in_trouble);
        let victory = self.troubled.iter().any(fixed);
        let trouble = !troubled.is_empty();
        self.troubled = troubled;
        let (x, y) = (crate::layout::MONSTER_X as f32, FLOORS[0] as f32);
        match (&mut self.monster, trouble) {
            (None, true) => {
                self.monster = Some(Monster {
                    age: 0.0,
                    beaten: None,
                    fought: false,
                });
            }
            (Some(m), false) if m.beaten.is_none() => {
                if victory {
                    m.beaten = Some(0.0);
                    self.spark(Spark::Victory, x, y);
                } else {
                    self.monster = None;
                    self.spark(Spark::Poof, x, y);
                }
            }
            (Some(m), true) if m.beaten.is_some() => {
                *m = Monster {
                    age: 0.0,
                    beaten: None,
                    fought: false,
                };
            }
            _ => {}
        }
    }

    fn sync_levels(&mut self, guild: &Guild) {
        let now = Role::ALL.map(|r| guild.skill(r).level);
        if let Some(before) = self.levels {
            for role in Role::ALL {
                if now[role.index()] <= before[role.index()] {
                    continue;
                }
                let hero = self.actors.iter().find(|a| {
                    a.figure == Figure::Worker(role) && (a.farewell.is_some() || a.parcel)
                });
                if let Some((x, y)) = hero.map(|a| (a.x, a.y)) {
                    self.spark(Spark::LevelUp(role), x, y);
                }
            }
        }
        self.levels = Some(now);
    }

    fn spark(&mut self, spark: Spark, x: f32, y: f32) {
        self.effects.push(Effect {
            spark,
            x,
            y,
            age: 0.0,
        });
    }

    fn enter(&mut self, id: ActorId, figure: Figure, banner: usize, boss: ChatId, place: Place) {
        let index = self.free_index(place, id);
        let door = Spot {
            floor: 0,
            x: DOOR_X,
            left: false,
            behind: false,
        };
        let mut actor = Actor {
            id,
            figure,
            banner,
            x: 0.0,
            y: 0.0,
            left: false,
            behind: false,
            on_stairs: false,
            act: Act::Walk,
            action: Action::Thinking,
            asking: false,
            in_trouble: false,
            parcel: false,
            place,
            index,
            age: 0.0,
            act_age: 0.0,
            path: Vec::new(),
            want: place,
            want_age: 0.0,
            reported: false,
            farewell: None,
            leaving: false,
            boss,
            gone: false,
        };
        actor.stand_on(door);
        actor.walk_to(spot_at(place, index));
        self.spark(Spark::Enter, actor.x, actor.y);
        self.actors.push(actor);
    }

    /// The first spot of a place nobody holds.
    fn free_index(&self, place: Place, me: ActorId) -> usize {
        (0..)
            .find(|i| {
                !self
                    .actors
                    .iter()
                    .any(|a| a.id != me && a.place == place && a.index == *i)
            })
            .unwrap_or_default()
    }

    /// Moves time forward by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        // Long gaps (sleep, a hidden window) are walked in small steps, but not forever.
        let mut left = dt.clamp(0.0, 30.0);
        while left > 0.0 {
            let step = left.min(0.05);
            self.step(step);
            left -= step;
        }
    }

    fn step(&mut self, dt: f32) {
        self.time = (self.time + dt) % CLOCK;
        for e in &mut self.effects {
            e.age += dt;
        }
        self.effects.retain(|e| e.age < Effect::LIFE);
        for i in 0..self.actors.len() {
            self.step_actor(i, dt);
        }
        self.actors.retain(|a| !a.gone);
        let fought = self
            .actors
            .iter()
            .any(|a| a.place == Place::Fight && a.act == Act::Work);
        if let Some(m) = &mut self.monster {
            m.age += dt;
            m.fought = fought && m.beaten.is_none();
            if let Some(t) = &mut m.beaten {
                *t += dt;
            }
            if m.beaten.is_some_and(|t| t > Monster::DEATH) {
                self.monster = None;
            }
        }
    }

    fn step_actor(&mut self, i: usize, dt: f32) {
        let a = &mut self.actors[i];
        a.age += dt;
        a.act_age += dt;
        a.want_age += dt;
        match a.act {
            Act::Walk => {
                let worker = matches!(a.id, ActorId::Worker(_));
                if (a.place == Place::Door && !a.leaving)
                    || (a.place == Place::Lead && worker && !a.parcel)
                {
                    // Called back on the way out or on the way to the boss.
                    let want = a.want;
                    self.go(i, want);
                } else if a.advance(dt) {
                    self.arrive(i);
                }
            }
            Act::HandOver(t) => {
                if t + dt < HAND_OVER {
                    a.act = Act::HandOver(t + dt);
                } else {
                    a.parcel = false;
                    a.reported = true;
                    a.leaving = a.farewell.is_some();
                    let next = if a.leaving { Place::Door } else { a.want };
                    let (x, y) = (a.x, a.y);
                    self.go(i, next);
                    self.spark(Spark::Delivered, x, y);
                }
            }
            Act::Grief(outcome, t) => {
                let (long, poof) = match outcome {
                    Outcome::Limit => (LIMIT_NAP, false),
                    Outcome::Vanished => (0.6, true),
                    _ => (GRIEF, false),
                };
                if t + dt < long {
                    a.act = Act::Grief(outcome, t + dt);
                } else if poof {
                    a.act = Act::Poof(0.0);
                    let (x, y) = (a.x, a.y);
                    self.spark(Spark::Poof, x, y);
                } else {
                    a.leaving = true;
                    self.go(i, Place::Door);
                }
            }
            Act::Poof(t) => {
                a.act = Act::Poof(t + dt);
                a.gone |= t + dt > POOF;
            }
            Act::Work => self.decide(i),
        }
    }

    /// An actor at its place: does it have to go somewhere?
    fn decide(&mut self, i: usize) {
        let a = &mut self.actors[i];
        if let Some(outcome) = a.farewell {
            if outcome.is_good() && a.reported {
                a.leaving = true;
                self.go(i, Place::Door);
            } else if outcome.is_good() {
                a.parcel = true;
                self.go(i, Place::Lead);
            } else {
                a.set_act(Act::Grief(outcome, 0.0));
            }
        } else if a.parcel {
            self.go(i, Place::Lead);
        } else if a.leaving {
            self.go(i, Place::Door);
        } else if a.want != a.place && a.act_age >= MIN_STAY && a.want_age >= SETTLE {
            let want = a.want;
            self.go(i, want);
        }
    }

    fn arrive(&mut self, i: usize) {
        let a = &mut self.actors[i];
        if a.leaving && a.place == Place::Door {
            a.gone = true;
        } else if a.parcel && a.place == Place::Lead && matches!(a.id, ActorId::Worker(_)) {
            a.set_act(Act::HandOver(0.0));
        } else {
            a.stand_on(spot_at(a.place, a.index));
        }
    }

    fn go(&mut self, i: usize, place: Place) {
        let id = self.actors[i].id;
        let worker = matches!(id, ActorId::Worker(_));
        let (target, index) = if place == Place::Lead && worker {
            // In front of the boss's table, or straight out when the boss is away.
            let boss = self.actors[i].boss;
            match self
                .actor(ActorId::Lead(boss))
                .filter(|b| b.place == Place::Lead)
            {
                Some(b) => {
                    let s = spot_at(Place::Lead, b.index);
                    let at = Spot {
                        x: s.x + 17,
                        left: true,
                        behind: false,
                        ..s
                    };
                    (at, usize::MAX)
                }
                None => {
                    let s = spot_at(Place::Board, 0);
                    (Spot { left: true, ..s }, usize::MAX)
                }
            }
        } else {
            let index = self.free_index(place, id);
            (spot_at(place, index), index)
        };
        let a = &mut self.actors[i];
        a.place = place;
        a.index = index;
        a.walk_to(target);
    }
}

/// A failed check and the command to repeat it are fought with; reading and repairing
/// the code happen at the usual places.
fn fights(agent: &Agent) -> bool {
    agent.in_trouble && matches!(agent.action, Action::Running | Action::Thinking)
}

impl Actor {
    fn wish(&mut self, place: Place) {
        if self.want != place {
            self.want = place;
            self.want_age = 0.0;
        }
    }

    fn set_act(&mut self, act: Act) {
        self.act = act;
        self.act_age = 0.0;
    }

    fn stand_on(&mut self, spot: Spot) {
        self.x = spot.x as f32;
        self.y = FLOORS[spot.floor] as f32;
        self.left = spot.left;
        self.behind = spot.behind;
        self.on_stairs = false;
        self.path.clear();
        self.set_act(Act::Work);
    }

    fn floor(&self) -> usize {
        (0..FLOORS.len())
            .min_by_key(|f| (FLOORS[*f] - self.y.round() as i32).abs())
            .unwrap_or_default()
    }

    fn walk_to(&mut self, to: Spot) {
        self.path.clear();
        let mut floor = self.floor();
        let mut add = |x: i32, floor: usize, stairs: bool| {
            self.path.push(Step {
                x: x as f32,
                y: FLOORS[floor] as f32,
                stairs,
            });
        };
        while floor < to.floor {
            let (bottom, top) = STAIRS[floor];
            add(bottom, floor, false);
            floor += 1;
            add(top, floor, true);
        }
        while floor > to.floor {
            floor -= 1;
            let (bottom, top) = STAIRS[floor];
            add(top, floor + 1, false);
            add(bottom, floor, true);
        }
        add(to.x, to.floor, false);
        self.path.reverse();
        self.behind = false;
        self.set_act(Act::Walk);
    }

    /// Walks for `dt` seconds; true when the end of the path is reached.
    fn advance(&mut self, dt: f32) -> bool {
        let mut time = dt;
        while let Some(step) = self.path.last().copied() {
            let (dx, dy) = (step.x - self.x, step.y - self.y);
            let distance = dx.hypot(dy);
            let speed = if step.stairs { STAIR_SPEED } else { SPEED };
            self.on_stairs = step.stairs;
            if dx.abs() > 0.5 {
                self.left = dx < 0.0;
            }
            if distance > speed * time {
                let k = speed * time / distance;
                self.x += dx * k;
                self.y += dy * k;
                return false;
            }
            time -= distance / speed;
            (self.x, self.y) = (step.x, step.y);
            self.path.pop();
        }
        self.on_stairs = false;
        if self.parcel && self.place == Place::Lead {
            self.left = true;
        }
        true
    }

    /// Where the actor's work is done and its spot is free of others.
    pub fn is_settled(&self) -> bool {
        self.act == Act::Work && self.index < spots(self.place).len()
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.farewell
    }
}

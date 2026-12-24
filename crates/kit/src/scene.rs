//! Puts a scene together: back, live things, actors behind furniture, furniture,
//! the other actors, light, bubbles. The same order in every world.

use guild_core::event::ChatId;
use guild_core::layout::{FLOORS, HEIGHT, MONSTER_X, Place, WIDTH};
use guild_core::stage::{Act, Actor, ActorId, Effect, Figure, Spark, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, rgb};
use guild_gfx::font;

use crate::creature::{self, Art};
use crate::emote;
use crate::palette::{OUTLINE, WARN, WHITE, banner_color, figure_color, role_color};
use crate::world::World;

/// The still layers of one world and a scratch canvas.
pub struct Painter {
    world: &'static dyn World,
    back: Canvas,
    front: Canvas,
    scratch: Canvas,
}

/// Who gets a name tag, and who a letter: chats that answered while nobody looked.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    pub hover: Option<ActorId>,
    pub selected: Option<ActorId>,
    pub news: Vec<ChatId>,
}

impl Marks {
    fn has_letter(&self, a: &Actor) -> bool {
        let is_news = matches!(a.id, ActorId::Lead(id) if self.news.contains(&id));
        is_news && a.act == Act::Work && !a.asking
    }
}

impl Painter {
    pub fn new(world: &'static dyn World) -> Self {
        let mut back = Canvas::new(WIDTH, HEIGHT);
        back.clear(world.ink().back);
        world.paint_back(&mut back);
        let mut front = Canvas::new(WIDTH, HEIGHT);
        world.paint_front(&mut front);
        Self {
            world,
            back,
            front,
            scratch: Canvas::new(creature::BOX.0, creature::BOX.1),
        }
    }

    pub fn world(&self) -> &'static dyn World {
        self.world
    }

    /// Draws the scene with its corner at the canvas origin. `label` gives the name tag.
    pub fn paint(
        &mut self,
        c: &mut Canvas,
        stage: &Stage,
        marks: &Marks,
        label: &dyn Fn(ActorId) -> String,
    ) {
        let time = stage.time;
        let world = self.world;
        c.blit_opaque(&self.back, 0, 0);
        world.paint_live(c, stage, time);
        if let Some(m) = &stage.monster {
            world.paint_monster(c, m, MONSTER_X, FLOORS[0], time);
        }

        // Passers-by keep to the wall: nobody walks over a face. Then come those behind
        // the desks, the desks, and those who stand in front of them.
        let mut order: Vec<&Actor> = stage.actors.iter().collect();
        order.sort_by_key(|a| (depth(a), lane(a), a.id));
        let front = order.partition_point(|a| depth(a) < Depth::Room);
        for a in &order[..front] {
            self.actor(c, a, marks, time);
        }
        c.blit(&self.front, 0, 0);
        for a in &order[front..] {
            self.actor(c, a, marks, time);
        }
        world.paint_air(c, stage, time);
        for e in &stage.effects {
            world.paint_effect(c, e);
        }
        // Bubbles do not cover each other: those of people at their places come first,
        // a passer-by waits until there is room.
        let mut taken: Vec<Rect> = Vec::new();
        let named = |a: &Actor| marks.hover == Some(a.id) || marks.selected == Some(a.id);
        let (walking, standing): (Vec<&Actor>, Vec<&Actor>) =
            order.iter().partition(|a| a.act == Act::Walk);
        for a in standing.into_iter().chain(walking) {
            let letter = marks.has_letter(a);
            if named(a) || !(letter || emote::is_shown(a)) {
                continue;
            }
            let (x, mut y) = spot_of(a);
            y -= 25 + hat_height(world, a.figure);
            let mut area = Rect::new(x - 7, y - 14, 15, 12);
            let is_free = |r: &Rect| taken.iter().all(|t| t.intersect(r).is_empty());
            if !is_free(&area) {
                area.y -= 13;
                if a.act == Act::Walk || !is_free(&area) {
                    continue;
                }
                y -= 13;
            }
            taken.push(area);
            if letter {
                emote::letter(c, x, y);
            } else {
                emote::draw(c, a, x, y, time);
            }
        }
        if stage.hidden > 0 {
            let text = format!("+{}", stage.hidden);
            let w = font::width(&text) + 6;
            c.soft_rect(Rect::new(34, FLOORS[0] - 60, w, 11), OUTLINE);
            c.text(37, FLOORS[0] - 60, &text, WARN);
        }
        // Tags last, so that nothing covers a name.
        for id in [marks.selected, marks.hover].into_iter().flatten() {
            if let Some(a) = stage.actor(id) {
                tag(c, world, a, &label(id));
            }
        }
    }

    fn actor(&mut self, c: &mut Canvas, a: &Actor, marks: &Marks, time: f32) {
        let (x, y) = spot_of(a);
        if marks.selected == Some(a.id) {
            c.oval(Rect::new(x - 10, y - 3, 20, 6), alpha(WHITE, 90));
            c.oval(Rect::new(x - 8, y - 2, 16, 4), alpha(WARN, 140));
        } else if !a.on_stairs && !matches!(a.act, Act::Poof(_)) {
            creature::draw_shadow(c, x, y);
        }
        let outfit = self.world.outfit(a.figure);
        let held = held(self.world, a);
        creature::draw(c, &mut self.scratch, a, &outfit, held, time, (x, y));
    }
}

fn held(world: &dyn World, a: &Actor) -> Option<Art> {
    if a.asking {
        return None;
    }
    if a.parcel {
        return Some(world.parcel());
    }
    match a.act {
        Act::Work if a.place == Place::Fight => Some(world.weapon()),
        Act::Work if a.place == Place::Rest => Some(world.mug()),
        Act::Work => world.held(a.figure, a.action),
        _ => None,
    }
}

/// Order of drawing, from the wall to the viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Depth {
    Passing,
    BehindDesk,
    Room,
    InFrontOfDesk,
}

fn depth(a: &Actor) -> Depth {
    let at_desks = matches!(a.place, Place::Lead | Place::Write);
    if a.act == Act::Walk && !a.on_stairs {
        Depth::Passing
    } else if a.behind {
        Depth::BehindDesk
    } else if at_desks && a.act != Act::Walk {
        Depth::InFrontOfDesk
    } else {
        Depth::Room
    }
}

/// How many pixels the feet are below the line of the floor: groups get depth.
fn lane(a: &Actor) -> i32 {
    match depth(a) {
        Depth::Passing => -1 - (a.id.seed() % 2) as i32,
        Depth::InFrontOfDesk => 4,
        Depth::BehindDesk | Depth::Room => 0,
    }
}

/// Where the feet are drawn.
fn spot_of(a: &Actor) -> (i32, i32) {
    (a.x.round() as i32, a.y.round() as i32 + lane(a))
}

fn hat_height(world: &dyn World, figure: Figure) -> i32 {
    world
        .outfit(figure)
        .hat
        .map_or(0, |hat| (-hat.at.1 - 6).max(0))
}

/// The chat whose sign over the head is at this point: a raised hand that calls its
/// person, or the letter of one that is in the `news`.
pub fn sign_at(stage: &Stage, news: &dyn Fn(ChatId) -> bool, (x, y): (i32, i32)) -> Option<ChatId> {
    let near = |a: &Actor| {
        let (ax, ay) = spot_of(a);
        // Generous: the bubble hops, and hats differ in height.
        Rect::new(ax - 9, ay - 52, 19, 26).contains(x, y)
    };
    let calls = |a: &&Actor| match a.id {
        ActorId::Lead(id) => near(a) && (a.asking || (news(id) && a.act == Act::Work)),
        ActorId::Worker(_) => false,
    };
    let signs = stage.actors.iter().filter(calls);
    let nearest = signs.min_by_key(|a| (spot_of(a).0 - x).abs())?;
    match nearest.id {
        ActorId::Lead(id) => Some(id),
        ActorId::Worker(_) => None,
    }
}

/// The actor at a point of the scene, the front one first.
pub fn actor_at(stage: &Stage, x: i32, y: i32) -> Option<ActorId> {
    stage
        .actors
        .iter()
        .filter(|a| !matches!(a.act, Act::Poof(_)))
        .filter(|a| {
            let (ax, ay) = spot_of(a);
            Rect::new(ax - 9, ay - 24, 18, 26).contains(x, y)
        })
        .min_by_key(|a| ((a.x.round() as i32 - x).abs(), a.behind))
        .map(|a| a.id)
}

/// The name of an actor, in the place of its bubble.
fn tag(c: &mut Canvas, world: &dyn World, a: &Actor, text: &str) {
    let text = font::fit(text, 170);
    let (x, y) = spot_of(a);
    let w = font::width(&text) + 11;
    let left = (x - w / 2).clamp(1, WIDTH - w - 1);
    let top = (y - 38 - hat_height(world, a.figure)).max(1);
    let r = Rect::new(left, top, w, 12);
    c.soft_rect(
        Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2),
        alpha(OUTLINE, 130),
    );
    c.soft_rect(r, OUTLINE);
    c.rect(left + 3, top + 3, 3, 6, figure_color(a.figure));
    c.rect(left + 3, top + 3, 3, 2, banner_color(a.banner));
    c.text(left + 8, top, &text, WHITE);
    for i in 0..3 {
        c.rect(x - 2 + i, r.bottom() + i, 5 - 2 * i, 1, OUTLINE);
    }
}

/// The common look of short effects.
pub fn spark(c: &mut Canvas, e: &Effect) {
    let t = e.age / Effect::LIFE;
    let (x, y) = (e.x.round() as i32, e.y.round() as i32);
    let rays = |c: &mut Canvas, n: i32, reach: f32, up: f32, color: Color| {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let r = 5.0 + reach * t.sqrt();
            let (px, py) = (
                x + (a.cos() * r) as i32,
                y - 14 - (up * t) as i32 + (a.sin() * r * 0.8) as i32,
            );
            if t < 0.6 || i % 2 == 0 {
                c.rect(px, py, 2, 2, color);
            }
        }
    };
    match e.spark {
        Spark::Enter => {
            for i in 0..4 {
                let dx = ((t * 9.0) as i32 + i) * if i % 2 == 0 { 1 } else { -1 };
                if t < 0.5 {
                    c.rect(x + dx, y - 2 - i % 2, 2, 2, alpha(WHITE, 120));
                }
            }
        }
        Spark::Delivered => {
            rays(c, 8, 9.0, 4.0, rgb(0xF9D65C));
            let rise = (t * 16.0) as i32;
            if t < 0.85 {
                c.sprite(
                    &["....g", "...gg", "g.gg.", "ggg..", ".g..."],
                    &[('g', rgb(0x5FD068))],
                    x - 2,
                    y - 34 - rise,
                    false,
                );
            }
        }
        Spark::LevelUp(role) => {
            rays(c, 12, 20.0, 10.0, role_color(role));
            rays(c, 8, 12.0, 14.0, rgb(0xFFE27A));
            let rise = (t.sqrt() * 14.0) as i32;
            let art = [
                "...y...", "..yyy..", ".yywyy.", "yyywyyy", "..yyy..", "..yyy..",
            ];
            let colors = [('y', rgb(0xFFD23F)), ('w', WHITE)];
            c.sprite(&art, &colors, x - 3, y - 38 - rise, false);
        }
        Spark::Victory => {
            rays(c, 14, 30.0, 8.0, rgb(0xFFE27A));
            rays(c, 10, 18.0, 4.0, WHITE);
        }
        Spark::Poof => rays(c, 9, 13.0, 9.0, alpha(rgb(0xCFC8DC), 190)),
    }
}

//! Made-up stages for looking at a world while drawing it, and for picture tests.

use guild_core::event::*;
use guild_core::layout::{HEIGHT, WIDTH};
use guild_core::model::{Filter, Guild};
use guild_core::stage::{ActorId, Figure, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb};

use crate::creature;
use crate::palette::banner_color;
use crate::scene::{Marks, Painter};
use crate::words::Lang;
use crate::world::World;

/// How full the stage is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crowd {
    Empty,
    /// One or two at each kind of place, a failed check, a question.
    Normal,
    /// Every spot taken and a second row.
    Full,
}

/// A stage at rest: everybody stands at their place.
pub fn stage(crowd: Crowd) -> Stage {
    let mut guild = Guild::new();
    let mut send = |kind| guild.apply(&Event::new(0, kind));
    let chats = match crowd {
        Crowd::Empty => 0,
        Crowd::Normal => 5,
        Crowd::Full => 9,
    };
    for n in 0..chats {
        let chat = ChatId(n + 1);
        send(EventKind::Chat {
            chat,
            project: format!("project-{n}").into(),
            title: "made-up chat".into(),
        });
        let state = match n {
            0 | 4 => ChatState::Busy,
            1 => ChatState::Asking,
            _ => ChatState::Idle,
        };
        send(EventKind::ChatState { chat, state });
    }
    let per_action = match crowd {
        Crowd::Empty => 0,
        Crowd::Normal => 2,
        Crowd::Full => 4,
    };
    let mut n = 0;
    for round in 0..per_action {
        for action in Action::ALL {
            n += 1;
            let agent = AgentId(n * 7919);
            let role = Role::ALL[(n as usize * 3 + round) % Role::ALL.len()];
            send(EventKind::Started {
                agent,
                intro: Box::new(AgentIntro {
                    chat: ChatId(1 + n % 2),
                    parent: None,
                    role,
                    type_name: "made-up".into(),
                    task: "made-up task".into(),
                    model: "opus".into(),
                    phase: None,
                }),
            });
            if action == Action::Reporting {
                continue;
            }
            send(EventKind::Did {
                agent,
                action,
                tool: "Tool".into(),
            });
            if action == Action::Running && round == 0 {
                send(EventKind::Checked {
                    agent,
                    passed: false,
                });
            }
        }
    }
    let mut stage = Stage::new();
    stage.snap(&guild, &Filter::All);
    stage
}

/// The scene of a world after `seconds` of a stage's life.
pub fn scene(world: &'static dyn World, mut stage: Stage, seconds: f32) -> Canvas {
    stage.tick(seconds);
    let mut c = Canvas::new(WIDTH, HEIGHT);
    c.clear(world.ink().back);
    world.paint_around(&mut c, Rect::new(0, 0, WIDTH, HEIGHT));
    Painter::new(world).paint(&mut c, &stage, &Marks::default(), &|_| String::new());
    c
}

/// Every figure of a world with every thing it can hold, one figure per row.
pub fn wardrobe(world: &'static dyn World) -> Canvas {
    let figures: Vec<Figure> = [Figure::Lead]
        .into_iter()
        .chain(Role::ALL.map(Figure::Worker))
        .collect();
    let columns = Action::ALL.len() as i32 + 4;
    let mut c = Canvas::new(40 * columns + 60, 50 * figures.len() as i32);
    c.clear(rgb(0x6B6480));
    let mut scratch = Canvas::new(creature::BOX.0, creature::BOX.1);
    let model = stage(Crowd::Normal);
    let Some(base) = model
        .actors
        .iter()
        .find(|a| matches!(a.id, ActorId::Worker(_)))
    else {
        return c;
    };
    for (row, figure) in figures.iter().enumerate() {
        let y = 44 + 50 * row as i32;
        let mut a = base.clone();
        a.figure = *figure;
        a.banner = row;
        a.in_trouble = false;
        a.place = guild_core::layout::Place::Write;
        let outfit = world.outfit(*figure);
        let things = Action::ALL
            .iter()
            .map(|action| (*action, world.held(*figure, *action)))
            .chain([
                (Action::Running, Some(world.weapon())),
                (Action::Waiting, Some(world.mug())),
                (Action::Reporting, Some(world.parcel())),
            ]);
        for (column, (action, held)) in things.enumerate() {
            a.action = action;
            let x = 20 + 40 * column as i32;
            creature::draw_shadow(&mut c, x, y);
            creature::draw(&mut c, &mut scratch, &a, &outfit, held, 0.4, (x, y));
        }
        let x = 40 * columns - 20;
        creature::portrait(&mut c, *figure, &outfit, x, y - 22, banner_color(row));
        let words = world.words(Lang::En);
        let name = match figure {
            Figure::Lead => words.lead,
            Figure::Worker(role) => words.role(*role),
        };
        c.text(x + 22, y - 14, name, rgb(0xFFFFFF));
    }
    c
}

//! Draws the plain creature in all its poses to a PNG: `creatures <file.png>`.

use std::path::Path;

use guild_core::event::*;
use guild_core::layout::Place;
use guild_core::model::{Filter, Guild};
use guild_core::stage::{Act, Actor, ActorId, Figure, Stage};
use guild_gfx::canvas::{Rect, rgb};
use guild_gfx::{Canvas, export};
use guild_kit::creature::{self, Outfit};
use guild_kit::{emote, palette};

fn actor(role: Role, seed: u64) -> Actor {
    let mut guild = Guild::new();
    guild.apply(&Event::new(
        0,
        EventKind::Started {
            agent: AgentId(seed),
            intro: Box::new(AgentIntro {
                chat: ChatId(1),
                parent: None,
                role,
                type_name: "x".into(),
                task: "x".into(),
                model: "x".into(),
                phase: None,
            }),
        },
    ));
    let mut stage = Stage::new();
    stage.snap(&guild, &Filter::All);
    let a = stage.actor(ActorId::Worker(AgentId(seed)));
    a.expect("on stage").clone()
}

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("creatures.png".into());
    let acts: Vec<(Act, Action, Place)> = Action::ALL
        .iter()
        .map(|a| (Act::Work, *a, Place::Write))
        .chain([
            (Act::Work, Action::Running, Place::Fight),
            (Act::Work, Action::Waiting, Place::Rest),
            (Act::Walk, Action::Thinking, Place::Write),
            (Act::HandOver(0.8), Action::Reporting, Place::Lead),
            (
                Act::Grief(Outcome::Limit, 1.0),
                Action::Thinking,
                Place::Write,
            ),
            (
                Act::Grief(Outcome::Failed, 1.0),
                Action::Thinking,
                Place::Write,
            ),
            (Act::Poof(0.5), Action::Thinking, Place::Write),
        ])
        .collect();
    let frames = 6;
    let mut c = Canvas::new(40 * frames + 10, 44 * acts.len() as i32);
    c.clear(rgb(0x6B6480));
    let mut scratch = Canvas::new(creature::BOX.0, creature::BOX.1);
    for (row, (act, action, place)) in acts.iter().enumerate() {
        let role = Role::ALL[row % Role::ALL.len()];
        let mut a = actor(role, 7);
        (a.act, a.action, a.place) = (*act, *action, *place);
        let outfit = Outfit {
            skin: palette::figure_color(Figure::Worker(role)),
            hat: None,
            hides_curl: false,
            chest: None,
            back: None,
        };
        for f in 0..frames {
            let (x, y) = (24 + 40 * f, 40 + 44 * row as i32);
            let t = f as f32 * 0.13 + 3.0;
            c.fill(Rect::new(x - 18, y, 36, 1), rgb(0x57506B));
            creature::draw_shadow(&mut c, x, y);
            creature::draw(&mut c, &mut scratch, &a, &outfit, None, t, (x, y));
            emote::draw(&mut c, &a, x, y - 22, t);
        }
    }
    export::save_png(&c.scaled(3), Path::new(&path))
}

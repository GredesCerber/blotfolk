//! More looks at this world: `sheet_dnd <folder>` draws the night around the scene in
//! several window sizes, the monster in its moods and the house while people walk, and
//! prints what an idle scene costs.

use std::path::Path;
use std::time::Instant;

use guild_core::event::{
    Action, AgentId, AgentIntro, ChatId, ChatState, Event, EventKind, Outcome, Role,
};
use guild_core::layout::{HEIGHT, WIDTH};
use guild_core::model::{Filter, Guild};
use guild_core::stage::{Monster, Stage};
use guild_dnd::Dnd;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb};
use guild_gfx::export::save_png;
use guild_kit::World;
use guild_kit::preview::{Crowd, scene, stage};
use guild_kit::scene::{Marks, Painter};

static WORLD: Dnd = Dnd;

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or(".".into());
    let out = |name: &str| Path::new(&folder).join(name);
    let inside = scene(&WORLD, stage(Crowd::Normal), 0.4);
    for (w, h) in [(640, 360), (720, 400), (800, 450), (960, 540), (1000, 560)] {
        let mut c = Canvas::new(w, h);
        // The place the app gives to the scene; its panels are flat here.
        let at = Rect::new(
            150 + (w - 150 - WIDTH) / 2,
            24 + (h - 60 - HEIGHT) / 2,
            WIDTH,
            HEIGHT,
        );
        WORLD.paint_around(&mut c, at);
        c.blit(&inside, at.x, at.y);
        let panel = WORLD.ink().panel;
        c.rect(0, 0, w, 24, panel);
        c.rect(0, 0, 150, h, panel);
        c.rect(0, h - 36, w, 36, panel);
        save_png(&c.scaled(2), &out(&format!("around-{w}.png")))?;
    }
    save_png(&monsters().scaled(4), &out("monster.png"))?;
    walk(&out)?;
    cost();
    Ok(())
}

fn monsters() -> Canvas {
    let mut c = Canvas::new(70 * 6, 62 * 3);
    c.clear(rgb(0x3A4656));
    for i in 0..18 {
        let t = (i % 6) as f32;
        let monster = Monster {
            age: if i == 0 { 0.2 } else { 5.0 },
            beaten: (i >= 12).then_some(t * 0.27),
            fought: (6..12).contains(&i),
        };
        let (x, y) = (35 + 70 * (i % 6), 58 + 62 * (i / 6));
        // Six moments of one round of the fight, in steps of a sixth of a second.
        let time = match i {
            6..12 => 3.01 + [2.0, 3.0, 4.0, 5.0, 11.0, 13.0][i as usize - 6] / 6.0,
            _ => t * 0.17 + 1.42,
        };
        WORLD.paint_monster(&mut c, &monster, x, y, time);
    }
    c
}

/// A small party comes in, goes upstairs and hands over its results.
fn walk(out: &dyn Fn(&str) -> std::path::PathBuf) -> std::io::Result<()> {
    let mut guild = Guild::new();
    let mut at = 0;
    let mut send = |guild: &mut Guild, kind| {
        at += 1;
        guild.apply(&Event::new(at, kind));
    };
    let chat = ChatId(1);
    send(
        &mut guild,
        EventKind::Chat {
            chat,
            project: "made-up".into(),
            title: "made-up".into(),
        },
    );
    send(
        &mut guild,
        EventKind::ChatState {
            chat,
            state: ChatState::Busy,
        },
    );
    let mut painter = Painter::new(&WORLD);
    let mut stage = Stage::new();
    stage.sync(&guild, &Filter::All);
    stage.tick(6.0);
    let party = [
        (Role::Scout, Action::Searching),
        (Role::Fixer, Action::Running),
        (Role::Reader, Action::Reading),
        (Role::Maker, Action::Browsing),
    ];
    for (n, (role, action)) in party.into_iter().enumerate() {
        let agent = AgentId(n as u64 * 31 + 5);
        let intro = Box::new(AgentIntro {
            chat,
            parent: None,
            role,
            type_name: "made-up".into(),
            task: "made-up".into(),
            model: "opus".into(),
            phase: None,
        });
        send(&mut guild, EventKind::Started { agent, intro });
        send(
            &mut guild,
            EventKind::Did {
                agent,
                action,
                tool: "Tool".into(),
            },
        );
        stage.sync(&guild, &Filter::All);
        stage.tick(if n == 3 { 0.35 } else { 1.1 });
    }
    let mut look = |stage: &Stage, name: &str| {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        painter.paint(&mut c, stage, &Marks::default(), &|_| String::new());
        save_png(&c.scaled(3), &out(&format!("{name}.png")))
    };
    for (name, wait) in [
        ("walk-1", 0.0),
        ("walk-2", 2.6),
        ("walk-3", 3.0),
        ("walk-4", 6.0),
    ] {
        stage.tick(wait);
        look(&stage, name)?;
    }
    // Everybody is done and goes past the tables to the captain.
    for n in 0..4 {
        let agent = AgentId(n * 31 + 5);
        let outcome = Outcome::Done;
        send(&mut guild, EventKind::Ended { agent, outcome });
    }
    stage.sync(&guild, &Filter::All);
    for (name, wait) in [("walk-5", 5.6), ("walk-6", 0.9), ("walk-7", 0.9)] {
        stage.tick(wait);
        look(&stage, name)?;
    }
    Ok(())
}

/// How much an empty house moves: changed frames, rows and the time to draw one.
fn cost() {
    let mut painter = Painter::new(&WORLD);
    let mut stage = Stage::new();
    let mut before = Canvas::new(WIDTH, HEIGHT);
    let (mut frames, mut rows, mut pixels) = (0, 0, 0);
    let start = Instant::now();
    for _ in 0..240 {
        stage.tick(1.0 / 24.0);
        let mut c = Canvas::new(WIDTH, HEIGHT);
        painter.paint(&mut c, &stage, &Marks::default(), &|_| String::new());
        let changed = c
            .pixels()
            .iter()
            .zip(before.pixels())
            .filter(|(a, b)| a != b)
            .count();
        frames += usize::from(changed > 0);
        pixels += changed;
        rows += (0..HEIGHT).filter(|y| c.row(*y) != before.row(*y)).count();
        before = c;
    }
    let each = start.elapsed().as_secs_f32() * 1000.0 / 240.0;
    println!(
        "idle: {:.1} changed frames a second, {} rows and {} pixels in each, {each:.2} ms a frame",
        frames as f32 / 10.0,
        rows / frames.max(1),
        pixels / frames.max(1),
    );
}

//! Pictures `look_office` does not make: the street around the house in a larger
//! window, a working day in motion and the life of the monster, with the time it takes
//! to draw. `look_more <folder>`.

use std::path::Path;
use std::time::Instant;

use guild_core::event::*;
use guild_core::layout::{HEIGHT, WIDTH};
use guild_core::model::{Filter, Guild};
use guild_core::stage::{Monster, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb};
use guild_gfx::export::save_png;
use guild_kit::World;
use guild_kit::preview::{Crowd, scene, stage};
use guild_office::Office;

static WORLD: Office = Office;

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or(".".into());
    let out = |name: &str| Path::new(&folder).join(name);
    let house = scene(&WORLD, stage(Crowd::Normal), 0.4);
    for (w, h) in [(640, 360), (720, 400), (800, 450), (960, 540), (1000, 560)] {
        // Where the app puts the scene: bars at the left, top and bottom.
        let at = Rect::new(
            150 + (w - 150 - WIDTH) / 2,
            24 + (h - 24 - 36 - HEIGHT) / 2,
            WIDTH,
            HEIGHT,
        );
        let mut c = Canvas::new(w, h);
        let start = Instant::now();
        WORLD.paint_around(&mut c, at);
        println!("around {w}x{h}: {:?}", start.elapsed());
        c.blit(&house, at.x, at.y);
        let free = c.crop(Rect::new(150, 24, w - 150, h - 60));
        save_png(&free.scaled(2), &out(&format!("around-{w}.png")))?;
    }

    // Newcomers at the open door, a fight, results on the way.
    save_png(&morning(0.12).scaled(3), &out("day-door.png"))?;
    save_png(&morning(4.2).scaled(3), &out("day-walk.png"))?;
    // Passers-by behind the desks, on both sides of the stairs.
    for (k, seconds) in [7.4, 8.2, 15.6, 16.1].into_iter().enumerate() {
        let floor = morning(seconds).crop(Rect::new(0, 150, WIDTH, 50));
        save_png(&floor.scaled(3), &out(&format!("day-desks{k}.png")))?;
    }
    save_png(&morning(17.0).scaled(3), &out("day-results.png"))?;
    let fight = scene(&WORLD, stage(Crowd::Normal), 17.6);
    save_png(
        &fight.crop(Rect::new(270, 194, 210, 100)).scaled(5),
        &out("day-fight.png"),
    )?;

    for crowd in [Crowd::Empty, Crowd::Full] {
        let stage = stage(crowd);
        let mut c = Canvas::new(WIDTH, HEIGHT);
        let start = Instant::now();
        for k in 0..200 {
            WORLD.paint_live(&mut c, &stage, k as f32 * 0.1);
            WORLD.paint_air(&mut c, &stage, k as f32 * 0.1);
        }
        println!("live, {crowd:?}: {:?}", start.elapsed() / 200);
    }
    save_png(&monsters().scaled(3), &out("monster.png"))
}

/// Six agents come in through the door one after another; two are done at 9 seconds.
fn morning(seconds: f32) -> Canvas {
    let mut guild = Guild::new();
    let mut stage = Stage::new();
    let chat = ChatId(1);
    let send = |guild: &mut Guild, kind| guild.apply(&Event::new(0, kind));
    send(
        &mut guild,
        EventKind::Chat {
            chat,
            project: "made-up".into(),
            title: "made-up".into(),
        },
    );
    let state = ChatState::Busy;
    send(&mut guild, EventKind::ChatState { chat, state });
    stage.snap(&guild, &Filter::All);
    let actions = [
        Action::Reading,
        Action::Writing,
        Action::Browsing,
        Action::Running,
        Action::Writing,
        Action::Searching,
    ];
    let mut time = 0.0;
    let mut come = 0;
    let mut gone = false;
    while time < seconds {
        if come < actions.len() && time >= come as f32 * 0.7 {
            let agent = AgentId(come as u64 * 7919 + 3);
            let intro = Box::new(AgentIntro {
                chat,
                parent: None,
                role: Role::ALL[come],
                type_name: "made-up".into(),
                task: "made-up".into(),
                model: "opus".into(),
                phase: None,
            });
            send(&mut guild, EventKind::Started { agent, intro });
            let (action, tool) = (actions[come], "Tool".into());
            send(
                &mut guild,
                EventKind::Did {
                    agent,
                    action,
                    tool,
                },
            );
            come += 1;
        }
        if time > 12.0 && !gone {
            gone = true;
            for k in [1, 4] {
                let agent = AgentId(k * 7919 + 3);
                let outcome = Outcome::Done;
                send(&mut guild, EventKind::Ended { agent, outcome });
            }
        }
        stage.sync(&guild, &Filter::All);
        stage.tick(0.05);
        time += 0.05;
    }
    scene(&WORLD, stage, 0.0)
}

/// Idle, hit, dying.
fn monsters() -> Canvas {
    let mut c = Canvas::new(50 * 9, 56 * 3);
    c.clear(rgb(0x3A3454));
    for k in 0..9 {
        let t = k as f32;
        let rows = [
            (false, None, t * 0.21 + 1.0),
            (true, None, 2.75 + t / 9.0),
            (false, Some(t * 0.195), 1.0),
        ];
        for (row, (fought, beaten, time)) in rows.into_iter().enumerate() {
            let m = Monster {
                age: 5.0,
                beaten,
                fought,
            };
            WORLD.paint_monster(&mut c, &m, 28 + 50 * k, 52 + 56 * row as i32, time);
        }
    }
    c
}

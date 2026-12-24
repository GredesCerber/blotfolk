//! Pictures of the app drawn to files, without a window: for the README, for tests and
//! for looking at the app when the screen is off.

use std::io;

use guild_claude::Who;
use guild_core::event::Millis;
use guild_core::stage::ActorId;
use guild_gfx::Canvas;
use guild_gfx::anim::save_gif;
use guild_gfx::export::save_png;
use guild_kit::Lang;

use crate::app::{App, Input, Key, Mode};
use crate::args::{Args, Panel};
use crate::demo::{Demo, PICTURE_TIME};
use crate::feed::{self, Feed, Message};

const GIF_FPS: u16 = 12;

/// Draws what the arguments ask for.
pub fn draw(args: &Args, lang: Lang) -> io::Result<()> {
    let mut show = if args.demo {
        demo(args, lang)
    } else {
        live(args, lang)?
    };
    // Pictures never hold texts of real chats: these two panels are for the demo.
    let private = matches!(args.open, Panel::Result | Panel::Task);
    if args.demo || !private {
        show.open(&args.open);
    }
    let mut canvas = Canvas::new(args.size.0, args.size.1);
    if let Some(path) = &args.shot {
        show.app.render(&mut canvas);
        save_png(&canvas.scaled(args.scale), path)?;
    }
    if let Some(path) = &args.gif {
        let mut frames = Vec::new();
        let step = args.switch.map(|s| (s * f32::from(GIF_FPS)) as usize);
        for n in 0..(args.seconds * f32::from(GIF_FPS)) as usize {
            if n > 0 && step.is_some_and(|step| n.is_multiple_of(step.max(1))) {
                show.app.input(Input::Key(Key::World));
            }
            show.app.render(&mut canvas);
            frames.push(canvas.clone());
            show.run(1.0 / f32::from(GIF_FPS));
        }
        save_gif(&frames, path, args.scale, GIF_FPS)?;
    }
    Ok(())
}

struct Show {
    app: App,
    demo: Option<Demo>,
    now: f64,
}

impl Show {
    /// Lets the show go on for some seconds.
    fn run(&mut self, seconds: f32) {
        let mut left = seconds;
        while left > 0.001 {
            let dt = left.min(1.0 / 30.0);
            left -= dt;
            self.now += f64::from(dt) * 1000.0;
            let now = self.now as Millis;
            let events = self.demo.as_mut().map_or(Vec::new(), |demo| demo.poll(now));
            self.app.update(now, dt, &events);
        }
    }

    fn open(&mut self, panel: &Panel) {
        let app = &mut self.app;
        match panel {
            Panel::None => {}
            Panel::Result => {
                // The longest one has the most to look at.
                let Some(demo) = &self.demo else { return };
                let done = app.guild.agents.values().filter(|a| !a.is_working());
                let reports = done.map(|a| (Who::Agent(a.id), demo.said(Who::Agent(a.id))));
                let best = reports.max_by_key(|(_, report)| report.text.len());
                if let Some((who, report)) = best {
                    app.show_result(who, report);
                }
            }
            Panel::Task => app.fill_demo_task(),
            Panel::History | Panel::Help | Panel::Board => app.panel = panel.clone(),
            Panel::Card => {
                // Somebody with a long log makes the best card.
                let best = app
                    .stage
                    .actors
                    .iter()
                    .filter_map(|a| match a.id {
                        ActorId::Worker(id) => app.guild.agents.get(&id),
                        ActorId::Lead(_) => None,
                    })
                    .max_by_key(|a| a.log.len())
                    .map(|a| ActorId::Worker(a.id));
                app.select(best);
            }
        }
    }
}

fn demo(args: &Args, lang: Lang) -> Show {
    let mut app = App::new(Mode::Demo, args.world.unwrap_or(0), lang, PICTURE_TIME, 0);
    let mut demo = Demo::new(PICTURE_TIME, lang);
    let mut events = demo.past();
    events.extend(demo.poll(PICTURE_TIME));
    app.begin(&events);
    let mut show = Show {
        app,
        demo: Some(demo),
        now: PICTURE_TIME as f64,
    };
    show.run(args.at);
    show
}

/// Reads this computer's transcripts once and lets everybody take their places.
fn live(args: &Args, lang: Lang) -> io::Result<Show> {
    let now = feed::now();
    let mut app = App::new(
        Mode::Live,
        args.world.unwrap_or(0),
        lang,
        now,
        feed::local_offset(),
    );
    let home = args
        .home
        .clone()
        .or_else(guild_claude::default_home)
        .ok_or(io::Error::other("no Claude Code folder"))?;
    let mut feed = Feed::live(home, app.since());
    let mut events = Vec::new();
    loop {
        std::thread::sleep(std::time::Duration::from_millis(20));
        let mut ready = false;
        for message in feed.take(now) {
            match message {
                Message::Events(list) => events.extend(list),
                Message::Backlog(n) => ready = n == 0,
                Message::Replay(..) | Message::Said(..) => {}
                Message::Lost => return Err(io::Error::other("reading stopped")),
            }
        }
        if ready {
            break;
        }
    }
    app.begin(&events);
    let mut show = Show {
        app,
        demo: None,
        now: now as f64,
    };
    show.run(1.0);
    Ok(show)
}

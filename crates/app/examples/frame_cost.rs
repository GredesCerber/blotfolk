//! Measures how long a frame takes: `frame_cost [office|dnd]`. Prints times only.

use std::time::{Duration, Instant};

use agent_guild::app::{App, Mode};
use agent_guild::demo::{Demo, PICTURE_TIME};
use guild_gfx::Canvas;
use guild_kit::Lang;

fn main() {
    let world = usize::from(std::env::args().nth(1).as_deref() == Some("dnd"));
    let mut app = App::new(Mode::Demo, world, Lang::Ru, PICTURE_TIME, 0);
    let mut demo = Demo::new(PICTURE_TIME, Lang::Ru);
    app.begin(&demo.past());
    let mut canvas = Canvas::new(640, 360);
    let started = Instant::now();
    app.render(&mut canvas);
    println!("first frame {:?}", started.elapsed());
    let (mut update, mut render, mut worst) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
    let frames = 30 * 120;
    for n in 1..=frames {
        let now = PICTURE_TIME + n * 1000 / 30;
        let events = demo.poll(now);
        let t = Instant::now();
        app.update(now, 1.0 / 30.0, &events);
        update += t.elapsed();
        let t = Instant::now();
        app.render(&mut canvas);
        render += t.elapsed();
        worst = worst.max(t.elapsed());
    }
    let n = frames as u32;
    println!(
        "update {:?}, render {:?}, worst render {:?}",
        update / n,
        render / n,
        worst
    );
}

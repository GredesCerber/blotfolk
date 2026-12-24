//! The night around the guild hall in windows of several sizes: `look_around <folder>`.

use std::path::Path;
use std::time::Instant;

use guild_core::layout::{HEIGHT, WIDTH};
use guild_dnd::Dnd;
use guild_gfx::Canvas;
use guild_gfx::canvas::Rect;
use guild_gfx::export::save_png;
use guild_kit::preview::{Crowd, scene, stage};
use guild_kit::{PANELS, World};

static WORLD: Dnd = Dnd;

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or(".".into());
    let out = |name: &str| Path::new(&folder).join(name);
    let house = scene(&WORLD, stage(Crowd::Normal), 0.4);
    let (left, top, bottom) = PANELS;
    for (w, h) in [(640, 360), (768, 404), (854, 360), (960, 540), (1280, 720)] {
        // Where the app puts the scene: panels at the left, top and bottom.
        let free = Rect::new(left, top, w - left, h - top - bottom);
        let at = Rect::new(
            free.x + (free.w - WIDTH) / 2,
            free.y + (free.h - HEIGHT) / 2,
            WIDTH,
            HEIGHT,
        );
        let mut c = Canvas::new(w, h);
        let start = Instant::now();
        WORLD.paint_around(&mut c, at);
        println!("around {w}x{h}: {:?}", start.elapsed());
        c.blit(&house, at.x, at.y);
        let seen = c.crop(free);
        save_png(&seen.scaled(2), &out(&format!("around-{w}.png")))?;
        if w == 960 {
            // Close-ups: both sides, what is above and what is below.
            let (x, y) = (at.x - free.x, at.y - free.y);
            for (name, r) in [
                ("left", Rect::new(0, y + 90, x + 10, 230)),
                ("right", Rect::new(x + WIDTH - 10, y + 90, x + 10, 230)),
                ("above-left", Rect::new(0, 0, 400, y + 100)),
                ("above-right", Rect::new(410, 0, 400, y + 100)),
                ("below-left", Rect::new(0, y + 270, 400, free.h - y - 270)),
                (
                    "below-right",
                    Rect::new(410, y + 270, 400, free.h - y - 270),
                ),
            ] {
                save_png(&seen.crop(r).scaled(4), &out(&format!("around-{name}.png")))?;
            }
        }
    }
    life(&folder)
}

/// The rooms at several moments, one under another, and how many pixels change.
fn life(folder: &str) -> std::io::Result<()> {
    let rooms = [
        ("council", Rect::new(0, 106, 206, 92)),
        ("desks", Rect::new(272, 144, 208, 56)),
        ("forge", Rect::new(272, 200, 208, 92)),
        ("stairs", Rect::new(200, 106, 80, 92)),
    ];
    for (crowd, name) in [(Crowd::Empty, "empty"), (Crowd::Normal, "busy")] {
        let moments = [0.4, 1.9, 4.6, 5.1, 6.7];
        let frames = moments.map(|t| scene(&WORLD, stage(crowd), t));
        for (room, r) in rooms {
            let mut strip = Canvas::new(r.w, r.h * moments.len() as i32);
            for (n, frame) in frames.iter().enumerate() {
                strip.blit(&frame.crop(r), 0, r.h * n as i32);
            }
            let path = Path::new(folder).join(format!("life-{name}-{room}.png"));
            save_png(&strip.scaled(3), &path)?;
        }
        let steps = 48;
        let mut changed = 0;
        let mut last = scene(&WORLD, stage(crowd), 3.0);
        for n in 1..=steps {
            let next = scene(&WORLD, stage(crowd), 3.0 + n as f32 / 24.0);
            let pairs = last.pixels().iter().zip(next.pixels());
            changed += pairs.filter(|(a, b)| a != b).count();
            last = next;
        }
        println!("{name}: {} pixels change per frame", changed / steps);
    }
    Ok(())
}

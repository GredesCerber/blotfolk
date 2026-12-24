//! How long the moving layers take, without the rest of a frame. Prints times only.

use std::time::Instant;

use guild_dnd::Dnd;
use guild_kit::World;
use guild_kit::preview::{Crowd, scene, stage};

static WORLD: Dnd = Dnd;

fn main() {
    const FRAMES: u32 = 400;
    for crowd in [Crowd::Empty, Crowd::Normal, Crowd::Full] {
        let mut now = stage(crowd);
        now.tick(0.4);
        let mut c = scene(&WORLD, stage(crowd), 0.4);
        // The best of several rounds: other programs only make it slower.
        let best = (0..12)
            .map(|_| {
                let start = Instant::now();
                for k in 0..FRAMES {
                    WORLD.paint_live(&mut c, &now, k as f32 * 0.1);
                    WORLD.paint_air(&mut c, &now, k as f32 * 0.1);
                }
                start.elapsed() / FRAMES
            })
            .min();
        println!("{crowd:?}: {:?}", best.unwrap_or_default());
    }
}

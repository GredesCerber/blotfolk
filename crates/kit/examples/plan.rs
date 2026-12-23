//! Draws the shared floor plan with all spots, as a guide for artists: `plan <file.png>`.

use std::path::Path;

use guild_core::layout::*;
use guild_gfx::canvas::{Rect, rgb};
use guild_gfx::{Canvas, export};

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("plan.png".into());
    let mut c = Canvas::new(WIDTH, HEIGHT);
    c.clear(rgb(0x2A2438));
    for floor in FLOORS {
        for (a, b) in [LEFT_ROOM, RIGHT_ROOM] {
            let r = Rect::new(a, floor - STOREY + SLAB, b - a + 1, STOREY - SLAB);
            c.fill(r, rgb(0x4A4460));
        }
        c.rect(0, floor, WIDTH, SLAB, rgb(0x8A7F9C));
    }
    for (n, (bottom, top)) in STAIRS.iter().enumerate() {
        c.line(*bottom, FLOORS[n], *top, FLOORS[n + 1], rgb(0xF5B942));
    }
    for place in Place::ALL {
        for s in spots(place) {
            let y = FLOORS[s.floor];
            let color = if s.behind { 0x9C6FE4 } else { 0x62BD5B };
            c.rect(s.x - 7, y - 16, 14, 16, rgb(color));
            let nose = if s.left { s.x - 9 } else { s.x + 7 };
            c.rect(nose, y - 11, 2, 2, rgb(0xFFFFFF));
        }
    }
    c.rect(MONSTER_X - 16, FLOORS[0] - 34, 32, 34, rgb(0xE5484D));
    export::save_png(&c.scaled(3), Path::new(&path))
}

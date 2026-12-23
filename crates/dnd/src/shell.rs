//! The building itself: roof edge, outer walls, the slabs between the floors, the ground.

use guild_core::layout::{FLOORS, HEIGHT, STAIRWELL, WIDTH};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, alpha, mix, shade};

use crate::around::{backdrop, soil, turf};
use crate::colors::*;
use crate::paint::{hash, light_up, masonry, pick};

/// Height of the roof edge.
pub const ROOF: i32 = 14;

pub fn paint(c: &mut Canvas) {
    roof(c);
    walls(c);
    for y in &FLOORS[1..] {
        slab(c, *y);
    }
    ground(c);
}

fn roof(c: &mut Canvas) {
    for y in 0..ROOF {
        for x in 0..WIDTH {
            c.set(x, y, backdrop(x, y));
        }
    }
    let t = &STONE_COLD;
    // Battlements with a walk behind them.
    let mut x = -4;
    while x < WIDTH {
        c.rect(x, 1, 11, 8, t.base);
        c.hline(x, 1, 11, t.light);
        c.hline(x, 2, 11, mix(t.base, t.light, 90));
        c.vline(x, 1, 8, t.light);
        c.vline(x + 10, 1, 8, t.dark);
        c.rect(x + 4, 4, 3, 3, mix(t.base, t.dark, 180));
        x += 18;
    }
    c.rect(0, 8, WIDTH, 6, t.base);
    c.hline(0, 8, WIDTH, t.light);
    c.hline(0, 11, WIDTH, mix(t.base, t.dark, 150));
    c.hline(0, 13, WIDTH, t.dark);
    for i in 0..WIDTH / 16 + 1 {
        c.vline(i * 16 + pick(i, 1, 6), 9, 2, mix(t.base, t.dark, 150));
        c.vline(i * 16 + 7 + pick(i, 2, 6), 12, 1, t.dark);
    }
    // The feet of the towers that may rise above the scene.
    for (x, w) in [(206, 68), (396, 58)] {
        masonry(c, Rect::new(x, 0, w, ROOF), t, (13, 7), x);
        // The same light and shade as on the round towers above.
        let part = w / 5;
        c.rect(x, 0, 1, ROOF, t.light);
        c.rect(x + 1, 0, part - 1, ROOF, alpha(t.light, 60));
        c.rect(x + w - 2 * part, 0, part, ROOF, alpha(t.dark, 110));
        c.rect(x + w - part, 0, part, ROOF, alpha(shade(t.dark, 90), 170));
        // A coping: with nothing above it this is a bastion, whole in itself.
        c.hline(x, 0, w, t.light);
        c.hline(x, 1, w, mix(t.base, t.light, 110));
        c.hline(x, 2, w, t.dark);
        c.hline(x - 1, ROOF - 2, w + 2, t.light);
        c.hline(x - 1, ROOF - 1, w + 2, t.dark);
    }
    // One tooth is a little broader and higher: a chimney may stand on it.
    c.rect(85, 0, 13, 8, t.base);
    c.hline(85, 0, 13, t.light);
    c.vline(85, 0, 8, t.light);
    c.vline(97, 0, 8, t.dark);
    // The night sky must stay as it is: only the stone is dimmed.
    for y in 0..ROOF {
        for x in 0..WIDTH {
            let seen = c.get(x, y);
            if seen != backdrop(x, y) {
                c.set(x, y, crate::paint::times(seen, [0.54, 0.54, 0.78]));
            }
        }
    }
}

fn walls(c: &mut Canvas) {
    let bottom = FLOORS[0] + 4;
    for x in [0, WIDTH - 8] {
        let r = Rect::new(x, ROOF, 8, bottom - ROOF);
        c.fill(r, STONE_COLD.base);
        let mut y = ROOF;
        let mut n = 0;
        while y < bottom {
            let h = 9 + pick(n, x, 4);
            let tone = match hash(n, x + 4) % 4 {
                0 => mix(STONE_COLD.base, STONE_COLD.light, 90),
                1 => mix(STONE_COLD.base, STONE_COLD.dark, 90),
                _ => STONE_COLD.base,
            };
            c.rect(x, y, 8, h, tone);
            c.hline(x, y, 8, STONE_COLD.light);
            c.hline(x, y + h - 1, 8, STONE_COLD.dark);
            y += h;
            n += 1;
        }
        c.vline(x, ROOF, bottom - ROOF, STONE_COLD.light);
        c.vline(x + 7, ROOF, bottom - ROOF, STONE_COLD.dark);
        light_up(c, r, [0.52, 0.52, 0.76], &[]);
    }
}

/// The cut edge of a floor: a stone course with the ends of the beams.
fn slab(c: &mut Canvas, y: i32) {
    let r = Rect::new(0, y + 3, WIDTH, 5);
    c.fill(r, STONE.base);
    for i in 0..WIDTH / 20 + 1 {
        let x = i * 20;
        if (x + 14 > STAIRWELL.0) && x < STAIRWELL.1 {
            continue;
        }
        // The end of a beam between two stones.
        c.rect(x + 2, y + 3, 6, 5, WOOD.base);
        c.hline(x + 2, y + 4, 6, WOOD.light);
        c.rect(x + 4, y + 5, 2, 2, WOOD.dark);
        c.vline(x + 1, y + 3, 5, STONE.dark);
        c.vline(x + 8, y + 3, 5, STONE.dark);
        c.hline(x + 10, y + 4, 10, STONE.light);
    }
    c.hline(0, y + 3, WIDTH, shade(STONE.dark, 90));
    c.hline(0, y + 7, WIDTH, shade(STONE.dark, 120));
    light_up(c, r, [0.60, 0.55, 0.72], &[]);
}

fn ground(c: &mut Canvas) {
    let y = FLOORS[0];
    for py in y + 3..HEIGHT {
        for x in 0..WIDTH {
            c.set(x, py, soil(x, py));
        }
    }
    // The foundation.
    for i in 0..WIDTH / 22 + 1 {
        let x = i * 22 + pick(i, 4, 5);
        let tone = if hash(i, 6).is_multiple_of(3) {
            STONE.dark
        } else {
            mix(STONE.dark, STONE.base, 120)
        };
        c.rect(x, y + 3, 20, 5, shade(tone, 90));
        c.hline(x, y + 3, 20, shade(STONE.base, 80));
        c.set(x, y + 7, EARTH.light);
        c.set(x + 19, y + 7, EARTH.light);
    }
    turf(c, 0, 8, y + 1, 1);
    turf(c, WIDTH - 8, WIDTH, y + 1, 1);
    for (x, long) in [(34, 4), (118, 3), (199, 4), (287, 3), (356, 4), (441, 3)] {
        for k in 0..long {
            c.set(
                x + pick(k, x, 3),
                y + 8 + k,
                mix(EARTH.dark, WOOD.dark, 150),
            );
        }
    }
}

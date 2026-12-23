//! What lies under the guild hall: seen only when the window is taller than the scene.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, shade};

use crate::around::Sight;
use crate::colors::*;
use crate::furniture::{Burn, burn, chest};
use crate::paint::{halo, outlined, pick};

type Find = fn(&mut Canvas, i32, i32);

pub fn paint(c: &mut Canvas, see: &Sight, ox: i32, oy: i32) {
    let finds: [(Find, Rect); 7] = [
        (hoard, Rect::new(82, 308, 78, 36)),
        (crystals, Rect::new(372, 310, 64, 34)),
        (bones, Rect::new(-82, 316, 80, 26)),
        (old_sword, Rect::new(500, 318, 47, 12)),
        (lake, Rect::new(214, 346, 104, 40)),
        (crystals, Rect::new(562, 348, 64, 34)),
        (crystals, Rect::new(-158, 350, 64, 34)),
    ];
    for (find, r) in finds {
        let (x, y) = (ox + r.x, oy + r.y);
        if see.fits(Rect::new(x - 1, y - 2, r.w + 2, r.h + 2)) {
            find(c, x, y);
        }
    }
}

/// Roof and floor of a hollow at column `i`.
fn span(r: Rect, seed: i32, i: i32) -> (i32, i32) {
    let mid = (2 * i + 1 - r.w).abs() * 100 / r.w;
    let round = r.h * (mid * mid / 100) / 130;
    let top = r.y + round + pick(i / 3, seed, 4);
    (
        top,
        r.bottom() - pick(i / 7, seed + 1, 2) - i32::from(mid > 90) * 2,
    )
}

/// A hollow in the earth with a jagged roof and a flat floor.
fn hollow(c: &mut Canvas, r: Rect, seed: i32) {
    let (dark, rim) = (shade(EARTH.dark, 150), mix(EARTH.base, EARTH.light, 120));
    for i in 0..r.w {
        let (top, floor) = span(r, seed, i);
        if floor <= top {
            continue;
        }
        c.vline(r.x + i, top, floor - top, dark);
        c.vline(r.x + i, top - 2, 2, mix(EARTH.dark, EARTH.base, 120));
        c.vline(r.x + i, floor, 2, rim);
        if pick(i, seed + 2, 9) == 0 && (r.w / 6..r.w * 5 / 6).contains(&i) {
            // A stone tooth.
            let long = 3 + pick(i, 4, 5);
            c.vline(r.x + i, top, long, STONE.dark);
            c.vline(r.x + i + 1, top, long - 2, shade(STONE.dark, 110));
        }
    }
}

fn hoard(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y, 78, 34), 3);
    chest(c, x + 34, y + 32, true);
    for (dx, w) in [(18, 13), (54, 10)] {
        for i in 0..4 {
            c.hline(
                x + dx + i,
                y + 32 - i,
                w - 2 * i,
                if i % 2 == 0 { BRASS.base } else { BRASS.light },
            );
        }
    }
    for (dx, dy) in [(16, 31), (32, 31), (66, 31), (25, 27)] {
        c.rect(x + dx, y + dy, 2, 1, BRASS.light);
    }
    // Somebody left a candle.
    c.rect(x + 11, y + 26, 3, 6, WAX.base);
    c.vline(x + 13, y + 26, 6, WAX.dark);
    halo(c, (x + 12, y + 22), (30, 24), FIRE, 0.4);
    halo(c, (x + 43, y + 24), (26, 18), BRASS.base, 0.35);
    burn(c, Burn::Candle, (x + 12, y + 25), 0.3);
}

fn crystals(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y, 64, 32), 8);
    halo(c, (x + 30, y + 24), (38, 26), RUNE_DARK, 0.8);
    for (dx, tall, wide, lean) in [
        (14, 9, 3, -1),
        (20, 16, 5, 0),
        (28, 21, 6, 1),
        (36, 13, 4, 1),
        (43, 8, 3, 1),
    ] {
        for i in 0..tall {
            let w = if i < 3 { 1 + i * wide / 3 } else { wide };
            let px = x + dx + lean * (tall - i) / 5 + (wide - w) / 2;
            let py = y + 31 - tall + i;
            c.hline(px, py, w, RUNE);
            c.set(px, py, RUNE_WHITE);
            if w > 2 {
                c.hline(px + w - w / 2, py, w / 2, RUNE_DARK);
            }
        }
    }
}

/// Still water that nobody has crossed.
fn lake(c: &mut Canvas, x: i32, y: i32) {
    let r = Rect::new(x, y, 104, 38);
    hollow(c, r, 15);
    for i in 0..r.w {
        let (top, floor) = span(r, 15, i);
        // The shore is shallow.
        let shore = i.min(r.w - 1 - i);
        let floor = floor - (12 - shore).max(0) * 3 / 4;
        for py in (y + 28).max(top)..floor {
            let deep = (py - y - 28) as u8;
            let color = if deep == 0 {
                NAVY.light
            } else {
                mix(NAVY.base, NAVY.dark, 60 + deep * 18)
            };
            c.set(x + i, py, color);
        }
    }
    for (dx, dy, w) in [(22, 31, 9), (48, 33, 13), (70, 31, 7), (34, 35, 8)] {
        c.hline(x + dx, y + dy, w, NAVY.light);
    }
    // Something looks out of it.
    for i in 0..3 {
        let dx = 40 + i * 9;
        c.rect(x + dx, y + 25 + i % 2, 6, 5 - i % 2, MOSS.dark);
        c.hline(x + dx + 1, y + 24 + i % 2, 4, MOSS.base);
    }
    c.rect(x + 30, y + 19, 5, 10, MOSS.dark);
    c.rect(x + 25, y + 18, 9, 5, MOSS.base);
    c.hline(x + 26, y + 17, 6, MOSS.light);
    c.set(x + 27, y + 19, FIRE_YELLOW);
}

/// Somebody's good blade, lost long ago.
fn old_sword(c: &mut Canvas, x: i32, y: i32) {
    outlined(c, Rect::new(x, y, 46, 11), |c| {
        for i in 0..32 {
            let top = 4 + i / 12;
            c.vline(
                13 + i,
                top,
                if i > 28 { 1 } else { 3 },
                mix(STEEL.dark, EARTH.base, 60),
            );
            c.set(13 + i, top, mix(STEEL.base, EARTH.base, 60));
        }
        c.rect(3, 3, 9, 3, WOOD.dark);
        c.hline(3, 3, 9, WOOD.base);
        c.rect(0, 2, 3, 4, BRASS.base);
        c.rect(11, 0, 3, 10, BRASS.base);
        c.vline(11, 0, 9, BRASS.light);
    });
}

/// An old skeleton of something very long.
fn bones(c: &mut Canvas, x: i32, y: i32) {
    let bone: Color = mix(BONE.dark, EARTH.base, 90);
    let lit = mix(BONE.base, EARTH.base, 60);
    for i in 0..11 {
        let px = x + 20 + i * 5;
        let bend = [3, 2, 1, 0, 0, 0, 1, 2, 3, 5, 7][i as usize];
        c.rect(px, y + 8 + bend, 4, 3, bone);
        c.hline(px, y + 8 + bend, 3, lit);
        if (1..8).contains(&i) {
            let long = 11 - (i - 4).abs() * 2;
            for k in 0..long {
                c.set(px + 1 + k * k / 26, y + 11 + bend + k, bone);
            }
        }
    }
    outlined(c, Rect::new(x, y + 6, 20, 12), |c| {
        c.soft_rect(Rect::new(7, 0, 12, 9), lit);
        c.soft_rect(Rect::new(0, 3, 12, 5), lit);
        c.hline(1, 10, 13, bone);
        c.rect(10, 2, 3, 3, shade(EARTH.dark, 120));
        for i in 0..4 {
            c.set(2 + i * 3, 8, lit);
        }
        c.hline(8, 8, 10, bone);
    });
}

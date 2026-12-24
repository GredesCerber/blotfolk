//! The stairwell: two flights with a runner, a tapestry, a suit of armour.

use guild_core::layout::{FLOORS, STAIRS, STAIRWELL, STOREY};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, shade};

use crate::colors::*;
use crate::furniture::*;
use crate::paint::*;

/// Steps of one flight: each is four pixels wide.
const STEPS: i32 = 14;
const X0: i32 = STAIRWELL.0;
const X1: i32 = STAIRWELL.1 + 1;

pub const FLAMES: [(Burn, i32, i32); 4] = [
    (Burn::Torch, 215, 52),
    (Burn::Torch, 265, 52),
    (Burn::Torch, 262, 132),
    (Burn::Torch, 215, 230),
];

pub fn back(c: &mut Canvas) {
    for (n, y) in FLOORS.into_iter().enumerate() {
        let top = y - 86;
        let r = Rect::new(X0, top, X1 - X0, 89);
        masonry(c, r, &STONE, (17, 9), 70 + n as i32);
        c.rect(X0, y - 18, X1 - X0, 15, mix(STONE.base, STONE.dark, 120));
        c.hline(X0, y - 18, X1 - X0, STONE.light);
        flags(c, (X0, X1), y, &STONE);
        vault(
            c,
            Rect::new(X0 + 8, top, X1 - X0 - 16, 50),
            false,
            &STONE_WARM,
        );
        // Their feet and heads are two pixels wider on both sides.
        for x in [X0 + 2, X1 - 8] {
            pillar(c, Rect::new(x, top, 6, 83), &STONE_WARM);
        }
    }
    tapestry(c);
    armour(c, 217, FLOORS[1] - 2);
    portrait(c, 243, 115);
    chest(c, 251, FLOORS[0] - 1, false);
    arms(c, 233, 219, &WINE);
    for (_, x, y) in FLAMES {
        torch(c, x, y);
    }
    for y in FLOORS {
        let top = y - 86;
        let lights: Vec<Light> = FLAMES
            .iter()
            .filter(|(_, _, y)| (top..top + 89).contains(y))
            .map(|(_, x, y)| lamp(*x, *y - 4, 62, 66, TORCH))
            .collect();
        light_up(
            c,
            Rect::new(X0, top, X1 - X0, 89),
            [0.48, 0.44, 0.60],
            &lights,
        );
    }
    for (_, x, y) in FLAMES {
        halo(c, (x, y - 4), (32, 32), FIRE, 0.42);
    }
}

/// The big cloth on the top landing.
fn tapestry(c: &mut Canvas) {
    let r = Rect::new(223, 26, 34, 52);
    c.rect(r.x - 4, r.y - 3, r.w + 8, 2, WOOD.light);
    c.hline(r.x - 4, r.y - 1, r.w + 8, WOOD.dark);
    for x in [r.x - 5, r.right() + 3] {
        c.rect(x, r.y - 4, 2, 4, BRASS.light);
    }
    c.fill(r, WINE.base);
    for i in 0..r.w {
        let tone = match i % 8 {
            0 | 1 => mix(WINE.base, WINE.light, 90),
            5 | 6 => mix(WINE.base, WINE.dark, 130),
            _ => WINE.base,
        };
        c.vline(r.x + i, r.y, r.h, tone);
        if i % 3 != 2 {
            c.vline(r.x + i, r.bottom(), 3, BRASS.base);
        }
    }
    c.frame(r.inset(2), BRASS.base);
    c.frame(r.inset(4), shade(WINE.dark, 60));
    // The guild's sign, large.
    let gold = [('g', BRASS.light), ('d', BRASS.base), ('k', WINE.dark)];
    let art = [
        ".....ggg.....",
        "....gg.gg....",
        "....gg..g....",
        "....ggg......",
        "....gggg.....",
        "...ggggggg...",
        "..gggggggggd.",
        ".gggggggggggd",
        ".gggkkggkkggd",
        "ggggkkggkkgdd",
        "ggggkkggkkgdd",
        "gggggggggggdd",
        "ggggggggggddd",
        ".gggggggggdd.",
        "..ggggggddd..",
        "....ddddd....",
    ];
    c.sprite(&art, &gold, r.x + 11, r.y + 8, false);
    // Crossed quill and sword below it.
    let (x, y) = (r.x + 17, r.y + 36);
    c.line(x - 8, y - 6, x + 6, y + 6, STEEL.light);
    c.line(x - 7, y - 6, x + 7, y + 6, STEEL.base);
    c.line(x + 8, y - 6, x - 6, y + 6, PAPER.light);
    c.line(x + 9, y - 6, x - 5, y + 6, PAPER.base);
    c.line(x + 3, y + 6, x + 7, y + 2, BRASS.light);
}

/// The hero of the month.
fn portrait(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x + 1, y + 15, 13, 1, shade(STONE.dark, 90));
    block(c, Rect::new(x, y, 13, 15), &BRASS);
    c.rect(x + 2, y + 2, 9, 11, PLUM.dark);
    sign(c, x + 6, y + 3, MOSS.light);
    c.hline(x + 4, y + 12, 5, MOSS.base);
}

/// A suit of armour nobody has seen moving.
fn armour(c: &mut Canvas, x: i32, y: i32) {
    outlined(c, Rect::new(x - 8, y - 36, 18, 36), |c| {
        // Halberd.
        c.rect(15, 2, 1, 32, WOOD.light);
        c.rect(14, 1, 3, 2, STEEL.light);
        c.rect(12, 4, 3, 5, STEEL.base);
        c.vline(12, 5, 3, STEEL.light);
        c.rect(15, 0, 1, 3, STEEL.light);
        // Helmet with a plume.
        c.rect(3, 0, 6, 2, WINE.light);
        c.rect(2, 1, 2, 4, WINE.base);
        c.rect(4, 2, 7, 8, STEEL.base);
        c.vline(4, 3, 6, STEEL.light);
        c.hline(5, 2, 5, STEEL.light);
        c.rect(5, 5, 6, 1, IRON.dark);
        c.set(7, 7, IRON.dark);
        c.set(9, 7, IRON.dark);
        // Body.
        c.rect(2, 11, 11, 10, STEEL.base);
        c.vline(2, 11, 9, STEEL.light);
        c.hline(3, 11, 9, STEEL.light);
        c.rect(11, 12, 2, 9, STEEL.dark);
        c.vline(7, 12, 8, STEEL.light);
        c.rect(0, 11, 3, 4, STEEL.light);
        c.rect(12, 11, 3, 4, STEEL.base);
        c.rect(1, 15, 2, 6, STEEL.dark);
        c.rect(13, 15, 2, 5, STEEL.dark);
        c.rect(2, 20, 11, 3, WINE.base);
        c.hline(2, 20, 11, BRASS.base);
        // Legs on a pedestal.
        for x in [3, 8] {
            c.rect(x, 23, 4, 9, STEEL.base);
            c.vline(x, 23, 9, STEEL.light);
            c.rect(x, 26, 4, 1, IRON.base);
        }
        c.rect(1, 32, 13, 4, STONE.base);
        c.hline(1, 32, 13, STONE.light);
    });
}

/// Now and then two eyes shine in the helmet and look at whoever goes by.
pub fn live(c: &mut Canvas, time: f32) {
    let t = step(time, 4.0) % 76;
    if !(20..32).contains(&t) || t == 25 {
        return;
    }
    let look = i32::from(t > 25);
    for x in [215, 217] {
        c.set(x + look, FLOORS[1] - 31, RUNE);
    }
}

/// Both flights, painted over the slabs.
pub fn flights(c: &mut Canvas) {
    for (n, (from, to)) in STAIRS.into_iter().enumerate() {
        flight(c, from, to, FLOORS[n]);
    }
}

fn flight(c: &mut Canvas, from: i32, to: i32, floor: i32) {
    let dir = (to - from).signum();
    let mut part = Canvas::new(480, 300);
    // The mass under the steps: open below, with an arch.
    for i in 0..STEPS {
        let x = from + dir * 4 * i;
        let y = floor - STOREY * i / STEPS;
        let side = if dir > 0 { x + 6 } else { x - 9 };
        let depth = 15.min(floor - 3 - y).max(0);
        part.rect(side, y, 4, depth, STONE.dark);
        part.rect(side, y + depth, 4, 1, shade(STONE.dark, 110));
    }
    for i in (0..=STEPS).rev() {
        let x = from + dir * 4 * i;
        let y = floor - STOREY * i / STEPS;
        let below = floor - STOREY * (i - 1) / STEPS;
        let tall = if i == 0 { 3 } else { below - y };
        let (left, wide) = (x - 9, 18);
        // Riser, then the tread on top of it.
        part.rect(left, y, wide, tall, STONE.dark);
        part.rect(left, y, wide, 3, STONE.light);
        part.hline(left, y + 2, wide, STONE.base);
        part.hline(left, y + 3, wide, shade(STONE.dark, 100));
        carpet(&mut part, x - 5, y, tall);
        part.vline(left, y, tall, mix(STONE.light, STONE.base, 100));
        part.vline(left + wide - 1, y + 1, tall - 1, shade(STONE.dark, 60));
    }
    crate::paint::outline(&mut part);
    let top = floor - STOREY;
    light_up(
        &mut part,
        Rect::new(X0, top - 4, X1 - X0, STOREY + 8),
        [0.62, 0.56, 0.72],
        &if dir > 0 {
            [lamp(215, 226, 74, 74, TORCH)]
        } else {
            [lamp(262, 128, 74, 74, TORCH)]
        },
    );
    c.blit_part(
        &part,
        Rect::new(X0, top - 2, X1 - X0, STOREY + 6),
        X0,
        top - 2,
        false,
    );
}

fn carpet(c: &mut Canvas, x: i32, y: i32, tall: i32) {
    let edge: Color = BRASS.base;
    c.rect(x, y, 10, tall, WINE.dark);
    c.rect(x, y, 10, 3, WINE.base);
    c.hline(x, y, 10, WINE.light);
    c.vline(x, y, tall, edge);
    c.vline(x + 9, y, tall, BRASS.dark);
}

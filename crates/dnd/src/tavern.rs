//! Ground floor, left: the tavern. The door, a big fireplace, kegs and a sleeping fox.

use guild_core::layout::DOOR_X;
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade};

use crate::colors::*;
use crate::furniture::*;
use crate::library::night_glass;
use crate::paint::*;

const F: i32 = 288;
const AREA: Rect = Rect::new(8, 202, 194, 89);
const DOOR: Rect = Rect::new(DOOR_X - 10, 245, 21, 39);
const WINDOW: Rect = Rect::new(42, 224, 19, 24);
/// Middle of the fireplace.
const HEARTH_X: i32 = 93;

pub const FLAMES: [(Burn, i32, i32); 5] = [
    (Burn::Candle, 70, 266),
    (Burn::Candle, 116, 266),
    (Burn::Candle, 162, 266),
    (Burn::Candle, 74, 236),
    (Burn::Candle, 138, 226),
];

pub fn back(c: &mut Canvas) {
    c.fill(AREA, PLASTER.base);
    plaster(c);
    panels(c, Rect::new(8, 260, 194, 25), 15, &TIMBER);
    frames(c);
    planks(c, (8, 202), F, &WOOD);
    fireplace(c);
    bar(c);
    door(c);
    window_frame(c, WINDOW, false, &tones_of(TIMBER.light));
    rug(c, (10, 34), F, &MOSS);
    for x in [70, 116, 162] {
        barrel(c, x, F - 1);
        candle(c, x, F - 17, 5);
        mugs(c, x);
    }
    light_up(
        c,
        AREA,
        [0.50, 0.40, 0.48],
        &[
            lamp(HEARTH_X, 270, 92, 72, HEARTH),
            lamp(32, 238, 48, 58, TORCH),
            lamp(138, 226, 52, 46, CANDLE),
            lamp(162, 262, 46, 40, CANDLE),
        ],
    );
    night_glass(c, WINDOW, false);
    lantern(c, 36, 209, 230);
    halo(c, (36, 230), (26, 26), FIRE, 0.42);
    embers(c);
    for (_, x, y) in FLAMES {
        halo(c, (x, y - 2), (16, 16), FIRE, 0.36);
    }
}

/// Patches where the plaster fell off and shows bricks.
fn plaster(c: &mut Canvas) {
    let dim = mix(PLASTER.base, PLASTER.dark, 90);
    let lit = mix(PLASTER.base, PLASTER.light, 80);
    for (x, y, w, h) in [(118, 214, 30, 9), (14, 226, 18, 7), (176, 240, 20, 8)] {
        c.soft_rect(Rect::new(x, y, w, h), dim);
    }
    for (x, y, w, h) in [(122, 240, 20, 6), (44, 212, 24, 6)] {
        c.soft_rect(Rect::new(x, y, w, h), lit);
    }
    for (x, y, rows) in [(12, 214, 3), (120, 246, 3)] {
        for row in 0..rows {
            for k in 0..3 - row % 2 {
                let bx = x + k * 8 + row % 2 * 4;
                c.rect(bx, y + row * 4, 7, 3, BRICK.base);
                c.hline(bx, y + row * 4, 7, BRICK.light);
            }
        }
    }
}

/// Timber framing.
fn frames(c: &mut Canvas) {
    for x in [8, 64, 118, 196] {
        c.rect(x, 206, 6, 78, TIMBER.base);
        c.vline(x, 206, 78, TIMBER.light);
        c.vline(x + 5, 206, 78, TIMBER.dark);
    }
    for (x0, x1, dir) in [(14, 24, 1), (124, 134, 1), (195, 185, -1)] {
        for i in 0..i32::abs(x1 - x0) {
            c.vline(x0 + dir * i, 226 - i, 5, TIMBER.base);
            c.set(x0 + dir * i, 226 - i, TIMBER.light);
        }
    }
    beam(c, Rect::new(8, 202, 194, 7), &TIMBER);
    for x in [28, 82, 150, 184] {
        c.rect(x, 203, 6, 7, TIMBER.dark);
        c.rect(x, 203, 5, 6, TIMBER.base);
        c.hline(x, 203, 5, TIMBER.light);
    }
}

fn fireplace(c: &mut Canvas) {
    let x = HEARTH_X;
    // The chimney narrows upwards.
    for y in 202..244 {
        let half = 17 + (y - 202) / 9;
        c.hline(x - half, y, 2 * half + 1, STONE_WARM.base);
        c.set(x - half, y, STONE_WARM.light);
        c.rect(x + half - 1, y, 2, 1, STONE_WARM.dark);
    }
    for (dx, y, w) in [
        (-14, 206, 11),
        (4, 212, 10),
        (-16, 219, 9),
        (8, 226, 11),
        (-18, 232, 12),
        (6, 238, 10),
    ] {
        c.rect(x + dx, y, w, 5, mix(STONE_WARM.base, STONE_WARM.light, 90));
        c.hline(x + dx, y + 5, w, STONE_WARM.dark);
    }
    trophy(c, x, 211);
    masonry(c, Rect::new(x - 25, 248, 51, 37), &STONE_WARM, (11, 6), 14);
    c.vline(x - 25, 248, 37, STONE_WARM.light);
    c.vline(x + 25, 248, 37, STONE_WARM.dark);
    outlined(c, Rect::new(x - 28, 243, 57, 5), |c| {
        c.rect(0, 0, 57, 5, WOOD.base);
        c.hline(0, 0, 57, OAK.light);
        c.hline(0, 1, 57, WOOD.light);
        c.hline(0, 4, 57, WOOD.dark);
    });
    // The opening.
    let hole = Rect::new(x - 17, 251, 35, 34);
    let rim = Rect::new(hole.x - 2, hole.y - 2, hole.w + 4, hole.h + 2);
    for (y, x, w) in arch_low(rim) {
        c.hline(x, y, w, STONE_WARM.light);
    }
    for (y, x, w) in arch_low(hole) {
        c.hline(x, y, w, shade(BRICK.dark, 150));
    }
    // Things on the shelf.
    candle(c, 74, 243, 6);
    c.rect(107, 237, 5, 6, STEEL.base);
    c.vline(107, 237, 6, STEEL.light);
    c.rect(112, 239, 1, 3, STEEL.dark);
    c.rect(114, 238, 4, 5, MOSS.base);
    c.hline(114, 238, 4, MOSS.light);
    c.rect(80, 240, 7, 3, WINE.base);
    c.hline(80, 240, 7, WINE.light);
}

/// A flat arch: only the corners are round.
fn arch_low(r: Rect) -> Vec<(i32, i32, i32)> {
    (0..r.h)
        .map(|i| {
            let cut = [9, 6, 4, 3, 2, 1, 1].get(i as usize).copied().unwrap_or(0);
            (r.y + i, r.x + cut, r.w - 2 * cut)
        })
        .collect()
}

/// The guild's first catch: a huge bug.
fn trophy(c: &mut Canvas, x: i32, y: i32) {
    outlined(c, Rect::new(x - 11, y, 23, 27), |c| {
        c.soft_rect(Rect::new(2, 6, 19, 18), WOOD.base);
        c.hline(3, 6, 17, OAK.light);
        c.vline(2, 7, 16, WOOD.light);
        c.vline(20, 7, 16, WOOD.dark);
        c.soft_rect(Rect::new(6, 23, 11, 4), BRASS.base);
        c.hline(7, 23, 9, BRASS.light);
        c.hline(8, 25, 7, BRASS.dark);
    });
    let art = [
        "g.............g",
        ".g...........g.",
        "..g.........g..",
        "..gg.......gg..",
        "...gg.LLL.gg...",
        "....gLLggggg...",
        "...gLLgggggggd.",
        "..gLgggggggggd.",
        "..gkwkggggkwkd.",
        "..gwkwggggwkwd.",
        "..gkwkggggkwkd.",
        "..ggggggggggdd.",
        "...ggddddddgd..",
        "..hhgggggggdhh.",
        ".hh..ddddd...hh",
        ".h............h",
        ".hh..........hh",
        "..hh........hh.",
    ];
    let colors = [
        ('g', MOSS.base),
        ('L', MOSS.light),
        ('d', MOSS.dark),
        ('k', rgb(0x2A1E30)),
        ('w', BONE.base),
        ('h', BONE.dark),
    ];
    outlined(c, Rect::new(x - 7, y + 3, 15, 18), |c| {
        c.sprite(&art, &colors, 0, 0, false)
    });
}

fn bar(c: &mut Canvas) {
    // Shelf with bottles.
    c.rect(126, 214, 36, 24, shade(TIMBER.dark, 70));
    for (y, seed) in [(226, 1), (237, 2)] {
        c.hline(125, y, 38, OAK.base);
        c.hline(125, y + 1, 38, WOOD.dark);
        for i in 0..7 {
            let x = 128 + i * 5;
            if seed == 1 && i == 2 {
                candle(c, 138, y, 5);
                continue;
            }
            let color =
                [0x5E9A6A, 0xB8743A, 0x7A4F9A, 0xB04A52, 0x4C78A8][pick(i, seed, 5) as usize];
            if pick(i, seed + 4, 3) == 0 {
                c.rect(x, y - 5, 4, 5, STEEL.base);
                c.vline(x, y - 5, 5, STEEL.light);
                c.set(x + 4, y - 3, STEEL.dark);
            } else {
                bottle(c, x, y, rgb(color));
            }
        }
    }
    c.rect(125, 213, 38, 2, OAK.base);
    // Kegs in a rack.
    for (x, y) in [(174, 222), (190, 222), (174, 240), (190, 240)] {
        keg(c, x, y, 7);
    }
    for y in [230, 248] {
        c.rect(165, y, 34, 3, WOOD.base);
        c.hline(165, y, 34, OAK.base);
        c.hline(165, y + 2, 34, WOOD.dark);
    }
    // The counter.
    outlined(c, Rect::new(124, 262, 77, 22), |c| {
        c.rect(0, 0, 77, 4, OAK.base);
        c.hline(0, 0, 77, OAK.light);
        c.hline(0, 3, 77, WOOD.dark);
        c.rect(2, 4, 73, 18, TIMBER.base);
        for i in 0..5 {
            c.rect(4 + i * 14, 7, 12, 12, mix(TIMBER.base, TIMBER.dark, 130));
            c.hline(4 + i * 14, 18, 12, TIMBER.light);
        }
        c.hline(2, 20, 73, BRASS.dark);
    });
}

fn mugs(c: &mut Canvas, x: i32) {
    c.rect(x - 6, F - 20, 3, 4, STEEL.base);
    c.vline(x - 6, F - 20, 4, STEEL.light);
    c.hline(x - 6, F - 21, 3, WAX.light);
}

fn door(c: &mut Canvas) {
    let r = DOOR;
    window_frame(c, r, false, &STONE_WARM);
    c.rect(r.x - 5, r.bottom(), r.w + 10, 4, STONE_WARM.base);
    c.hline(r.x - 5, r.bottom(), r.w + 10, STONE_WARM.light);
    for (y, x, w) in arch(r, false) {
        c.hline(x, y, w, WOOD.base);
    }
    let inside = arch(r, false);
    for (y, x, w) in &inside {
        for px in *x..x + w {
            match (px - r.x) % 5 {
                0 => c.set(px, *y, WOOD.dark),
                1 => c.set(px, *y, WOOD.light),
                _ => {}
            }
        }
    }
    for y in [r.y + 10, r.y + 28] {
        c.rect(r.x, y, 15, 3, IRON.base);
        c.hline(r.x, y, 15, IRON.light);
        for i in 0..3 {
            c.set(r.x + 2 + i * 5, y + 1, STEEL.light);
        }
    }
    c.rect(r.right() - 5, r.y + 19, 3, 4, BRASS.base);
    c.set(r.right() - 5, r.y + 19, BRASS.light);
    // A small barred window.
    c.rect(r.x + 7, r.y + 3, 7, 5, SKY[4]);
    c.vline(r.x + 9, r.y + 3, 5, IRON.dark);
    c.vline(r.x + 11, r.y + 3, 5, IRON.dark);
}

fn embers(c: &mut Canvas) {
    let x = HEARTH_X;
    c.rect(x - 14, 281, 29, 4, shade(WOOD.dark, 90));
    for (dx, w) in [(-12, 14), (1, 11), (-6, 14)] {
        let y = if dx == -6 { 278 } else { 281 };
        c.rect(x + dx, y, w, 3, WOOD.dark);
        c.hline(x + dx, y, w, WOOD.base);
        c.rect(x + dx + w - 1, y, 1, 3, OAK.base);
    }
    for dx in [-13, -4, 3, 11] {
        c.set(x + dx, 283, FIRE);
    }
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    blaze(c, HEARTH_X - 14, 282, 29, 26, step(time, 6.0));
    let moving = stage.actors.iter().any(|a| {
        (a.x - DOOR_X as f32).abs() < 24.0
            && a.y > F as f32 - 4.0
            && (a.act == Act::Walk || a.age < 0.7)
    });
    if moving {
        open_door(c);
    }
    fox(c, time);
}

/// The leaf swings inside: night and a path behind it.
fn open_door(c: &mut Canvas) {
    let r = DOOR;
    for (y, x, w) in arch(r, false) {
        let color = match y - r.y {
            0..12 => SKY[3],
            12..20 => SKY[4],
            20..26 => SKY[5],
            _ => FOREST_FAR,
        };
        c.hline(x, y, w, color);
    }
    for (dx, h) in [(8, 9), (12, 13), (17, 8)] {
        for i in 0..h {
            c.hline(
                r.x + dx - i / 4,
                r.bottom() - 6 - h + i,
                1 + i / 4 * 2,
                FOREST,
            );
        }
    }
    c.rect(r.x + 5, r.bottom() - 6, r.w - 5, 6, GRASS.dark);
    c.rect(
        r.x + 8,
        r.bottom() - 4,
        9,
        4,
        mix(EARTH.light, STONE.base, 90),
    );
    c.set(r.x + 15, r.y + 7, STAR);
    c.set(r.x + 10, r.y + 4, STAR);
    // The leaf seen from its edge.
    c.rect(r.x, r.y + 6, 5, r.h - 6, WOOD.dark);
    c.rect(r.x + 1, r.y + 4, 3, r.h - 4, WOOD.base);
    c.vline(r.x + 1, r.y + 4, r.h - 4, OAK.base);
    c.rect(r.x + 1, r.y + 10, 4, 3, IRON.base);
    c.rect(r.x + 1, r.y + 28, 4, 3, IRON.base);
}

const FOX: [&str; 10] = [
    "...............ee...",
    "..............eyye..",
    "..R........rr.erYe..",
    ".RRR...rrrrrrrrrre..",
    "rrRrrrrrRRRRRrrrrrr.",
    "rkkrrrrRRRRRRRrrrrrr",
    "krrrrrRRRRRRrrrddrrr",
    "wwwrrrrrrrrrrddwwrrd",
    ".wwwddddddddwwwwrdd.",
    "..ww.ddddddwwwddd...",
];

/// Where the fox sleeps: on the window sill, over the heads.
const FOX_AT: (i32, i32) = (42, 247);

/// Curled up at the window: a fox with a glowing tail. It breathes.
fn fox(c: &mut Canvas, time: f32) {
    let breath = [0, 0, 1, 1][(step(time, 1.5) % 4) as usize];
    let colors = [
        ('r', rgb(0xC9653A)),
        ('R', rgb(0xEA9455)),
        ('d', rgb(0x8E3F38)),
        ('w', rgb(0xF6E2C4)),
        ('k', rgb(0x3A2030)),
        ('e', FIRE),
        ('y', FIRE_YELLOW),
        ('Y', FIRE_WHITE),
    ];
    let (x, y) = FOX_AT;
    let glow = [36, 50][(step(time, 1.5) / 2 % 2) as usize];
    c.glow(x + 16, y - 9, 8, FIRE, glow);
    outlined(c, Rect::new(x, y - 10 - breath, 20, 10 + breath), |c| {
        // The back rises, the paws stay.
        c.sprite(&FOX[..5], &colors, 0, 0, false);
        c.sprite(&FOX[4..], &colors, 0, 4 + breath, false);
    });
}

pub fn air(c: &mut Canvas, time: f32) {
    let k = step(time, 3.0);
    let strong = [14, 22, 18, 26][pick(k, 3, 4) as usize];
    c.glow(HEARTH_X, 270, 20, FIRE, strong);
    // Sparks go up the chimney.
    for i in 0..3 {
        let t = (step(time, 6.0) + i * 9) % 26;
        if t < 16 {
            let color: Color = if t < 8 { FIRE_YELLOW } else { alpha(FIRE, 170) };
            c.set(HEARTH_X - 6 + i * 6 + pick(t / 4, i, 3), 268 - t, color);
        }
    }
}

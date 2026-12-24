//! Things that stand or hang in more than one room.

use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade, tint};

use crate::colors::*;
use crate::paint::{block, fill_arch, hash, outlined, pick, step};

/// The guild's sign: a drop with a curl and two eyes.
const SIGN: [&str; 9] = [
    "..gg...", ".g..g..", "..ggg..", ".ggggg.", "ggggggg", "gg.g.gg", "gg.g.gg", "ggggggg",
    ".ggggg.",
];

pub fn sign(c: &mut Canvas, x: i32, y: i32, color: Color) {
    c.sprite(&SIGN, &[('g', color)], x - 3, y, false);
}

// ---------------------------------------------------------------- light and fire

/// Where something burns, for the live layer.
#[derive(Clone, Copy, Debug)]
pub enum Burn {
    Candle,
    Torch,
}

const CANDLE_FIRE: [[&str; 5]; 4] = [
    [".r.", ".o.", "oyo", "oWo", ".y."],
    ["r..", ".o.", ".yo", "oWo", ".y."],
    ["...", ".o.", "oyo", "yWo", ".y."],
    ["..r", ".oo", "oy.", "oWo", ".y."],
];
const TORCH_FIRE: [[&str; 10]; 3] = [
    [
        "...r...", "..r....", "..oo.r.", ".roor..", ".ooyoo.", "rooyyo.", "ooyyyoo", "oyyWyyo",
        "oyWWWyo", ".oyWyo.",
    ],
    [
        "....r..", "...r...", "...oo..", "..oooor", ".ooyoo.", ".oyyoor", "ooyyyoo", "oyyWyyo",
        "oyWWWyo", ".oyWyo.",
    ],
    [
        ".......", "...r...", ".r.oo..", "..ooor.", ".ooyoo.", "rooyyoo", "ooyyyo.", "oyyWyyo",
        "oyWWWyo", ".oyWyo.",
    ],
];
const FIRE_COLORS: [(char, Color); 4] = [
    ('r', FIRE_RED),
    ('o', FIRE),
    ('y', FIRE_YELLOW),
    ('W', FIRE_WHITE),
];

/// A flame with its lowest pixel at `(x, y)`.
pub fn burn(c: &mut Canvas, kind: Burn, (x, y): (i32, i32), time: f32) {
    let own = hash(x, y) % 64;
    match kind {
        Burn::Candle => {
            let k = pick(step(time, 3.0) + own as i32, x, 4) as usize;
            c.sprite(&CANDLE_FIRE[k], &FIRE_COLORS, x - 1, y - 4, false);
        }
        Burn::Torch => {
            let k = (step(time, 6.0) + own as i32).rem_euclid(3) as usize;
            c.sprite(&TORCH_FIRE[k], &FIRE_COLORS, x - 3, y - 9, false);
        }
    }
}

/// The colours of a flame, from its rim to its heart.
pub type Fire = [Color; 4];

/// A candle with a flame of another colour: a little magic of its owner.
pub fn burn_magic(c: &mut Canvas, (x, y): (i32, i32), time: f32, fire: &Fire) {
    let k = pick(step(time, 3.0) + x % 64, x, 4) as usize;
    let colors = ['r', 'o', 'y', 'W'].into_iter().zip(*fire);
    let colors: [(char, Color); 4] = {
        let mut own = FIRE_COLORS;
        own.iter_mut().zip(colors).for_each(|(o, c)| *o = c);
        own
    };
    c.sprite(&CANDLE_FIRE[k], &colors, x - 1, y - 4, false);
}

/// The flame of a candle that stands on furniture of the front layer; `floor` is where the
/// feet of its room are. It is painted over everybody, so it hides behind those who
/// stand before the table.
pub fn burn_in_front(c: &mut Canvas, stage: &Stage, at: (i32, i32), floor: i32, time: f32) {
    if !is_covered(stage, at, floor) {
        burn(c, Burn::Candle, at, time);
    }
}

/// Whether somebody stands in front of a small thing on a table.
pub fn is_covered(stage: &Stage, at: (i32, i32), floor: i32) -> bool {
    stage.actors.iter().any(|a| {
        !a.behind
            && a.act != Act::Walk
            && (a.y as i32 - floor).abs() < 5
            && (a.x as i32 - at.0).abs() < 12
    })
}

/// Tongues of a wide fire with the bottom row at `y`; `t` is the animation step.
pub fn blaze(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, t: i32) {
    const WIDE: i32 = 5;
    for (part, color) in [
        (100, FIRE_RED),
        (80, FIRE),
        (56, FIRE_YELLOW),
        (30, FIRE_WHITE),
    ] {
        for i in 0..w {
            // A low mound; on it tongues that jump up and down, each with a sharp tip.
            let from_mid = ((2 * i + 1 - w).abs() * 100) / w;
            let mound = 100 - from_mid * from_mid / 100 * from_mid / 100;
            let shifted = i + t % 2 * 2;
            let tongue = 45 + pick(shifted / WIDE, t, 56);
            let tip = (shifted % WIDE - WIDE / 2).abs() * h / 9;
            let tall = (h * mound / 100 * tongue / 100 - tip) * part / 100;
            if tall > 0 && mound * part / 100 > 18 {
                c.vline(x + i, y - tall + 1, tall, color);
            }
        }
    }
}

/// A wax candle in a small dish; its flame burns at `(x, base - h)`.
pub fn candle(c: &mut Canvas, x: i32, base: i32, h: i32) {
    c.rect(x - 1, base - h + 1, 3, h - 1, WAX.base);
    c.vline(x - 1, base - h + 1, h - 1, WAX.light);
    c.vline(x + 1, base - h + 2, h - 2, WAX.dark);
    c.hline(x - 2, base - 1, 5, BRASS.base);
    c.set(x + 2, base - 1, BRASS.dark);
}

/// An iron basket on a wall bracket for a torch flame at `(x, y)`.
pub fn torch(c: &mut Canvas, x: i32, y: i32) {
    outlined(c, Rect::new(x - 3, y + 1, 7, 13), |c| {
        c.rect(0, 0, 7, 2, IRON.base);
        c.hline(0, 0, 7, IRON.light);
        c.rect(1, 2, 5, 2, IRON.dark);
        c.rect(2, 4, 3, 7, WOOD.base);
        c.vline(2, 4, 7, WOOD.light);
        c.vline(4, 4, 7, WOOD.dark);
        c.rect(1, 7, 5, 2, IRON.base);
        c.hline(1, 7, 5, IRON.light);
        c.rect(2, 11, 3, 1, WOOD.dark);
    });
}

/// A chain with links two pixels long.
pub fn chain(c: &mut Canvas, x: i32, y0: i32, y1: i32) {
    for y in y0..y1 {
        c.set(
            x,
            y,
            if (y - y0) % 3 == 2 {
                IRON.dark
            } else {
                IRON.light
            },
        );
    }
}

/// A lantern on a chain from `top`; the glass is centred at `(x, y)`.
pub fn lantern(c: &mut Canvas, x: i32, top: i32, y: i32) {
    chain(c, x, top, y - 7);
    outlined(c, Rect::new(x - 4, y - 6, 9, 12), |c| {
        c.hline(3, 0, 3, BRASS.base);
        c.hline(1, 1, 7, BRASS.light);
        c.hline(0, 2, 9, BRASS.base);
        c.rect(1, 3, 7, 7, FIRE_YELLOW);
        c.rect(3, 4, 3, 5, FIRE_WHITE);
        c.vline(1, 3, 7, BRASS.dark);
        c.vline(7, 3, 7, BRASS.dark);
        c.hline(0, 10, 9, BRASS.base);
        c.hline(1, 11, 7, BRASS.dark);
    });
}

// ---------------------------------------------------------------- books and bottles

/// Books standing on `floor` (exclusive) between `x0` and `x1`, in groups of a kind.
pub fn books(c: &mut Canvas, (x0, x1): (i32, i32), floor: i32, tall: i32, seed: i32) {
    let mut x = x0;
    let mut n = 0;
    while x < x1 - 1 {
        n += 1;
        let r = hash(seed, n);
        let t = &BOOKS[(r % 7) as usize];
        let count = 2 + (r >> 4) % 3;
        let w = if (r >> 7).is_multiple_of(3) { 2 } else { 3 };
        let h = tall - ((r >> 9) % 4) as i32;
        let band = (r >> 13).is_multiple_of(2);
        for i in 0..count as i32 {
            if x + w > x1 {
                return;
            }
            let h = if w == 2 { h - i % 2 } else { h };
            c.rect(x, floor - h, w, h, t.base);
            c.vline(x + w - 1, floor - h, h, t.dark);
            if w == 3 {
                c.vline(x, floor - h, h, t.light);
            }
            if band {
                c.hline(x, floor - h + 2, w - 1, tint(t.light, 80));
                c.hline(x, floor - 2, w - 1, t.light);
            }
            x += w;
        }
        match (r >> 16) % 7 {
            // A book leaning on its neighbours.
            0 if x + 5 < x1 => {
                for k in 0..tall - 3 {
                    c.hline(x + k * 3 / (tall - 3), floor - (tall - 3) + k, 2, t.light);
                }
                x += 5;
            }
            1 => x += 2,
            _ => {}
        }
    }
}

/// A case with shelves at every `gap` pixels, full of books.
pub fn bookcase(c: &mut Canvas, r: Rect, gap: i32, seed: i32) {
    c.fill(r, shade(TIMBER.dark, 60));
    let mut floor = r.y + gap;
    let mut n = 0;
    while floor <= r.bottom() {
        books(c, (r.x + 2, r.right() - 2), floor, gap - 4, seed + n * 17);
        c.hline(r.x, floor, r.w, TIMBER.light);
        c.hline(r.x, floor + 1, r.w, TIMBER.dark);
        // Shadow of the shelf above on the backs of the books.
        c.hline(r.x + 2, floor - gap + 2, r.w - 4, shade(TIMBER.dark, 110));
        floor += gap;
        n += 1;
    }
    c.rect(r.x, r.y, 2, r.h, TIMBER.base);
    c.vline(r.x, r.y, r.h, TIMBER.light);
    c.rect(r.right() - 2, r.y, 2, r.h, TIMBER.base);
    c.vline(r.right() - 1, r.y, r.h, TIMBER.dark);
}

/// A flask with a round belly standing on `floor` (exclusive), 5 wide and 7 high.
pub fn flask(c: &mut Canvas, x: i32, floor: i32, color: Color) {
    let art = [
        ".nnn.", "..g..", "..g..", ".gcg.", "gwccd", "gcccd", ".cdd.",
    ];
    let colors = [
        ('n', OAK.dark),
        ('g', mix(color, STEEL.light, 120)),
        ('w', RUNE_WHITE),
        ('c', color),
        ('d', shade(color, 90)),
    ];
    c.sprite(&art, &colors, x, floor - 7, false);
}

/// A narrow bottle, 3 wide and 8 high.
pub fn bottle(c: &mut Canvas, x: i32, floor: i32, color: Color) {
    c.rect(x + 1, floor - 8, 1, 3, mix(color, STEEL.light, 110));
    c.set(x + 1, floor - 8, OAK.base);
    c.rect(x, floor - 5, 3, 5, color);
    c.vline(x, floor - 5, 4, tint(color, 110));
    c.vline(x + 2, floor - 4, 4, shade(color, 90));
}

// ---------------------------------------------------------------- walls

/// A hanging banner with a swallow tail.
pub fn banner(c: &mut Canvas, r: Rect, t: &Tones) {
    c.hline(r.x - 2, r.y - 1, r.w + 4, BRASS.base);
    c.set(r.x - 3, r.y - 1, BRASS.light);
    c.set(r.right() + 2, r.y - 1, BRASS.light);
    c.hline(r.x - 1, r.y - 2, r.w + 2, BRASS.light);
    for i in 0..r.w {
        let mid = (2 * i + 1 - r.w).abs();
        let h = r.h - (r.w - mid) * 5 / r.w;
        let color = match i {
            0 => t.light,
            _ if i == r.w - 1 => t.dark,
            _ if i % 6 == 4 => mix(t.base, t.dark, 130),
            _ if i % 6 == 1 => mix(t.base, t.light, 90),
            _ => t.base,
        };
        c.vline(r.x + i, r.y, h, color);
        c.vline(r.x + i, r.y + h - 2, 2, BRASS.base);
    }
    c.hline(r.x, r.y, r.w, t.dark);
    sign(c, r.x + r.w / 2, r.y + (r.h - 15) / 2 + 1, BRASS.light);
}

/// Two crossed swords behind a shield, 25 wide and 21 high.
pub fn arms(c: &mut Canvas, x: i32, y: i32, t: &Tones) {
    for (dir, x0) in [(1, x - 10), (-1, x + 10)] {
        for i in 0..19 {
            let (px, py) = (x0 + dir * i, y - 8 + i);
            let color = if i < 14 { STEEL.base } else { WOOD.base };
            c.set(px, py, color);
            c.set(px + 1, py, if i < 14 { STEEL.light } else { WOOD.dark });
        }
        let (gx, gy) = (x0 + dir * 13, y + 5);
        c.line(gx - 2, gy + 2 * dir, gx + 2, gy - 2 * dir, BRASS.base);
    }
    let rows = [13, 13, 13, 13, 13, 13, 13, 11, 11, 9, 7, 5, 3];
    outlined(c, Rect::new(x - 6, y - 6, 13, 13), |c| {
        for (i, w) in rows.into_iter().enumerate() {
            let (i, x) = (i as i32, (13 - w) / 2);
            c.hline(x, i, w, t.base);
            c.hline(x, i, 6 - x, t.light);
            c.set(x, i, BRASS.light);
            c.set(x + w - 1, i, BRASS.dark);
        }
        c.hline(0, 0, 13, BRASS.light);
        c.rect(6, 1, 1, 11, BRASS.base);
        c.rect(1, 4, 11, 1, BRASS.base);
        c.rect(5, 3, 3, 3, BRASS.light);
    });
}

/// A pillar against the wall with a base and a capital.
pub fn pillar(c: &mut Canvas, r: Rect, t: &Tones) {
    c.fill(r, t.base);
    c.vline(r.x, r.y, r.h, t.light);
    c.vline(r.x + 1, r.y, r.h, mix(t.base, t.light, 110));
    c.vline(r.right() - 1, r.y, r.h, t.dark);
    c.vline(r.right() - 2, r.y, r.h, mix(t.base, t.dark, 110));
    let mut y = r.y + 14;
    while y < r.bottom() - 8 {
        c.hline(r.x, y, r.w, mix(t.base, t.dark, 160));
        y += 13;
    }
    for (y, grow) in [
        (r.y, 2),
        (r.y + 2, 1),
        (r.bottom() - 6, 1),
        (r.bottom() - 4, 2),
    ] {
        let wide = Rect::new(r.x - grow, y, r.w + 2 * grow, if grow == 2 { 3 } else { 2 });
        c.fill(wide, t.base);
        c.hline(wide.x, wide.y, wide.w, t.light);
        c.hline(wide.x, wide.bottom() - 1, wide.w, t.dark);
    }
}

/// A timber beam under the ceiling with its ends resting on brackets.
pub fn beam(c: &mut Canvas, r: Rect, t: &Tones) {
    c.fill(r, t.base);
    c.hline(r.x, r.y, r.w, t.dark);
    c.hline(r.x, r.y + 1, r.w, t.light);
    c.hline(r.x, r.bottom() - 1, r.w, t.dark);
    let mut x = r.x + 9 + pick(r.x, r.y, 9);
    while x < r.right() - 14 {
        c.hline(
            x,
            r.y + r.h / 2,
            7 + pick(x, 3, 8),
            mix(t.base, t.dark, 150),
        );
        x += 23 + pick(x, 5, 14);
    }
}

/// Frame of a window: stone around an arched hole of size `r`.
pub fn window_frame(c: &mut Canvas, r: Rect, pointed: bool, t: &Tones) {
    let outer = Rect::new(r.x - 3, r.y - 3, r.w + 6, r.h + 4);
    fill_arch(c, outer, pointed, t.dark);
    let mid = Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 3);
    fill_arch(c, mid, pointed, t.light);
    let inner = Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2);
    fill_arch(c, inner, pointed, t.base);
    // The sill.
    block(c, Rect::new(r.x - 5, r.bottom(), r.w + 10, 4), t);
}

// ---------------------------------------------------------------- floors

/// The floor of a room: `y` is where the feet stand.
pub fn planks(c: &mut Canvas, (x0, x1): (i32, i32), y: i32, t: &Tones) {
    let w = x1 - x0;
    c.rect(x0, y - 4, w, 7, t.base);
    c.hline(x0, y - 4, w, t.dark);
    c.hline(x0, y - 1, w, mix(t.base, t.dark, 130));
    c.hline(x0, y + 2, w, t.light);
    for (row, top, h) in [(0, y - 3, 2), (1, y, 2)] {
        let mut x = x0 + pick(row, y, 24);
        let mut n = 0;
        while x < x1 {
            let long = 24 + pick(n, y + row, 18);
            if hash(n + row, y).is_multiple_of(3) {
                c.rect(x, top, long.min(x1 - x), h, mix(t.base, t.light, 70));
            }
            c.vline(x, top, h, t.dark);
            x += long;
            n += 1;
        }
    }
}

/// Stone flags instead of boards.
pub fn flags(c: &mut Canvas, (x0, x1): (i32, i32), y: i32, t: &Tones) {
    let w = x1 - x0;
    c.rect(x0, y - 4, w, 7, t.base);
    c.hline(x0, y - 4, w, t.dark);
    c.hline(x0, y + 2, w, t.light);
    c.hline(x0, y - 2, w, mix(t.base, t.dark, 110));
    for (row, top, h, step) in [(0, y - 3, 1, 15), (1, y - 1, 3, 19)] {
        let mut x = x0 + pick(row, y, 12);
        while x < x1 {
            if hash(x, row).is_multiple_of(4) {
                c.rect(x, top, step.min(x1 - x), h, mix(t.base, t.light, 80));
            }
            c.vline(x, top, h, mix(t.base, t.dark, 200));
            x += step + pick(x, row, 5);
        }
    }
}

// ---------------------------------------------------------------- barrels and boxes

/// A barrel standing upright: 14 wide, 15 high, `(x, y)` is the middle of its foot.
pub fn barrel(c: &mut Canvas, x: i32, y: i32) {
    outlined(c, Rect::new(x - 7, y - 15, 14, 15), |c| {
        for i in 0..15 {
            let slim = i32::from(!(2..=12).contains(&i));
            for k in slim..14 - slim {
                let color = match k {
                    0..=2 => WOOD.light,
                    3 | 7 | 10 => WOOD.dark,
                    12.. => WOOD.dark,
                    _ => WOOD.base,
                };
                c.set(k, i, color);
            }
        }
        for y in [3, 11] {
            c.hline(0, y, 14, IRON.base);
            c.hline(0, y, 5, IRON.light);
            c.hline(11, y, 3, IRON.dark);
        }
        c.hline(1, 0, 12, OAK.light);
        c.hline(1, 1, 12, OAK.base);
    });
}

/// The round end of a lying keg with a tap.
pub fn keg(c: &mut Canvas, x: i32, y: i32, r: i32) {
    outlined(c, Rect::new(x - r, y - r, 2 * r + 1, 2 * r + 1), |c| {
        c.disc(r, r, r, IRON.base);
        c.disc(r, r, r - 1, WOOD.dark);
        c.disc(r - 1, r - 1, r - 2, WOOD.base);
        for k in [-4, 0, 4] {
            c.vline(r + k, 3, 2 * r - 5, WOOD.dark);
        }
        c.hline(3, r - 2, 2 * r - 5, WOOD.light);
        c.set(r, r, OAK.light);
        c.rect(r - 1, r + 2, 3, 2, BRASS.light);
        c.rect(r, r + 4, 1, 2, BRASS.base);
    });
}

/// A treasure chest or a crate, `(x, y)` is its lower left corner.
pub fn chest(c: &mut Canvas, x: i32, y: i32, open: bool) {
    outlined(c, Rect::new(x, y - 13, 18, 13), |c| {
        c.rect(0, 6, 18, 7, WOOD.base);
        c.hline(0, 6, 18, WOOD.dark);
        c.hline(0, 12, 18, WOOD.dark);
        c.hline(1, 9, 16, WOOD.dark);
        for x in [0, 8, 16] {
            c.rect(x, 6, 2, 7, BRASS.base);
            c.vline(x, 6, 7, BRASS.light);
        }
        if open {
            c.rect(1, 0, 16, 3, WOOD.dark);
            c.hline(1, 0, 16, BRASS.base);
            for (i, x) in (1..17).enumerate() {
                let h = [2, 3, 2, 3][i % 4];
                c.vline(
                    x,
                    6 - h,
                    h,
                    if i % 3 == 0 { BRASS.light } else { BRASS.base },
                );
            }
            c.rect(5, 4, 2, 2, rgb(0xE0567A));
            c.rect(12, 3, 2, 2, RUNE);
        } else {
            c.rect(1, 1, 16, 5, WOOD.light);
            c.hline(2, 0, 14, OAK.light);
            c.rect(8, 0, 2, 8, BRASS.light);
        }
    });
}

/// Stone over an arched opening: fills what is outside of the arch in `r` and gives the
/// arch a rim. The lower part of `r` stays open.
pub fn vault(c: &mut Canvas, r: Rect, pointed: bool, t: &Tones) {
    let rim = mix(t.base, t.light, 150);
    let mut last = r.w / 2;
    for (y, x, w) in crate::paint::arch(r, pointed) {
        let side = x - r.x;
        if side <= 0 {
            break;
        }
        c.rect(r.x, y, side, 1, t.base);
        c.rect(r.right() - side, y, side, 1, t.base);
        let grow = (last - side).clamp(2, 6);
        c.hline(x - 2, y, 2, rim);
        c.hline(x + w, y, 2, mix(t.base, t.dark, 160));
        // The arch throws a thin shadow on the wall behind it.
        c.hline(x, y, grow, shade(t.dark, 90));
        c.hline(x + w - grow + 1, y, grow - 1, shade(t.dark, 40));
        last = side;
    }
}

/// Panelling: frames of darker wood, calm enough to stand in front of.
pub fn panels(c: &mut Canvas, r: Rect, width: i32, t: &Tones) {
    c.fill(r, t.base);
    let mut x = r.x;
    while x < r.right() {
        let w = width.min(r.right() - x);
        if w > 6 {
            let p = Rect::new(x + 2, r.y + 4, w - 4, r.h - 7);
            c.fill(p, mix(t.base, t.dark, 90));
            c.hline(p.x, p.y, p.w, mix(t.base, t.dark, 190));
            c.vline(p.x, p.y, p.h, mix(t.base, t.dark, 190));
            c.hline(p.x, p.bottom(), p.w, mix(t.base, t.light, 110));
        }
        x += width;
    }
    c.hline(r.x, r.y, r.w, t.light);
    c.hline(r.x, r.y + 1, r.w, mix(t.base, t.dark, 110));
    c.hline(r.x, r.bottom() - 1, r.w, t.dark);
}

/// A rug seen from the side of the room.
pub fn rug(c: &mut Canvas, (x0, x1): (i32, i32), y: i32, t: &Tones) {
    let w = x1 - x0;
    c.rect(x0, y - 2, w, 4, t.base);
    c.hline(x0, y - 2, w, t.dark);
    c.hline(x0 + 2, y, w - 4, t.light);
    for x in [x0, x1 - 2] {
        c.rect(x, y - 2, 2, 4, BRASS.base);
    }
    let mut x = x0 + 8;
    while x < x1 - 8 {
        c.rect(x, y - 1, 3, 1, BRASS.base);
        x += 11;
    }
}

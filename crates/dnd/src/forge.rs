//! Ground floor, right: the forge and, behind a broken wall, the way to the dungeon.

use guild_core::layout::{MONSTER_X, Place, spots};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade};

use crate::colors::*;
use crate::furniture::*;
use crate::paint::*;

const F: i32 = 288;
const AREA: Rect = Rect::new(279, 202, 193, 89);
/// Where the forge ends and the dungeon begins.
const BREACH: i32 = 394;
const FIRE_AT: (i32, i32) = (335, 258);

pub const FLAMES: [(Burn, i32, i32); 1] = [(Burn::Torch, 389, 228)];

pub fn back(c: &mut Canvas) {
    masonry(c, AREA, &STONE_SOOT, (16, 8), 44);
    c.rect(279, 272, 193, 13, STONE_SOOT.dark);
    c.hline(279, 272, 193, STONE_SOOT.light);
    flags(c, (279, 472), F, &STONE);
    furnace(c);
    bellows(c);
    tools(c);
    beam(c, Rect::new(279, 202, 118, 7), &TIMBER);
    for s in spots(Place::Run) {
        anvil(c, s.x + 13);
    }
    torch(c, 389, 228);
    light_up(
        c,
        // A little further than the edge of the broken wall.
        Rect::new(279, 202, BREACH + 18 - 279, 89),
        [0.46, 0.38, 0.52],
        &[
            lamp(FIRE_AT.0, FIRE_AT.1, 78, 66, HEARTH),
            lamp(389, 224, 44, 60, HEARTH),
            lamp(284, 236, 30, 40, CANDLE),
        ],
    );
    dungeon(c);
    halo(c, (389, 224), (32, 32), FIRE, 0.42);
    coals(c);
    lantern(c, 286, 209, 232);
    halo(c, (286, 232), (26, 26), FIRE, 0.42);
}

fn furnace(c: &mut Canvas) {
    let x = FIRE_AT.0;
    let soot = Tones {
        dark: mix(BRICK.dark, STONE_SOOT.dark, 150),
        base: mix(BRICK.base, STONE_SOOT.base, 150),
        light: mix(BRICK.light, STONE_SOOT.light, 130),
    };
    // Hood and chimney.
    for y in 202..240 {
        let half = if y < 218 {
            13
        } else {
            13 + (y - 218) * 13 / 22
        };
        c.hline(x - half, y, 2 * half + 1, soot.base);
        c.set(x - half, y, soot.light);
        c.rect(x + half - 2, y, 3, 1, soot.dark);
        if y % 4 == 1 {
            c.hline(
                x - half + 1,
                y,
                2 * half - 3,
                mix(soot.base, soot.dark, 140),
            );
        } else {
            let mut bx = x - half + 4 + (y / 4 % 2) * 4;
            while bx < x + half - 2 {
                c.set(bx, y, mix(soot.base, soot.dark, 140));
                bx += 8;
            }
        }
    }
    c.rect(x - 28, 239, 57, 4, IRON.base);
    c.hline(x - 28, 239, 57, IRON.light);
    c.hline(x - 28, 242, 57, IRON.dark);
    // The bed.
    masonry(c, Rect::new(x - 28, 243, 57, 42), &soot, (9, 5), 19);
    c.vline(x - 28, 243, 42, soot.light);
    c.vline(x + 28, 243, 42, soot.dark);
    c.rect(x - 23, 243, 47, 20, shade(BRICK.dark, 170));
    c.rect(x - 28, 262, 57, 4, STONE.base);
    c.hline(x - 28, 262, 57, STONE.light);
    c.hline(x - 28, 265, 57, STONE.dark);
}

fn coals(c: &mut Canvas) {
    let x = FIRE_AT.0;
    c.rect(x - 22, 257, 45, 5, FIRE_RED);
    for i in 0..15 {
        let color = [FIRE, FIRE_RED, FIRE_YELLOW, shade(FIRE_RED, 120)][pick(i, 5, 4) as usize];
        c.rect(x - 22 + i * 3, 257 + pick(i, 2, 3), 3, 3, color);
    }
    halo(c, (x, 256), (48, 34), FIRE, 0.42);
}

/// A leather bellows blowing into the furnace.
fn bellows(c: &mut Canvas) {
    outlined(c, Rect::new(281, 248, 25, 17), |c| {
        for i in 0..18 {
            let h = 3 + i.min(17) * 11 / 18;
            let top = 8 - h / 2;
            let color = if i % 4 == 0 { WINE.dark } else { WINE.base };
            c.vline(18 - i, top, h, color);
            c.set(18 - i, top, WOOD.light);
            c.set(18 - i, top + h - 1, WOOD.dark);
        }
        c.rect(18, 7, 7, 2, IRON.base);
        c.hline(18, 7, 7, IRON.light);
        c.rect(0, 0, 3, 3, WOOD.light);
    });
}

fn tools(c: &mut Canvas) {
    let y = 222;
    c.rect(364, y, 20, 2, WOOD.base);
    c.hline(364, y, 20, WOOD.light);
    // Tongs, a hammer, a horseshoe.
    c.line(367, y + 2, 367, y + 15, IRON.light);
    c.line(369, y + 2, 369, y + 15, IRON.base);
    c.rect(366, y + 15, 2, 4, IRON.light);
    c.rect(369, y + 15, 2, 4, IRON.base);
    c.rect(374, y + 2, 2, 13, WOOD.light);
    c.rect(372, y + 13, 6, 5, IRON.light);
    c.rect(372, y + 16, 6, 2, IRON.dark);
    for (dx, dy, h) in [(0, 0, 6), (4, 0, 6)] {
        c.vline(380 - 1 + dx, y + 3 + dy, h, STEEL.base);
    }
    c.hline(380, y + 9, 3, STEEL.base);
    // Finished blades above the bellows.
    for (i, x) in [295, 301].into_iter().enumerate() {
        let i = i as i32;
        c.rect(x, 214, 2, 20 + 3 * i, STEEL.base);
        c.vline(x, 214, 20 + 3 * i, STEEL.light);
        c.set(x, 234 + 3 * i, STEEL.base);
        c.rect(x - 2, 213, 6, 2, BRASS.base);
        c.rect(x, 210, 2, 3, WOOD.light);
    }
}

/// Horn to the right, where the hammer falls; on a block of a tree.
const ANVIL: [&str; 15] = [
    "LLLLLLLLLLLL....",
    "siiiiiiiiiiiLLLL",
    "siiiiiiiiiiiiid.",
    ".diiiiiiiiidd...",
    "...diiiiid......",
    "....siiid.......",
    "...siiiiid......",
    "..siiiiiiid.....",
    "..dddddddddd....",
    ".wwwwwwwwwww....",
    ".Wnnbnnnnbnn....",
    ".Wnnbnnbnbnn....",
    ".Wnbnnnbnnbn....",
    ".Wnbnnnnbnbn....",
    ".Wnbnnbnnnbn....",
];

fn anvil(c: &mut Canvas, x: i32) {
    let colors = [
        ('L', STEEL.light),
        ('s', STEEL.base),
        ('i', IRON.light),
        ('d', IRON.base),
        ('w', OAK.base),
        ('W', WOOD.base),
        ('n', TIMBER.base),
        ('b', TIMBER.dark),
    ];
    outlined(c, Rect::new(x - 7, F - 16, 16, 15), |c| {
        c.sprite(&ANVIL, &colors, 0, 0, false)
    });
}

fn dungeon(c: &mut Canvas) {
    let r = Rect::new(BREACH, 202, 472 - BREACH, 89);
    let mut hole = Canvas::new(r.w, r.h);
    masonry(
        &mut hole,
        Rect::new(0, 0, r.w, r.h),
        &STONE_DEEP,
        (15, 8),
        61,
    );
    // A tunnel that goes down into the dark.
    let tunnel = Rect::new(16, 14, 56, 70);
    for (k, t) in [(0, 60), (4, 110), (9, 150), (15, 190)] {
        let part = Rect::new(tunnel.x + k, tunnel.y + k, tunnel.w - 2 * k, tunnel.h - k);
        fill_arch(&mut hole, part, false, shade(STONE_DEEP.dark, t));
    }
    // Stones of the arch.
    for i in 0..9 {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / 9.0;
        let (x, y) = (44.0 - a.cos() * 30.0, 42.0 - a.sin() * 30.0);
        let (x, y) = (x as i32 - 3, y as i32 - 3);
        hole.soft_rect(
            Rect::new(x, y, 7, 7),
            if i % 2 == 0 {
                STONE_DEEP.light
            } else {
                STONE_DEEP.base
            },
        );
    }
    // The raised portcullis.
    for x in [24, 32, 40, 48, 56, 64] {
        hole.rect(x, 14, 2, 17, IRON.base);
        hole.vline(x, 14, 17, IRON.light);
        hole.set(x, 31, IRON.light);
    }
    for y in [18, 25] {
        hole.rect(20, y, 49, 2, IRON.base);
        hole.hline(20, y, 49, IRON.light);
    }
    flags(&mut hole, (0, r.w), 86, &STONE_DEEP);
    bones(&mut hole);
    light_up(
        &mut hole,
        Rect::new(0, 0, r.w, r.h),
        [0.46, 0.54, 0.62],
        &[
            lamp(6, 80, 26, 20, [0.10, 0.34, 0.22]),
            lamp(74, 80, 26, 24, [0.10, 0.34, 0.22]),
            lamp(-6, 30, 50, 60, CANDLE),
        ],
    );
    // The edge of the broken wall.
    for y in 0..r.h {
        let bite = 3 + pick(y / 5, 9, 9) + pick(y, 4, 2);
        for x in bite..r.w {
            c.set(r.x + x, r.y + y, hole.get(x, y));
        }
        if y < 83 {
            c.rect(r.x + bite - 1, r.y + y, 2, 1, shade(STONE_SOOT.dark, 90));
            c.set(
                r.x + bite - 2,
                r.y + y,
                mix(STONE_SOOT.light, STONE_SOOT.base, 90),
            );
        }
    }
    mushrooms(c, 401, F - 4);
    mushrooms(c, 464, F - 3);
}

fn bones(c: &mut Canvas) {
    for (x, y) in [(18, 82), (62, 84)] {
        c.hline(x, y, 7, BONE.base);
        c.set(x - 1, y - 1, BONE.light);
        c.set(x - 1, y + 1, BONE.base);
        c.set(x + 7, y - 1, BONE.light);
        c.set(x + 7, y + 1, BONE.base);
    }
    c.rect(66, 78, 6, 5, BONE.base);
    c.hline(67, 77, 4, BONE.light);
    c.set(67, 80, IRON.dark);
    c.set(70, 80, IRON.dark);
}

fn mushrooms(c: &mut Canvas, x: i32, y: i32) {
    for (dx, h) in [(0, 5), (4, 3)] {
        c.vline(x + dx, y - h, h, BONE.light);
        c.hline(x + dx - 1, y - h - 1, 3, FUNGUS);
        c.hline(x + dx - 1, y - h, 3, rgb(0x46B08A));
    }
    halo(c, (x + 1, y - 4), (20, 16), rgb(0x2F9A70), 0.6);
}

fn runners(stage: &Stage) -> impl Iterator<Item = usize> + '_ {
    stage
        .actors
        .iter()
        .filter(|a| {
            a.place == Place::Run && a.act == Act::Work && a.index < spots(Place::Run).len()
        })
        .map(|a| a.index)
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    let busy = runners(stage).next().is_some();
    let tall = if busy { 19 } else { 13 };
    blaze(
        c,
        FIRE_AT.0 - 19,
        260,
        39,
        tall,
        step(time, if busy { 6.0 } else { 3.0 }),
    );
    for i in runners(stage) {
        // A red-hot blade on the anvil.
        let x = spots(Place::Run)[i].x + 13;
        c.hline(x - 6, F - 17, 11, FIRE_YELLOW);
        c.hline(x - 5, F - 18, 8, FIRE);
    }
    if stage.monster.is_some() {
        let k = step(time, 3.0) % 2;
        for (r, s) in [(38, 16), (30, 16), (20, 14)] {
            c.glow(
                MONSTER_X - 10,
                260,
                r,
                FIRE_RED,
                if k == 0 { s } else { s + 8 },
            );
        }
    } else {
        // Two pairs of eyes look out of the dark now and then.
        for (i, (x, y)) in [(431, 262), (446, 256)].into_iter().enumerate() {
            if (step(time, 1.0) + i as i32 * 5) % 11 > 3
                && (step(time, 6.0) + i as i32 * 7) % 23 != 0
            {
                c.rect(x, y, 2, 2, FIRE_YELLOW);
                c.rect(x + 4, y, 2, 2, FIRE_YELLOW);
            }
        }
    }
}

pub fn air(c: &mut Canvas, stage: &Stage, time: f32) {
    let strong = [12, 20, 16, 24][pick(step(time, 3.0), 8, 4) as usize];
    c.glow(FIRE_AT.0, FIRE_AT.1 - 2, 24, FIRE, strong);
    for i in runners(stage) {
        let x = spots(Place::Run)[i].x + 13;
        let t = (step(time, 12.0) + i as i32 * 3) % 12;
        if t < 5 {
            for (dx, dy) in [(-2, -2), (1, -3), (2, -1), (-1, -4), (3, -2)] {
                let (px, py) = (x + dx * t / 2 + dx, F - 18 + dy * t + t * t / 2);
                let color: Color = if t < 2 {
                    FIRE_WHITE
                } else {
                    alpha(FIRE_YELLOW, 220)
                };
                c.set(px, py, color);
            }
        }
    }
}

//! Middle left: the council hall. Captains sit at small tables, quests hang on the board.

use std::sync::OnceLock;

use guild_core::layout::{Place, spots};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, mix, rgb, shade};

use crate::colors::*;
use crate::furniture::*;
use crate::paint::*;

const F: i32 = 194;
const AREA: Rect = Rect::new(8, 108, 194, 89);

pub const FLAMES: [(Burn, i32, i32); 2] = [(Burn::Torch, 61, 136), (Burn::Torch, 107, 136)];
/// Candles on the tables of the first and the third captain.
const TABLE_FLAMES: [(i32, i32); 2] = [(17, 184), (89, 184)];

pub fn back(c: &mut Canvas) {
    masonry(c, AREA, &STONE_WARM, (18, 9), 21);
    panels(c, Rect::new(8, 164, 194, 27), 18, &TIMBER);
    planks(c, (8, 202), F, &WOOD);
    rug(c, (14, 146), F, &NAVY);
    beam(c, Rect::new(8, 108, 194, 7), &TIMBER);
    for x in [12, 61, 107, 150, 194] {
        bracket(c, x);
    }
    banner(c, Rect::new(39, 119, 15, 36), &WINE);
    realm(c, REALM);
    banner(c, Rect::new(114, 119, 15, 36), &NAVY);
    arms(c, 24, 131, &MOSS);
    arms(c, 141, 131, &PLUM);
    torch(c, 61, 136);
    torch(c, 107, 136);
    for s in spots(Place::Lead) {
        chair(c, s.x);
    }
    quest_board(c);
    light_up(
        c,
        AREA,
        [0.48, 0.42, 0.54],
        &[
            lamp(61, 134, 76, 66, TORCH),
            lamp(107, 134, 76, 66, TORCH),
            lamp(176, 134, 50, 60, [0.40, 0.27, 0.12]),
            lamp(20, 178, 44, 40, CANDLE),
            lamp(92, 178, 40, 34, [0.36, 0.22, 0.08]),
        ],
    );
    for (_, x, y) in FLAMES {
        halo(c, (x, y - 4), (28, 28), FIRE, 0.34);
    }
    for (x, y) in TABLE_FLAMES {
        halo(c, (x, y - 2), (15, 15), FIRE, 0.3);
    }
}

/// A carved support under a beam.
fn bracket(c: &mut Canvas, x: i32) {
    for i in 0..6 {
        let half = 5 - i;
        c.hline(x - half, 115 + i, 2 * half + 1, TIMBER.base);
        c.set(x - half, 115 + i, TIMBER.light);
        c.set(x + half, 115 + i, TIMBER.dark);
    }
}

const REALM: Rect = Rect::new(68, 120, 33, 27);
/// The way of the great quest, from the corner of the map.
const WAY: [(i32, i32); 6] = [(12, 7), (15, 7), (18, 6), (21, 6), (22, 9), (23, 12)];

/// The map of all lands in a gilded frame.
fn realm(c: &mut Canvas, r: Rect) {
    c.fill(
        Rect::new(r.x + 1, r.bottom(), r.w, 2),
        shade(STONE_WARM.dark, 60),
    );
    block(c, r, &BRASS);
    c.fill(r.inset(2), PAPER.base);
    c.within(r.inset(2), |c| {
        let land = mix(PAPER.base, MOSS.base, 150);
        let sea = mix(PAPER.dark, NAVY.light, 130);
        c.rect(0, 0, 32, 23, sea);
        for (x, y, w, h) in [
            (2, 3, 13, 8),
            (4, 10, 9, 5),
            (12, 5, 7, 4),
            (19, 2, 10, 7),
            (17, 12, 12, 8),
            (22, 9, 5, 4),
            (5, 17, 6, 3),
        ] {
            c.soft_rect(Rect::new(x, y, w, h), land);
        }
        for (x, y) in [(5, 5), (8, 6), (21, 15), (24, 14)] {
            c.set(x + 1, y, WOOD.dark);
            c.hline(x, y + 1, 3, WOOD.dark);
        }
        for (x, y) in WAY {
            c.set(x, y, FIRE_RED);
        }
        c.rect(25, 16, 1, 4, WOOD.dark);
        c.rect(26, 16, 3, 2, FIRE_RED);
        c.rect(1, 13, 3, 3, PAPER.light);
    });
}

/// A tall chair whose back shows on both sides of a captain.
fn chair(c: &mut Canvas, x: i32) {
    outlined(c, Rect::new(x - 10, F - 30, 20, 28), |c| {
        c.rect(1, 2, 18, 26, WOOD.base);
        c.vline(1, 2, 26, WOOD.light);
        c.rect(17, 2, 2, 26, WOOD.dark);
        c.rect(3, 5, 14, 20, WINE.dark);
        c.hline(3, 5, 14, shade(WINE.dark, 80));
        c.rect(4, 6, 12, 1, WINE.base);
        c.hline(1, 1, 18, WOOD.light);
        c.rect(7, 0, 6, 3, BRASS.base);
        c.hline(8, 0, 3, BRASS.light);
        for x in [0, 17] {
            c.rect(x, 0, 3, 3, BRASS.base);
            c.set(x, 0, BRASS.light);
        }
    });
}

fn quest_board(c: &mut Canvas) {
    outlined(c, Rect::new(152, 117, 48, 74), |c| {
        for x in [3, 42] {
            c.rect(x, 6, 3, 68, WOOD.base);
            c.vline(x, 6, 68, WOOD.light);
            c.vline(x + 2, 6, 68, WOOD.dark);
        }
        // A little roof, as on a village square.
        for i in 0..6 {
            c.hline(
                6 - i,
                i,
                36 + 2 * i,
                if i % 2 == 0 { WINE.base } else { WINE.dark },
            );
        }
        c.hline(6, 0, 36, WINE.light);
        c.rect(2, 7, 44, 41, WOOD.dark);
        c.rect(4, 9, 40, 37, mix(OAK.dark, WOOD.base, 120));
        c.hline(2, 7, 44, WOOD.light);
        for y in [18, 28, 37] {
            c.hline(4, y, 40, WOOD.base);
        }
        note(c, Rect::new(6, 10, 11, 12), 0);
        note(c, Rect::new(19, 9, 9, 10), 1);
        note(c, Rect::new(31, 11, 11, 13), 2);
        note(c, Rect::new(8, 25, 10, 9), 1);
        note(c, Rect::new(20, 22, 9, 12), 3);
        note(c, Rect::new(32, 27, 10, 9), 0);
        note(c, Rect::new(6, 36, 9, 8), 3);
        note(c, Rect::new(18, 36, 12, 8), 1);
        note(c, Rect::new(33, 38, 8, 7), 1);
    });
}

/// A parchment on the board: text, a target, a reward or a sword.
fn note(c: &mut Canvas, r: Rect, kind: i32) {
    c.rect(r.x + 1, r.y + 1, r.w, r.h, shade(WOOD.dark, 90));
    c.fill(r, PAPER.light);
    c.hline(r.x, r.bottom() - 1, r.w, PAPER.dark);
    c.vline(r.right() - 1, r.y, r.h, PAPER.base);
    let ink = WOOD.dark;
    match kind {
        0 => {
            // A wanted beast.
            c.rect(r.x + 3, r.y + 3, 5, 3, MOSS.base);
            c.set(r.x + 3, r.y + 2, MOSS.base);
            c.set(r.x + 7, r.y + 2, MOSS.base);
            c.set(r.x + 4, r.y + 4, FIRE_YELLOW);
            c.set(r.x + 6, r.y + 4, FIRE_YELLOW);
            c.hline(r.x + 2, r.y + 7, r.w - 4, ink);
            c.rect(r.right() - 4, r.bottom() - 3, 2, 2, BRASS.base);
        }
        1 | 3 => {
            for i in 0..(r.h - 4) / 2 {
                c.hline(
                    r.x + 2,
                    r.y + 2 + 2 * i,
                    r.w - 4 - i % 2 * 2,
                    mix(ink, PAPER.base, 90),
                );
            }
            c.rect(r.right() - 4, r.bottom() - 3, 3, 3, FIRE_RED);
            c.set(r.right() - 4, r.bottom() - 3, WINE.light);
        }
        _ => {
            c.line(r.x + 3, r.y + 8, r.x + 7, r.y + 4, STEEL.dark);
            c.line(r.x + 3, r.y + 5, r.x + 5, r.y + 8, BRASS.dark);
            c.hline(r.x + 2, r.bottom() - 3, r.w - 4, ink);
        }
    }
    c.set(r.x + r.w / 2, r.y, rgb(0xC8433C));
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    // A spark walks the way on the map and rests at its end.
    let k = step(time, 1.5) % 12;
    if let Some((x, y)) = WAY.get(k as usize) {
        c.rect(REALM.x + 2 + x, REALM.y + 1 + y, 2, 2, FIRE_YELLOW);
    }
    let end = if (6..12).contains(&k) && k % 2 == 0 {
        FIRE_YELLOW
    } else {
        FIRE_RED
    };
    c.rect(REALM.x + 28, REALM.y + 18, 3, 2, end);
    // Somebody plans: a quest is taken from pin to pin.
    let busy = stage
        .actors
        .iter()
        .any(|a| a.place == Place::Board && a.act == Act::Work);
    if busy {
        static QUEST: OnceLock<Canvas> = OnceLock::new();
        let quest = QUEST.get_or_init(|| {
            let mut c = Canvas::new(12, 12);
            note(&mut c, Rect::new(0, 0, 10, 10), 0);
            let all = Rect::new(0, 0, 12, 12);
            light_up(&mut c, all, [0.94, 0.82, 0.74], &[]);
            c
        });
        let pins = [(171, 126), (160, 142), (172, 140), (183, 144)];
        let (x, y) = pins[(step(time, 0.7) % 4) as usize];
        c.blit(quest, x, y);
    }
}

pub fn front(c: &mut Canvas) {
    for (i, s) in spots(Place::Lead).iter().enumerate() {
        table(c, s.x, i as i32);
    }
    light_up(
        c,
        Rect::new(8, 170, 194, 32),
        [0.84, 0.76, 0.82],
        &[
            lamp(61, 134, 90, 80, TORCH),
            lamp(107, 134, 90, 80, TORCH),
            lamp(74, 178, 50, 30, CANDLE),
        ],
    );
}

fn table(c: &mut Canvas, x: i32, kind: i32) {
    outlined(c, Rect::new(x - 14, F - 12, 28, 16), |c| {
        c.rect(0, 7, 28, 3, OAK.base);
        c.hline(0, 7, 28, OAK.light);
        c.hline(0, 9, 28, WOOD.dark);
        // Cloth over the front.
        let cloth = [&NAVY, &WINE, &MOSS, &PLUM][kind as usize];
        c.rect(5, 7, 18, 7, cloth.base);
        c.hline(5, 7, 18, cloth.light);
        c.vline(5, 7, 7, cloth.light);
        c.vline(22, 8, 6, cloth.dark);
        for i in 0..9 {
            c.set(6 + 2 * i, 14, BRASS.base);
        }
        c.rect(12, 10, 4, 3, BRASS.base);
        c.set(13, 9, BRASS.light);
        c.set(12, 10, BRASS.light);
        for x in [1, 24] {
            c.rect(x, 10, 3, 6, WOOD.base);
            c.vline(x, 10, 6, WOOD.light);
            c.vline(x + 2, 10, 6, WOOD.dark);
        }
        // Everything on the top is low and lies at its ends: the face stays free.
        match kind {
            1 | 3 => {
                // A rolled map and a goblet.
                c.rect(0, 4, 6, 3, PAPER.base);
                c.hline(0, 4, 6, PAPER.light);
                c.set(0, 5, PAPER.dark);
                c.rect(3, 4, 1, 3, FIRE_RED);
                c.rect(24, 4, 3, 2, BRASS.base);
                c.set(24, 4, BRASS.light);
                c.set(25, 6, BRASS.dark);
            }
            _ => {
                c.rect(1, 3, 3, 4, WAX.base);
                c.vline(1, 3, 4, WAX.light);
                c.vline(3, 3, 4, WAX.dark);
                c.hline(0, 6, 5, BRASS.base);
                c.rect(23, 5, 5, 2, WINE.base);
                c.hline(23, 5, 5, WINE.light);
            }
        }
    });
}

/// The candles of the tables, over those who sit behind them.
pub fn air(c: &mut Canvas, stage: &Stage, time: f32) {
    for at in TABLE_FLAMES {
        burn_in_front(c, stage, at, F, time);
    }
}

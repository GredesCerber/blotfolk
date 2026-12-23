//! Top right: the wizard's tower. A crystal ball for looking far away and the study of
//! the advisor behind a stone arch.

use guild_core::layout::Place;
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade};

use crate::colors::*;
use crate::furniture::*;
use crate::paint::*;

const F: i32 = 100;
const AREA: Rect = Rect::new(279, 14, 193, 89);
const BALL: (i32, i32) = (320, 72);
const ROUND: (i32, i32) = (419, 41);

pub const FLAMES: [(Burn, i32, i32); 1] = [(Burn::Candle, 285, 46)];
const DESK_FLAME: (i32, i32) = (421, 86);
/// Candles that float by themselves: middle of the wax.
const FLOATING: [(i32, i32); 4] = [(298, 33), (349, 30), (371, 25), (441, 24)];

pub fn back(c: &mut Canvas) {
    masonry(c, AREA, &STONE_TOWER, (17, 9), 5);
    let study = Rect::new(384, 14, 88, 60);
    masonry(
        c,
        study,
        &tones_of(mix(STONE_TOWER.base, PLUM.base, 120)),
        (17, 9),
        8,
    );
    panels(c, Rect::new(384, 72, 88, 25), 15, &PLUM);
    c.rect(279, 90, 100, 7, STONE_TOWER.dark);
    c.hline(279, 90, 100, STONE_TOWER.light);
    flags(c, (279, 384), F, &STONE_TOWER);
    planks(c, (384, 472), F, &WOOD);
    rug(c, (392, 466), F, &PLUM);
    rafters(c);
    star_chart(c, 320, 38);
    shelf_left(c);
    shelf_right(c);
    round_window(c);
    bookcase(c, Rect::new(446, 26, 24, 46), 11, 23);
    vault(c, Rect::new(279, 14, 101, 74), false, &STONE_COLD);
    vault(c, Rect::new(388, 14, 84, 62), false, &STONE_COLD);
    pillar(c, Rect::new(380, 14, 8, 83), &STONE_COLD);
    telescope(c);
    stand(c);
    light_up(
        c,
        AREA,
        [0.50, 0.46, 0.66],
        &[
            lamp(BALL.0, BALL.1, 62, 50, [0.10, 0.38, 0.46]),
            lamp(290, 42, 30, 34, CANDLE),
            lamp(360, 32, 42, 44, CANDLE),
            lamp(441, 30, 50, 60, CANDLE),
            lamp(421, 80, 44, 34, CANDLE),
            lamp(419, 46, 34, 60, MOONSHINE),
        ],
    );
    halo(c, BALL, (46, 40), RUNE_DARK, 0.5);
    circle(c);
    halo(c, ROUND, (30, 30), MOONLIGHT, 0.30);
    moon_view(c);
    ray(
        c,
        Rect::new(ROUND.0 - 10, ROUND.1 + 12, 20, 44),
        -6,
        alpha(MOONLIGHT, 22),
    );
    ray(
        c,
        Rect::new(ROUND.0 - 4, ROUND.1 + 14, 8, 42),
        -6,
        alpha(MOONLIGHT, 16),
    );
    ball(c, 0, false);
    for (x, y) in [(FLAMES[0].1, FLAMES[0].2), DESK_FLAME] {
        halo(c, (x, y - 2), (16, 16), FIRE, 0.36);
    }
    for (x, y) in FLOATING {
        halo(c, (x, y - 6), (16, 16), FIRE, 0.36);
    }
}

fn rafters(c: &mut Canvas) {
    beam(c, Rect::new(279, 17, 101, 5), &TIMBER);
    beam(c, Rect::new(388, 17, 84, 5), &TIMBER);
    // Herbs drying under the beam.
    for (x, t) in [(306, &MOSS), (334, &PLUM), (342, &MOSS), (396, &MOSS)] {
        c.vline(x, 22, 2, PAPER.dark);
        for i in 0..7 {
            let half = [0, 1, 1, 2, 2, 1, 0][i as usize];
            c.hline(
                x - half,
                24 + i,
                2 * half + 1,
                if i % 2 == 0 { t.base } else { t.light },
            );
        }
    }
}

fn star_chart(c: &mut Canvas, x: i32, y: i32) {
    c.disc(x, y, 18, BRASS.dark);
    c.disc(x, y, 17, BRASS.light);
    c.disc(x, y, 16, BRASS.base);
    c.disc(x, y, 14, NAVY.dark);
    c.disc(x, y, 9, shade(NAVY.base, 70));
    c.disc(x, y, 8, NAVY.dark);
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        let (px, py) = (x as f32 + a.cos() * 15.0, y as f32 + a.sin() * 15.0);
        c.set(px.round() as i32, py.round() as i32, BRASS.dark);
    }
    let line = NAVY.light;
    for (a, b) in [
        ((-10, -4), (-5, -8)),
        ((-5, -8), (1, -5)),
        ((1, -5), (7, -9)),
        ((-8, 5), (-3, 9)),
        ((-3, 9), (4, 7)),
        ((4, 7), (10, 3)),
    ] {
        c.line(x + a.0, y + a.1, x + b.0, y + b.1, line);
    }
    for (dx, dy) in [
        (-10, -4),
        (-5, -8),
        (1, -5),
        (7, -9),
        (-8, 5),
        (-3, 9),
        (4, 7),
        (10, 3),
    ] {
        c.rect(x + dx, y + dy, 2, 2, BRASS.light);
    }
}

fn plank(c: &mut Canvas, x: i32, y: i32, w: i32) {
    c.rect(x, y, w, 2, WOOD.base);
    c.hline(x, y, w, OAK.base);
    c.hline(x, y + 2, w, shade(STONE_TOWER.dark, 70));
    for bx in [x + 3, x + w - 5] {
        c.rect(bx, y + 2, 2, 3, BRASS.dark);
    }
}

fn shelf_left(c: &mut Canvas) {
    plank(c, 281, 53, 24);
    candle(c, 285, 53, 7);
    // A skull that keeps the page open, and an hourglass.
    c.rect(290, 46, 6, 5, BONE.base);
    c.hline(291, 45, 4, BONE.light);
    c.rect(291, 51, 4, 2, BONE.base);
    c.rect(291, 48, 1, 2, IRON.dark);
    c.rect(294, 48, 1, 2, IRON.dark);
    c.hline(299, 45, 5, BRASS.base);
    c.hline(299, 52, 5, BRASS.base);
    c.rect(300, 46, 3, 2, STEEL.light);
    c.set(301, 48, BRASS.light);
    c.set(301, 49, BRASS.light);
    c.rect(300, 50, 3, 2, OAK.light);
}

fn shelf_right(c: &mut Canvas) {
    plank(c, 341, 50, 38);
    flask(c, 343, 50, rgb(0xD0486A));
    bottle(c, 350, 50, rgb(0x4FA06A));
    bottle(c, 354, 50, rgb(0xC9903A));
    flask(c, 359, 50, rgb(0x5F86D8));
    books(c, (366, 377), 50, 9, 5);
}

fn round_window(c: &mut Canvas) {
    let (x, y) = ROUND;
    c.disc(x, y, 19, STONE_COLD.dark);
    c.disc(x, y, 18, STONE_COLD.light);
    c.disc(x, y, 17, STONE_COLD.base);
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0 + 0.26;
        let (px, py) = (x as f32 + a.cos() * 17.0, y as f32 + a.sin() * 17.0);
        c.set(px.round() as i32, py.round() as i32, STONE_COLD.dark);
    }
}

/// The view out of the round window; shines by itself.
fn moon_view(c: &mut Canvas) {
    let (x, y) = ROUND;
    let r = Rect::new(x - 15, y - 15, 31, 31);
    let mut sky = Canvas::new(31, 31);
    sky.disc(15, 15, 15, SKY[4]);
    for py in 0..31 {
        for px in 0..31 {
            if sky.get(px, py) == 0 {
                continue;
            }
            let color = match py {
                0..8 => SKY[2],
                8..16 => SKY[3],
                16..23 => SKY[4],
                _ => SKY[5],
            };
            sky.set(px, py, color);
            let hill = 24 - (px * 5 % 17).min(6) / 2 - i32::from(px > 18) * 2;
            if py > hill {
                sky.set(px, py, PEAK_NEAR);
            }
        }
    }
    let ring = alpha(MOONLIGHT, 50);
    sky.within(Rect::new(0, 0, 31, 31), |c| {
        c.disc(18, 12, 10, ring);
        c.disc(18, 12, 7, MOON);
        c.disc(20, 14, 2, MOON_DARK);
        c.disc(15, 10, 1, MOON_DARK);
        c.rect(16, 15, 2, 2, MOON_DARK);
        for (sx, sy) in [(5, 9), (8, 5), (4, 17), (27, 19), (9, 19)] {
            c.set(sx, sy, STAR);
        }
    });
    for py in 0..31 {
        for px in 0..31 {
            let (dx, dy) = (px - 15, py - 15);
            if dx * dx + dy * dy <= 15 * 15 {
                c.set(r.x + px, r.y + py, sky.get(px, py));
            }
        }
    }
    let lead = shade(STONE_COLD.dark, 130);
    c.vline(x, y - 15, 31, lead);
    c.hline(x - 15, y, 31, lead);
}

/// A brass telescope on three legs that looks at the moon.
fn telescope(c: &mut Canvas) {
    outlined(c, Rect::new(444, 58, 28, 39), |c| {
        for i in 0..17 {
            let y = 1 + i * 13 / 16;
            let thick = if i < 6 { 5 } else { 4 };
            c.rect(1 + i, y, 1, thick, BRASS.base);
            c.set(1 + i, y, BRASS.light);
            c.set(1 + i, y + thick - 1, BRASS.dark);
        }
        for i in 0..6 {
            c.rect(18 + i, 15 + i * 13 / 16, 1, 3, OAK.dark);
        }
        for x in [1, 6, 14] {
            c.rect(x, x * 13 / 16, 1, 6, BRASS.dark);
        }
        c.rect(12, 14, 3, 5, IRON.base);
        c.line(13, 19, 6, 38, WOOD.base);
        c.line(14, 19, 7, 38, WOOD.dark);
        c.line(13, 19, 20, 38, WOOD.base);
        c.line(14, 19, 21, 38, WOOD.dark);
        c.vline(13, 19, 17, OAK.dark);
    });
}

fn stand(c: &mut Canvas) {
    let (x, _) = BALL;
    outlined(c, Rect::new(x - 11, 79, 23, 19), |c| {
        c.rect(3, 0, 17, 3, BRASS.base);
        c.hline(3, 0, 17, BRASS.light);
        c.rect(1, 0, 3, 5, BRASS.light);
        c.rect(19, 0, 3, 5, BRASS.dark);
        c.rect(7, 3, 9, 3, BRASS.dark);
        c.rect(8, 6, 7, 8, STONE_COLD.base);
        c.vline(8, 6, 8, STONE_COLD.light);
        c.rect(13, 6, 2, 8, STONE_COLD.dark);
        c.rect(4, 14, 15, 2, STONE_COLD.light);
        c.rect(1, 16, 21, 3, STONE_COLD.base);
        c.hline(1, 18, 21, STONE_COLD.dark);
    });
}

/// Runes on the floor around the ball.
fn circle(c: &mut Canvas) {
    let (x, _) = BALL;
    c.hline(x - 26, F - 1, 12, RUNE_DARK);
    c.hline(x + 15, F - 1, 12, RUNE_DARK);
    c.hline(x - 22, F + 1, 45, RUNE_DARK);
    for dx in [-19, -11, -3, 5, 13] {
        c.rect(x + dx, F, 3, 1, RUNE);
        c.set(x + dx + 1, F - 1, RUNE);
    }
}

/// The crystal ball; `busy` makes the mist inside turn.
fn ball(c: &mut Canvas, k: i32, busy: bool) {
    let (x, y) = BALL;
    let deep = rgb(0x24407F);
    outlined(c, Rect::new(x - 10, y - 10, 21, 21), |c| {
        c.disc(10, 10, 10, rgb(0x3C78BC));
        c.disc(11, 11, 8, deep);
        c.disc(9, 9, 7, rgb(0x3565AC));
        let turn = k as f32 * std::f32::consts::TAU / 12.0;
        let arms = if busy { 3 } else { 2 };
        for arm in 0..arms {
            for i in 0..14 {
                let a = turn + arm as f32 * std::f32::consts::TAU / arms as f32 + i as f32 * 0.24;
                let r = 1.0 + i as f32 * 0.52;
                let (px, py) = (10.0 + a.cos() * r, 10.0 + a.sin() * r * 0.85);
                let color = match (busy, i) {
                    (true, 0..5) => RUNE_WHITE,
                    (true, 5..10) => RUNE,
                    (_, 0..4) => RUNE,
                    _ => rgb(0x4FA3D8),
                };
                c.rect(px as i32, py as i32, if i < 9 { 2 } else { 1 }, 1, color);
            }
        }
        c.rect(5, 3, 4, 2, RUNE_WHITE);
        c.rect(4, 5, 2, 2, RUNE_WHITE);
        c.set(15, 16, RUNE);
        c.set(16, 15, RUNE);
    });
}

const OWL: [[&str; 12]; 2] = [
    [
        "t.......t",
        "tt.ttt.tt",
        "tttttttt.",
        "twwtwwtt.",
        "tkwtkwtt.",
        "twwywwttd",
        ".ttyttttd",
        "tffffttdd",
        "tfdffdtdd",
        ".ffdfftd.",
        "..ffftdd.",
        "..y.y.d..",
    ],
    [
        "t.......t",
        "tt.ttt.tt",
        "tttttttt.",
        "ttttttttt",
        "tddtddtt.",
        "tttyttttd",
        ".ttyttttd",
        "tffffttdd",
        "tfdffdtdd",
        ".ffdfftd.",
        "..ffftdd.",
        "..y.y.d..",
    ],
];

/// The advisor's owl on a hanging ring; it blinks.
fn owl(c: &mut Canvas, time: f32) {
    let x = 397;
    chain(c, x, 22, 34);
    c.hline(x - 6, 48, 13, BRASS.base);
    c.vline(x - 6, 38, 10, BRASS.dark);
    c.vline(x + 6, 38, 10, BRASS.dark);
    c.line(x - 6, 38, x, 33, BRASS.dark);
    c.line(x + 6, 38, x, 33, BRASS.dark);
    let shut = step(time, 6.0) % 27 == 0;
    let colors = [
        ('t', rgb(0x9A7FB8)),
        ('d', rgb(0x6A5490)),
        ('f', rgb(0xD9C7DC)),
        ('w', rgb(0xFFE9A8)),
        ('k', rgb(0x2A1E40)),
        ('y', rgb(0xF0A93C)),
    ];
    outlined(c, Rect::new(x - 5, 36, 9, 12), |c| {
        c.sprite(&OWL[usize::from(shut)], &colors, 0, 0, false);
    });
}

pub fn front(c: &mut Canvas) {
    let (x, y) = (417, F - 5);
    outlined(c, Rect::new(x, y - 8, 39, 17), |c| {
        // Things at both ends, the middle stays free for the face behind.
        c.rect(0, 4, 8, 2, WINE.base);
        c.hline(0, 4, 8, WINE.light);
        c.rect(1, 6, 8, 2, NAVY.base);
        c.hline(1, 6, 8, NAVY.light);
        c.rect(3, 1, 3, 3, WAX.base);
        c.vline(5, 1, 3, WAX.dark);
        c.rect(30, 6, 7, 2, PAPER.base);
        c.rect(31, 3, 3, 3, NAVY.base);
        c.line(33, 3, 37, 0, PAPER.light);
        c.line(34, 3, 38, 0, PAPER.base);
        // The desk.
        c.rect(0, 8, 39, 3, OAK.base);
        c.hline(0, 8, 39, OAK.light);
        c.hline(0, 10, 39, WOOD.dark);
        c.rect(1, 11, 37, 6, WOOD.base);
        for x in [3, 15, 27] {
            c.rect(x, 12, 9, 4, WOOD.dark);
            c.rect(x + 1, 13, 8, 3, mix(WOOD.base, WOOD.light, 90));
        }
        sign_plate(c, 18, 12);
        c.rect(1, 16, 5, 1, WOOD.dark);
        c.rect(33, 16, 5, 1, WOOD.dark);
    });
    light_up(
        c,
        Rect::new(x - 1, y - 9, 42, 20),
        [0.92, 0.84, 0.92],
        &[lamp(421, 82, 34, 26, CANDLE)],
    );
}

fn sign_plate(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x, y + 1, 3, 3, BRASS.light);
    c.set(x + 1, y, BRASS.light);
    c.set(x + 2, y + 3, BRASS.dark);
}

fn anyone_browses(stage: &Stage) -> bool {
    stage
        .actors
        .iter()
        .any(|a| a.place == Place::Browse && a.act == Act::Work)
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    if anyone_browses(stage) {
        ball(c, step(time, 6.0), true);
    } else {
        ball(c, step(time, 1.0), false);
    }
    owl(c, time);
    for (i, (x, y)) in FLOATING.into_iter().enumerate() {
        let bob = [0, 0, 1, 1][(step(time, 1.0) + i as i32).rem_euclid(4) as usize];
        let y = y + bob;
        c.rect(x - 1, y - 3, 3, 6, WAX.base);
        c.vline(x - 1, y - 3, 6, WAX.light);
        c.vline(x + 1, y - 2, 6, WAX.dark);
        burn(c, Burn::Candle, (x, y - 4), time);
    }
}

pub fn air(c: &mut Canvas, stage: &Stage, time: f32) {
    burn_in_front(c, stage, DESK_FLAME, F, time);
    if !anyone_browses(stage) {
        return;
    }
    // Sparks of far places rise from the ball.
    for i in 0..5 {
        let t = (step(time, 6.0) + i * 7) % 20;
        let x = BALL.0 + [-9, 6, -3, 11, 1][i as usize] + t % 3 - 1;
        let color: Color = if t < 12 { RUNE_WHITE } else { alpha(RUNE, 140) };
        c.set(x, BALL.1 - 8 - t, color);
    }
}

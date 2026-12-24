//! Middle right: the scriptorium. Six slanted desks under tall windows full of moonlight.

use guild_core::layout::{Place, spots};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade};

use crate::colors::*;
use crate::furniture::*;
use crate::library::night_glass;
use crate::paint::*;

const F: i32 = 194;
const AREA: Rect = Rect::new(279, 108, 193, 89);
const WINDOWS: [Rect; 3] = [
    Rect::new(301, 120, 25, 50),
    Rect::new(361, 120, 25, 50),
    Rect::new(421, 120, 25, 50),
];

pub fn back(c: &mut Canvas) {
    masonry(c, AREA, &STONE_COLD, (18, 9), 33);
    c.rect(279, 176, 193, 15, STONE_COLD.dark);
    c.hline(279, 176, 193, STONE_COLD.light);
    c.hline(279, 178, 193, shade(STONE_COLD.dark, 60));
    planks(c, (279, 472), F, &TIMBER);
    for r in WINDOWS {
        window_frame(c, r, true, &STONE);
    }
    for x in [283, 343, 403] {
        vault(c, Rect::new(x, 108, 60, 50), true, &STONE);
    }
    vault(c, Rect::new(463, 108, 60, 50), true, &STONE);
    for x in [279, 340, 400, 460] {
        pillar(c, Rect::new(x, 108, 7, 83), &STONE);
    }
    for (i, s) in spots(Place::Write).iter().enumerate() {
        chair(c, s.x, craft(i).cloth);
        outlined(c, Rect::new(s.x + 7, F - 20, 9, 14), craft(i).tool);
    }
    light_up(
        c,
        AREA,
        [0.50, 0.50, 0.68],
        &[
            lamp(343, 142, 44, 50, CANDLE),
            lamp(403, 142, 44, 50, CANDLE),
            lamp(284, 142, 30, 50, CANDLE),
            lamp(463, 142, 34, 50, CANDLE),
            lamp(313, 150, 26, 60, MOONSHINE),
            lamp(373, 150, 26, 60, MOONSHINE),
            lamp(433, 150, 26, 60, MOONSHINE),
        ],
    );
    rune(c, spots(Place::Write)[3].x, false);
    for (i, r) in WINDOWS.into_iter().enumerate() {
        if i == 1 {
            stained(c, r);
        } else {
            night_glass(c, r, true);
        }
        // Moonlight on the floor.
        ray(
            c,
            Rect::new(r.x + 8, F - 4, r.w, 7),
            10,
            alpha(MOONLIGHT, 60),
        );
    }
    for x in [343, 403, 463] {
        lantern(c, x, 118, 138);
        halo(c, (x, 138), (30, 30), FIRE, 0.42);
    }
}

/// What one scribe works on: the colour of the desk and the ink, and the magic of the
/// candle. Six people, six crafts.
struct Craft {
    cloth: &'static Tones,
    ink: Color,
    fire: Fire,
    /// Painted on the front of the desk.
    emblem: [&'static str; 6],
    /// Stands at the back of the desk, beside the scribe.
    tool: fn(&mut Canvas),
}

const CRAFTS: [Craft; 6] = [
    // Letters with gold and red.
    Craft {
        cloth: &WINE,
        ink: rgb(0xE24A5C),
        fire: [rgb(0xC23A62), rgb(0xF06C84), rgb(0xFFB0A8), rgb(0xFFF0E4)],
        emblem: ["...gg", "..ggg", ".gggg", ".ggg.", "gg...", "g...."],
        tool: quill_stand,
    },
    // Maps.
    Craft {
        cloth: &TEAL,
        ink: rgb(0x2FA7A0),
        fire: [rgb(0x24859A), rgb(0x42C2C0), rgb(0x9CF0D8), rgb(0xEAFFF4)],
        emblem: ["..g..", "..g..", "ggggg", ".ggg.", ".g.g.", "g...g"],
        tool: small_globe,
    },
    // Herbs.
    Craft {
        cloth: &MOSS,
        ink: rgb(0x4FA64E),
        fire: [rgb(0x3C9A4C), rgb(0x7CD45A), rgb(0xCDF58A), rgb(0xF8FFDC)],
        emblem: [".g.g.", "ggggg", "ggggg", "..g..", "..g..", ".gg.."],
        tool: herb_pot,
    },
    // Runes.
    Craft {
        cloth: &NAVY,
        ink: rgb(0x4C7CF0),
        fire: [rgb(0x3A5CD0), rgb(0x5C94F8), rgb(0xA8D4FF), rgb(0xF0FAFF)],
        emblem: ["g...g", "gg..g", "g.g.g", "g..gg", "g...g", "g...g"],
        tool: rune_stone,
    },
    // Bindings with a lock and its key.
    Craft {
        cloth: &PLUM,
        ink: rgb(0xA86AE0),
        fire: [rgb(0x7E46C0), rgb(0xB47CF0), rgb(0xE0BCFF), rgb(0xFBF0FF)],
        emblem: [".ggg.", ".g.g.", ".ggg.", "..g..", "..gg.", "..gg."],
        tool: tall_books,
    },
    // The accounts of the guild.
    Craft {
        cloth: &OCHRE,
        ink: rgb(0xD08A28),
        fire: [FIRE_RED, FIRE, FIRE_YELLOW, FIRE_WHITE],
        emblem: [".ggg.", "g...g", "g.g.g", "g.g.g", "g...g", ".ggg."],
        tool: scales,
    },
];

fn craft(i: usize) -> &'static Craft {
    &CRAFTS[i % CRAFTS.len()]
}

// The tools are drawn in a box 9 wide and 14 high; the desk hides the lowest rows.

fn quill_stand(c: &mut Canvas) {
    for (x, y, w) in [(6, 0, 2), (5, 1, 3), (4, 2, 3), (4, 3, 2), (3, 4, 2)] {
        c.hline(x, y, w, PAPER.light);
    }
    c.line(3, 6, 6, 1, PAPER.dark);
    c.rect(1, 7, 6, 7, WINE.base);
    c.vline(1, 7, 7, WINE.light);
    c.hline(2, 6, 4, BRASS.light);
}

fn small_globe(c: &mut Canvas) {
    c.disc(4, 4, 4, NAVY.base);
    c.disc(3, 3, 2, NAVY.light);
    for (x, y, w) in [(3, 1, 3), (2, 2, 3), (5, 4, 3), (5, 5, 2), (2, 6, 2)] {
        c.hline(x, y, w, MOSS.light);
    }
    c.rect(3, 9, 3, 2, BRASS.base);
    c.rect(1, 11, 7, 3, BRASS.base);
    c.hline(1, 11, 7, BRASS.light);
}

fn herb_pot(c: &mut Canvas) {
    for (x, y, w) in [
        (3, 0, 3),
        (1, 1, 3),
        (5, 2, 4),
        (0, 3, 3),
        (3, 3, 3),
        (6, 4, 3),
    ] {
        c.rect(x, y, w, 2, MOSS.light);
        c.hline(x + 1, y + 1, w - 1, MOSS.base);
    }
    c.vline(4, 4, 4, MOSS.dark);
    c.rect(1, 8, 7, 6, BRICK.base);
    c.hline(1, 8, 7, BRICK.light);
    c.rect(6, 9, 2, 5, BRICK.dark);
}

fn rune_stone(c: &mut Canvas) {
    for (i, w) in [3, 5, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7]
        .into_iter()
        .enumerate()
    {
        c.hline(4 - w / 2, i as i32, w, STONE_COLD.base);
        c.set(4 - w / 2, i as i32, STONE_COLD.light);
        c.set(4 + w / 2, i as i32, STONE_COLD.dark);
    }
}

fn tall_books(c: &mut Canvas) {
    for (x, w, top, t) in [(0, 3, 1, &WINE), (3, 3, 3, &TEAL), (6, 3, 0, &OCHRE)] {
        c.rect(x, top, w, 14 - top, t.base);
        c.vline(x, top, 14 - top, t.light);
        c.vline(x + w - 1, top, 14 - top, t.dark);
        c.hline(x, top + 2, w, BRASS.light);
    }
}

fn scales(c: &mut Canvas) {
    c.vline(4, 1, 13, BRASS.base);
    c.hline(0, 2, 9, BRASS.light);
    c.set(4, 0, BRASS.light);
    for x in [0, 6] {
        let low = i32::from(x == 0);
        c.vline(x + 1, 3, 3 + low, BRASS.dark);
        c.hline(x, 6 + low, 3, BRASS.light);
        c.hline(
            x,
            5 + low,
            3,
            if x == 0 { BRASS.light } else { STEEL.light },
        );
    }
    c.rect(2, 11, 5, 3, BRASS.dark);
}

/// The rune that glows on the stone of the fourth desk.
const RUNE_AT: (i32, i32) = (10, 15);

/// The guild's sign in coloured glass.
fn stained(c: &mut Canvas, r: Rect) {
    let lead = shade(NAVY.dark, 140);
    let (cx, cy) = (r.x + r.w / 2, r.y + 26);
    for (y, x, w) in arch(r, true) {
        for px in x..x + w {
            let (dx, dy) = (px - cx, y - cy);
            let d2 = dx * dx + dy * dy;
            let color = if d2 <= 9 * 9 {
                if d2 >= 8 * 8 { lead } else { rgb(0x2F5FA8) }
            } else if dx == 0 || dy == 0 || dx.abs() == dy.abs() {
                lead
            } else {
                match (dx.abs() > dy.abs(), dx > 0, dy > 0) {
                    (true, false, _) => rgb(0xC4485A),
                    (true, true, _) => rgb(0xB03D62),
                    (false, _, false) => rgb(0xE0A544),
                    (false, _, true) => rgb(0x3F9A86),
                }
            };
            // Panes: a little lighter to the upper left.
            let color = if color != lead && (dx + 40) % 7 == 0 {
                mix(color, FIRE_WHITE, 70)
            } else {
                color
            };
            c.set(px, y, color);
        }
    }
    sign(c, cx, cy - 5, FIRE_WHITE);
    c.rect(r.x, r.bottom() - 7, r.w, 1, lead);
    for i in 0..r.w {
        let color: Color = if i / 4 % 2 == 0 {
            rgb(0x3F6FC0)
        } else {
            rgb(0x9468C2)
        };
        c.vline(
            r.x + i,
            r.bottom() - 6,
            6,
            if i % 4 == 0 { lead } else { color },
        );
    }
}

pub fn front(c: &mut Canvas) {
    for (i, s) in spots(Place::Write).iter().enumerate() {
        desk(c, s.x, craft(i));
    }
    light_up(
        c,
        Rect::new(279, 174, 193, 28),
        [0.84, 0.80, 0.92],
        &[
            lamp(343, 166, 40, 50, CANDLE),
            lamp(403, 166, 40, 50, CANDLE),
            lamp(463, 166, 40, 50, CANDLE),
        ],
    );
}

/// Row of the slanted top at a distance from the left edge of a desk. Behind the middle
/// is the face of the scribe, so the desk rises only to the right of it.
fn slope(dx: i32) -> i32 {
    13 - (dx * 5 / 26)
}

/// The candle of a desk: its wick. It burns while somebody writes.
fn wick(x: i32) -> (i32, i32) {
    (x - 11, F - 11)
}

fn desk(c: &mut Canvas, x: i32, craft: &Craft) {
    let t = craft.cloth;
    // Row 16 is the floor line.
    outlined(c, Rect::new(x - 13, F - 16, 27, 20), |c| {
        // The candle has the colour of the ink.
        c.rect(1, 6, 3, 8, mix(craft.fire[2], WAX.base, 90));
        c.vline(1, 6, 8, mix(craft.fire[3], WAX.light, 90));
        c.vline(3, 6, 8, mix(craft.fire[1], WAX.dark, 90));
        c.hline(0, 12, 5, BRASS.light);
        for dx in 0..27 {
            let y = slope(dx);
            c.vline(dx, y, 20 - y, WOOD.base);
            c.rect(dx, y, 1, 2, OAK.base);
            c.set(dx, y, OAK.light);
            c.set(dx, y + 2, WOOD.dark);
            // The painted front between two posts.
            if (3..24).contains(&dx) {
                c.vline(dx, y + 3, 16 - y, t.base);
                c.set(dx, y + 3, t.light);
                c.set(dx, 18, t.dark);
                if dx == 3 {
                    c.vline(dx, y + 3, 16 - y, t.light);
                }
            }
        }
        for (x, y) in [(7, 17), (10, 17), (5, 17)] {
            c.set(x, y, BRASS.base);
        }
        // Gold does not show on gold.
        let gold = if t.base == OCHRE.base {
            WINE.dark
        } else {
            BRASS.light
        };
        c.sprite(&craft.emblem, &[('g', gold)], 16, 12, false);
        // The sheet on the slope.
        for dx in 7..21 {
            c.set(dx, slope(dx), PAPER.light);
            c.set(dx, slope(dx) + 1, PAPER.base);
        }
        for dx in 7..12 {
            c.set(dx, slope(dx) + 1, mix(PAPER.base, craft.ink, 170));
        }
        c.vline(0, 14, 6, WOOD.light);
        c.vline(26, 9, 11, WOOD.dark);
    });
}

/// The back of a chair: hidden by its scribe, it fills an empty place.
fn chair(c: &mut Canvas, x: i32, t: &Tones) {
    outlined(c, Rect::new(x - 7, F - 22, 15, 20), |c| {
        c.soft_rect(Rect::new(0, 1, 15, 17), WOOD.base);
        c.hline(1, 1, 13, WOOD.light);
        c.vline(0, 2, 18, WOOD.light);
        c.vline(14, 2, 18, WOOD.dark);
        for dx in [0, 12] {
            c.rect(dx, 0, 3, 2, OAK.light);
        }
        c.soft_rect(Rect::new(2, 3, 11, 14), t.base);
        c.hline(3, 3, 9, t.light);
        c.vline(2, 4, 12, t.light);
        c.vline(12, 4, 12, t.dark);
        for (dx, dy) in [(5, 6), (9, 6), (7, 9)] {
            c.set(dx, dy, t.dark);
        }
    });
}

/// Everybody writes in a light and an ink of their own.
fn desk_lights(c: &mut Canvas, stage: &Stage, time: f32) {
    let desks = spots(Place::Write);
    let mut taken = [false; CRAFTS.len()];
    for a in &stage.actors {
        if a.place != Place::Write || a.index >= desks.len() {
            continue;
        }
        taken[a.index % CRAFTS.len()] = true;
        if a.act != Act::Work {
            continue;
        }
        let (x, own) = (desks[a.index].x, craft(a.index));
        let at = wick(x);
        if is_covered(stage, at, F) {
            continue;
        }
        c.glow(at.0, at.1 - 2, 10, own.fire[1], 34);
        burn_magic(c, at, time, &own.fire);
        // The line grows letter by letter, then the next one begins.
        let long = (step(time, 3.0) + a.index as i32 * 5) % 14;
        for dx in 7..7 + long {
            if dx % 4 != 2 {
                c.set(x - 13 + dx, F - 16 + slope(dx), own.ink);
            }
        }
        if own.cloth.base == NAVY.base {
            rune(c, x, step(time, 2.0) % 2 == 0);
        }
    }
    let last = desks.len() - 1;
    if !taken[last] {
        ghost_quill(c, desks[last].x, time);
    }
}

fn rune(c: &mut Canvas, x: i32, bright: bool) {
    let color = if bright { RUNE_WHITE } else { RUNE };
    let (x, y) = (x + RUNE_AT.0, F - RUNE_AT.1);
    c.vline(x, y - 2, 6, color);
    c.set(x + 1, y - 1, color);
    c.set(x + 2, y, color);
    c.set(x + 1, y + 1, color);
}

/// The accounts write themselves when nobody has the time for them.
fn ghost_quill(c: &mut Canvas, x: i32, time: f32) {
    let k = step(time, 2.0) % 12;
    // It writes nine letters, dips into the air and comes back.
    let (dx, up) = match k {
        0..9 => (k, i32::from(k % 2 == 0)),
        9 => (6, 3),
        10 => (3, 4),
        _ => (1, 2),
    };
    let (x, y) = (x - 5 + dx, F - 5 - (dx + 1) / 5 - up);
    for (i, w) in [(6, 2), (5, 3), (4, 3), (3, 3), (2, 2)] {
        c.hline(x + i, y - 2 - i, w, PAPER.light);
    }
    c.line(x, y, x + 6, y - 7, PAPER.dark);
}

/// Moonbeams with dust.
pub fn air(c: &mut Canvas, stage: &Stage, time: f32) {
    desk_lights(c, stage, time);
    for (i, r) in WINDOWS.into_iter().enumerate() {
        let beam = alpha(if i == 1 { rgb(0xFFD9C0) } else { MOONLIGHT }, 20);
        ray(c, Rect::new(r.x + 2, r.y + 20, r.w - 8, 52), 7, beam);
        ray(c, Rect::new(r.x + 6, r.y + 24, 8, 48), 7, beam);
        for k in 0..3 {
            let t = (step(time, 2.0) + k * 17 + i as i32 * 9).rem_euclid(48);
            let x = r.x + 6 + k * 6 + t * 7 / 16 + pick(t / 6, k, 3);
            c.set(x, r.y + 22 + t, alpha(MOONLIGHT, 130));
        }
    }
}

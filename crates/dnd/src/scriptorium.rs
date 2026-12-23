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
    for s in spots(Place::Write) {
        chair(c, s.x);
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
        desk(c, s.x, i as i32);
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

fn desk(c: &mut Canvas, x: i32, kind: i32) {
    // Row 16 is the floor line.
    outlined(c, Rect::new(x - 13, F - 16, 27, 20), |c| {
        on_top(c, kind);
        for dx in 0..27 {
            let y = slope(dx);
            c.vline(dx, y, 20 - y, WOOD.base);
            c.rect(dx, y, 1, 2, OAK.base);
            c.set(dx, y, OAK.light);
            c.set(dx, y + 2, WOOD.dark);
        }
        // The sheet on the slope, written half way down.
        for dx in 7..21 {
            c.set(dx, slope(dx), PAPER.light);
            c.set(dx, slope(dx) + 1, PAPER.base);
        }
        // An open shelf with what this scribe needs.
        c.rect(3, 15, 21, 4, shade(WOOD.dark, 90));
        c.hline(3, 15, 21, shade(WOOD.dark, 130));
        match kind % 3 {
            0 => books(c, (4, 23), 19, 4, 40 + kind),
            1 => {
                for i in 0..4 {
                    c.rect(4 + i * 5, 16, 4, 3, PAPER.base);
                    c.hline(4 + i * 5, 16, 3, PAPER.light);
                    c.rect(5 + i * 5, 17, 2, 1, PAPER.dark);
                }
            }
            _ => {
                c.rect(4, 17, 8, 2, WINE.base);
                c.hline(4, 17, 8, WINE.light);
                c.rect(5, 15, 7, 2, MOSS.base);
                c.hline(5, 15, 7, MOSS.light);
                books(c, (14, 23), 19, 4, 50);
            }
        }
        c.vline(0, 14, 6, WOOD.light);
        c.vline(26, 9, 11, WOOD.dark);
    });
}

/// A candle on the left end of a desk; ink, a scroll or books on the right one, low
/// enough to leave the scribe's quill in sight.
fn on_top(c: &mut Canvas, kind: i32) {
    c.rect(1, 6, 3, 8, WAX.base);
    c.vline(1, 6, 8, WAX.light);
    c.vline(3, 6, 8, WAX.dark);
    c.hline(0, 12, 5, BRASS.light);
    match kind % 3 {
        0 => {
            c.rect(22, 6, 4, 3, NAVY.base);
            c.hline(22, 6, 4, NAVY.light);
            c.rect(23, 5, 2, 1, BRASS.base);
        }
        1 => {
            c.rect(20, 6, 7, 3, PAPER.base);
            c.hline(20, 6, 7, PAPER.light);
            c.rect(23, 6, 1, 3, FIRE_RED);
            c.set(26, 7, PAPER.dark);
        }
        _ => {
            c.rect(20, 7, 7, 2, MOSS.base);
            c.hline(20, 7, 7, MOSS.light);
            c.rect(21, 5, 5, 2, WINE.base);
            c.hline(21, 5, 5, WINE.light);
        }
    }
}

/// The back of a chair: hidden by its scribe, it fills an empty place.
fn chair(c: &mut Canvas, x: i32) {
    outlined(c, Rect::new(x - 6, F - 20, 13, 18), |c| {
        for dx in [0, 11] {
            c.rect(dx, 0, 2, 18, WOOD.base);
            c.vline(dx, 0, 18, WOOD.light);
        }
        for (y, h) in [(2, 4), (9, 3)] {
            c.rect(2, y, 9, h, WOOD.base);
            c.hline(2, y, 9, WOOD.light);
            c.hline(2, y + h - 1, 9, WOOD.dark);
        }
        c.rect(1, 15, 11, 2, WOOD.dark);
    });
}

/// A small light at every desk where somebody writes.
fn desk_lights(c: &mut Canvas, stage: &Stage, time: f32) {
    let desks = spots(Place::Write);
    for a in &stage.actors {
        if a.place != Place::Write || a.act != Act::Work || a.index >= desks.len() {
            continue;
        }
        let at = wick(desks[a.index].x);
        c.glow(at.0, at.1 - 2, 8, FIRE, 30);
        burn_in_front(c, stage, at, F, time);
    }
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

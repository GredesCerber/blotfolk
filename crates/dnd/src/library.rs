//! Top left: the library. Reading on the settles, searching at the scroll racks.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, alpha, mix, shade};

use crate::colors::*;
use crate::furniture::*;
use crate::paint::*;

const F: i32 = 100;
const AREA: Rect = Rect::new(8, 14, 194, 89);
const WINDOW: Rect = Rect::new(75, 32, 21, 38);

pub const FLAMES: [(Burn, i32, i32); 2] = [(Burn::Candle, 72, 80), (Burn::Candle, 173, 74)];

pub fn back(c: &mut Canvas) {
    c.fill(AREA, shade(TIMBER.dark, 40));
    bookcase(c, Rect::new(12, 22, 52, 55), 13, 41);
    bookcase(c, Rect::new(108, 22, 40, 55), 13, 7);
    scroll_rack(c, Rect::new(157, 22, 41, 55));
    // Cupboards under the shelves: a calm background for those who read.
    panels(c, Rect::new(8, 77, 194, 20), 16, &TIMBER);
    window(c);
    for (x, w) in [(12, 52), (108, 40), (157, 41)] {
        vault(c, Rect::new(x, 14, w, 40), false, &STONE_WARM);
    }
    for (x, w) in [(8, 4), (64, 5), (103, 5), (148, 9), (198, 4)] {
        pillar(c, Rect::new(x, 14, w, 83), &STONE_WARM);
    }
    planks(c, (8, 202), F, &WOOD);
    rug(c, (18, 126), F, &WINE);
    settle(c, 20, 47, &WINE);
    settle(c, 77, 47, &MOSS);
    side_table(c);
    globe(c, 131);
    ladder(c);
    map_chest(c);
    light_up(
        c,
        AREA,
        [0.50, 0.44, 0.58],
        &[
            lamp(66, 48, 62, 54, CANDLE),
            lamp(105, 48, 62, 54, CANDLE),
            lamp(173, 70, 46, 46, CANDLE),
            lamp(24, 60, 34, 34, CANDLE),
            lamp(85, 60, 26, 44, [0.10, 0.16, 0.34]),
        ],
    );
    night_glass(c, WINDOW, false);
    ray(
        c,
        Rect::new(WINDOW.x + 3, WINDOW.y + 12, WINDOW.w - 4, 52),
        7,
        alpha(MOONLIGHT, 20),
    );
    lantern(c, 66, 18, 44);
    lantern(c, 105, 18, 44);
    for (x, y) in [(66, 44), (105, 44)] {
        halo(c, (x, y), (24, 24), FIRE, 0.42);
    }
    for (_, x, y) in FLAMES {
        halo(c, (x, y - 2), (16, 16), FIRE, 0.36);
    }
}

fn window(c: &mut Canvas) {
    c.rect(69, 14, 34, 64, STONE_WARM.base);
    masonry(c, Rect::new(69, 26, 34, 52), &STONE_WARM, (11, 7), 12);
    window_frame(c, WINDOW, false, &STONE_WARM);
}

/// Night sky behind leaded panes; painted after the light, for it shines by itself.
pub fn night_glass(c: &mut Canvas, r: Rect, pointed: bool) {
    let lead = shade(NAVY.dark, 120);
    for (y, x, w) in arch(r, pointed) {
        let t = (y - r.y) * 4 / r.h;
        let sky = [SKY[3], SKY[4], SKY[5], SKY[6]][t.clamp(0, 3) as usize];
        c.hline(x, y, w, sky);
        for px in x..x + w {
            let (dx, dy) = (px - r.x, y - r.y);
            if (dx + dy).rem_euclid(8) == 0 || (dx - dy).rem_euclid(8) == 0 {
                c.set(px, y, mix(sky, lead, 150));
            } else if (dx / 4 + dy / 4) % 5 == 1 {
                c.set(px, y, mix(sky, MOONLIGHT, 70));
            }
        }
    }
    c.vline(r.x + r.w / 2, r.y, r.h, lead);
    c.hline(r.x, r.y + r.h / 2, r.w, lead);
}

fn scroll_rack(c: &mut Canvas, r: Rect) {
    c.fill(r, shade(TIMBER.dark, 90));
    let (w, h) = (10, 9);
    for row in 0..6 {
        for col in 0..4 {
            let (x, y) = (r.x + 1 + col * w, r.y + 1 + row * h);
            let many = 1 + pick(col + row * 7, 3, 3);
            for k in 0..many {
                // Round ends of rolled scrolls lying on each other.
                let (sx, sy) = [(1, 5), (5, 5), (3, 1)][k as usize];
                let t = if pick(row * 5 + col + k, 4, 5) == 0 {
                    &OAK
                } else {
                    &PAPER
                };
                c.soft_rect(Rect::new(x + sx, y + sy, 4, 4), t.base);
                c.hline(x + sx + 1, y + sy, 2, t.light);
                c.set(x + sx, y + sy + 1, t.light);
                c.rect(x + sx + 1, y + sy + 1, 2, 2, t.dark);
                c.set(x + sx + 1, y + sy + 1, shade(t.dark, 120));
            }
        }
    }
    for row in 0..=6 {
        c.hline(r.x, r.y + row * h, r.w, TIMBER.light);
    }
    for col in 0..=4 {
        c.vline(r.x + col * w, r.y, r.h, TIMBER.base);
    }
}

/// A bench with a high upholstered back.
fn settle(c: &mut Canvas, x: i32, w: i32, t: &Tones) {
    outlined(c, Rect::new(x, F - 25, w, 23), |c| {
        c.rect(2, 0, w - 4, 16, t.base);
        c.hline(3, 0, w - 6, t.light);
        c.hline(2, 1, w - 4, mix(t.base, t.light, 90));
        for i in 1..4 {
            // Buttons in the padding.
            c.vline(i * w / 4, 2, 11, t.dark);
        }
        c.rect(0, 9, 4, 12, WOOD.base);
        c.vline(0, 9, 12, WOOD.light);
        c.rect(w - 4, 9, 4, 12, WOOD.base);
        c.vline(w - 1, 9, 12, WOOD.dark);
        c.rect(4, 13, w - 8, 5, mix(t.base, t.light, 70));
        c.hline(4, 13, w - 8, t.light);
        c.hline(4, 17, w - 8, t.dark);
        c.rect(3, 18, w - 6, 2, WOOD.dark);
        for x in [1, w - 4] {
            c.rect(x, 20, 3, 3, WOOD.dark);
        }
    });
}

fn side_table(c: &mut Canvas) {
    outlined(c, Rect::new(68, F - 17, 9, 15), |c| {
        c.rect(0, 4, 9, 2, OAK.base);
        c.hline(0, 4, 9, OAK.light);
        c.rect(3, 6, 3, 7, WOOD.base);
        c.vline(5, 6, 7, WOOD.dark);
        c.rect(1, 13, 7, 2, WOOD.base);
        c.rect(3, 0, 3, 4, WAX.base);
        c.vline(5, 0, 4, WAX.dark);
    });
}

fn globe(c: &mut Canvas, x: i32) {
    outlined(c, Rect::new(x - 7, F - 27, 15, 25), |c| {
        c.disc(7, 7, 7, BRASS.base);
        c.disc(7, 7, 5, NAVY.base);
        c.disc(6, 6, 3, NAVY.light);
        for (x, y, w) in [
            (4, 4, 4),
            (3, 5, 4),
            (4, 6, 2),
            (8, 7, 3),
            (8, 8, 4),
            (9, 9, 2),
            (5, 10, 2),
        ] {
            c.hline(x, y, w, MOSS.light);
        }
        c.vline(7, 14, 7, WOOD.base);
        c.vline(6, 14, 7, WOOD.light);
        c.vline(8, 14, 7, WOOD.dark);
        c.rect(3, 21, 9, 2, WOOD.base);
        c.hline(3, 21, 9, WOOD.light);
        c.rect(2, 23, 3, 2, WOOD.dark);
        c.rect(10, 23, 3, 2, WOOD.dark);
    });
}

/// The ladder that rolls along a brass rail.
fn ladder(c: &mut Canvas) {
    c.hline(104, 33, 95, BRASS.light);
    c.hline(104, 34, 95, BRASS.dark);
    outlined(c, Rect::new(147, 28, 11, 69), |c| {
        for x in [0, 9] {
            c.rect(x, 0, 2, 67, OAK.base);
            c.vline(x, 0, 67, OAK.light);
        }
        for i in 0..11 {
            c.rect(2, 4 + i * 6, 7, 2, OAK.dark);
            c.hline(2, 4 + i * 6, 7, OAK.base);
        }
        c.rect(0, 67, 2, 2, IRON.base);
        c.rect(9, 67, 2, 2, IRON.base);
    });
}

fn map_chest(c: &mut Canvas) {
    outlined(c, Rect::new(160, F - 18, 38, 16), |c| {
        c.rect(0, 2, 38, 13, WOOD.base);
        c.hline(0, 2, 38, OAK.light);
        for y in [4, 9] {
            for x in [1, 20] {
                c.rect(x, y, 17, 4, WOOD.dark);
                c.rect(x, y, 16, 3, mix(WOOD.base, WOOD.light, 80));
                c.rect(x + 7, y + 1, 3, 1, BRASS.light);
            }
        }
        c.rect(1, 14, 4, 2, WOOD.dark);
        c.rect(33, 14, 4, 2, WOOD.dark);
        // A map hangs over the edge.
        c.rect(20, 1, 16, 8, PAPER.base);
        c.hline(20, 1, 16, PAPER.light);
        c.hline(23, 4, 4, MOSS.base);
        c.hline(26, 5, 5, MOSS.base);
        c.hline(24, 7, 3, NAVY.light);
        c.set(32, 3, FIRE_RED);
        c.hline(20, 8, 16, PAPER.dark);
    });
    candle(c, 173, 83, 8);
}

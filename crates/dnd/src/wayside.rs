//! What stands along the road: lanterns, a signpost, the well, the market stall, a hay
//! cart and the old oak.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade, tint};

use crate::around::{GROUND, Sight};
use crate::colors::*;
use crate::furniture::{Burn, burn, lantern, sign};
use crate::paint::*;
use crate::village::NIGHT;

/// A thing with its room in the scene's own coordinates; it stands on the ground line.
struct Stand {
    room: Rect,
    draw: fn(&mut Canvas, i32, i32),
}

const fn stand(x: i32, w: i32, h: i32, draw: fn(&mut Canvas, i32, i32)) -> Stand {
    Stand {
        room: Rect::new(x, GROUND - h, w, h),
        draw,
    }
}

const STANDS: [Stand; 12] = [
    stand(579, 66, 104, oak),
    stand(-165, 52, 34, hay_cart),
    stand(-36, 17, 46, post_lamp),
    stand(-96, 17, 46, post_lamp),
    stand(-186, 17, 46, post_lamp),
    stand(-22, 18, 17, barrels),
    stand(516, 28, 40, well),
    stand(546, 44, 48, stall),
    stand(-216, 27, 36, signpost),
    stand(-298, 20, 19, guild_stone),
    stand(724, 17, 46, post_lamp),
    stand(780, 52, 34, hay_cart),
];

/// A cut half of a thing looks like a mistake: each is drawn only when it is seen whole.
pub fn paint(c: &mut Canvas, see: &Sight, ox: i32, oy: i32) {
    for s in &STANDS {
        let r = Rect::new(ox + s.room.x, oy + s.room.y, s.room.w, s.room.h);
        if see.fits(r) {
            (s.draw)(c, r.x, r.bottom());
        }
    }
}

/// Draws a thing in its plain colours, puts the night and its own lamps over it, then
/// what shines by itself, and an outline around all.
fn at_night(
    c: &mut Canvas,
    area: Rect,
    lights: &[Light],
    draw: impl FnOnce(&mut Canvas),
    shine: impl FnOnce(&mut Canvas),
) {
    let mut own = Canvas::new(area.w + 2, area.h + 2);
    let inside = Rect::new(1, 1, area.w, area.h);
    own.within(inside, draw);
    light_up(&mut own, inside, NIGHT, lights);
    own.within(inside, shine);
    outline(&mut own);
    c.blit(&own, area.x - 1, area.y - 1);
}

/// A lantern on the arm of a post, 17 wide and 46 high. It lights the way to the door.
fn post_lamp(c: &mut Canvas, x: i32, y: i32) {
    halo(c, (x + 12, y - 31), (34, 36), FIRE, 0.40);
    at_night(
        c,
        Rect::new(x, y - 46, 17, 46),
        &[lamp(12, 16, 18, 26, CANDLE)],
        |c| {
            c.rect(3, 2, 3, 42, WOOD.base);
            c.vline(3, 2, 42, WOOD.light);
            c.vline(5, 3, 41, WOOD.dark);
            c.rect(3, 4, 11, 2, WOOD.base);
            c.hline(3, 4, 11, WOOD.light);
            c.line(6, 10, 10, 6, WOOD.dark);
            c.rect(1, 42, 7, 4, STONE.base);
            c.hline(2, 41, 5, STONE.light);
        },
        |_| {},
    );
    lantern(c, x + 12, y - 40, y - 31);
}

fn barrels(c: &mut Canvas, x: i32, y: i32) {
    at_night(
        c,
        Rect::new(x, y - 15, 18, 15),
        &[lamp(-6, -6, 26, 26, CANDLE)],
        |c| {
            for (dx, top, w) in [(9, 5, 9), (0, 1, 11)] {
                c.rect(dx, top, w, 15 - top, WOOD.base);
                c.vline(dx, top, 15 - top, WOOD.light);
                c.vline(dx + w - 2, top, 15 - top, WOOD.dark);
                c.vline(dx + w - 1, top, 15 - top, WOOD.dark);
                c.hline(dx, top, w, OAK.light);
                c.hline(dx, top + 1, w, OAK.dark);
                c.hline(dx, top + 4, w, IRON.light);
                c.hline(dx, 12, w, IRON.light);
            }
        },
        |_| {},
    );
}

/// 27 wide and 36 high.
fn signpost(c: &mut Canvas, x: i32, y: i32) {
    at_night(
        c,
        Rect::new(x, y - 36, 27, 36),
        &[lamp(38, 14, 34, 34, CANDLE)],
        |c| {
            c.rect(11, 2, 3, 34, WOOD.base);
            c.vline(11, 2, 34, WOOD.light);
            for (y, w, x, tip) in [(5, 22, 3, 25), (15, 18, 1, 0)] {
                c.rect(x, y, w, 7, WOOD.base);
                c.hline(x, y, w, WOOD.light);
                c.hline(x, y + 6, w, WOOD.dark);
                c.hline(x + 4, y + 3, w - 9, WOOD.dark);
                c.rect(tip, y + 2, 1, 3, WOOD.base);
            }
        },
        |_| {},
    );
}

/// The guild's stone with a candle, 20 wide and 19 high.
fn guild_stone(c: &mut Canvas, x: i32, y: i32) {
    at_night(
        c,
        Rect::new(x + 5, y - 18, 15, 18),
        &[lamp(-3, 12, 18, 16, CANDLE)],
        |c| {
            c.soft_rect(Rect::new(0, 0, 15, 20), STONE_COLD.base);
            c.vline(0, 2, 16, STONE_COLD.light);
            c.vline(14, 2, 16, STONE_COLD.dark);
            sign(c, 7, 4, STONE_COLD.dark);
        },
        |_| {},
    );
    c.rect(x, y - 4, 3, 4, WAX.base);
    burn(c, Burn::Candle, (x + 1, y - 5), 0.0);
    halo(c, (x + 1, y - 7), (14, 14), FIRE, 0.36);
}

/// Stone ring, a little roof, a bucket on a rope; 28 wide and 40 high.
fn well(c: &mut Canvas, x: i32, y: i32) {
    at_night(
        c,
        Rect::new(x, y - 40, 28, 40),
        &[lamp(44, 16, 40, 34, CANDLE)],
        |c| {
            c.rect(6, 12, 16, 16, shade(STONE_COLD.dark, 200));
            for px in [4, 21] {
                c.rect(px, 9, 3, 20, WOOD.base);
                c.vline(px, 9, 20, WOOD.light);
                c.vline(px + 2, 9, 20, WOOD.dark);
            }
            // The roller with its crank.
            c.rect(5, 14, 18, 3, OAK.base);
            c.hline(5, 14, 18, OAK.light);
            c.rect(23, 13, 3, 1, IRON.light);
            c.rect(25, 13, 1, 5, IRON.light);
            c.vline(13, 16, 5, PAPER.base);
            c.rect(10, 21, 7, 6, WOOD.light);
            c.rect(15, 21, 2, 6, WOOD.dark);
            c.hline(10, 23, 7, IRON.light);
            masonry(c, Rect::new(1, 28, 26, 12), &STONE, (7, 4), 5);
            c.rect(0, 27, 28, 3, STONE.base);
            c.hline(0, 27, 28, STONE.light);
            c.vline(1, 30, 10, STONE.light);
            c.rect(24, 30, 3, 10, STONE.dark);
            for row in 0..10 {
                let half = 5 + row;
                let t = if row % 3 == 2 { WINE.dark } else { WINE.base };
                c.hline(14 - half, row, 2 * half, t);
                c.hline(14 - half, row, 3, WINE.light);
            }
        },
        |_| {},
    );
}

/// A stall under a striped awning with its lantern lit; 44 wide and 48 high.
fn stall(c: &mut Canvas, x: i32, y: i32) {
    halo(c, (x + 22, y - 26), (44, 36), FIRE, 0.42);
    at_night(
        c,
        Rect::new(x, y - 48, 44, 48),
        &[lamp(22, 22, 40, 34, TORCH), lamp(22, 24, 22, 20, CANDLE)],
        |c| {
            c.rect(4, 10, 36, 24, WOOD.dark);
            for dx in (4..40).step_by(6) {
                c.vline(dx, 10, 24, shade(WOOD.dark, 90));
            }
            // Pots, herbs and a ham hang at the back.
            for (dx, long, color) in [
                (8, 5, MOSS.base),
                (13, 7, BRASS.base),
                (30, 6, WINE.light),
                (35, 5, MOSS.light),
            ] {
                c.vline(dx, 12, 3, PAPER.dark);
                c.rect(dx - 1, 14, 3, long, color);
                c.vline(dx - 1, 14, long, tint(color, 90));
            }
            for px in [1, 40] {
                c.rect(px, 8, 3, 40, WOOD.base);
                c.vline(px, 8, 40, WOOD.light);
                c.vline(px + 2, 8, 40, WOOD.dark);
            }
            // Boxes with fruit, a little tilted to the buyer.
            for (k, color) in [FIRE_RED, FIRE, MOSS.light, BRASS.light]
                .into_iter()
                .enumerate()
            {
                let bx = 4 + 9 * k as i32;
                for i in 0..4 {
                    let up = pick(i, k as i32, 2);
                    c.rect(bx + 2 * i, 28 - up, 2, 3, color);
                    c.set(bx + 2 * i, 28 - up, tint(color, 120));
                    c.set(bx + 2 * i + 1, 30 - up, shade(color, 90));
                }
                c.rect(bx, 31, 8, 3, OAK.base);
                c.hline(bx, 31, 8, OAK.light);
            }
            c.rect(0, 34, 44, 3, OAK.base);
            c.hline(0, 34, 44, OAK.light);
            c.rect(2, 37, 40, 10, WOOD.base);
            c.hline(2, 37, 40, WOOD.dark);
            for dx in (6..42).step_by(6) {
                c.vline(dx, 38, 9, WOOD.dark);
            }
            // Pumpkins in front.
            for (dx, w) in [(26, 8), (34, 7)] {
                c.soft_rect(Rect::new(dx, 42, w, 6), FIRE);
                c.vline(dx + 1, 43, 3, FIRE_YELLOW);
                c.vline(dx + w / 2, 42, 5, shade(FIRE, 80));
                c.set(dx + w / 2, 41, MOSS.light);
            }
            for row in 0..11_i32 {
                let grow = row / 3;
                for px in 3 - grow..41_i32 + grow {
                    let stripe = (px - 1).div_euclid(6) % 2 == 0;
                    if row == 10 && (px - 1).rem_euclid(6) % 5 == 0 {
                        continue;
                    }
                    let t = if stripe { &WINE } else { &WAX };
                    let color = match row {
                        0 | 1 => t.light,
                        9 | 10 => t.dark,
                        _ => t.base,
                    };
                    c.set(px, row, color);
                }
            }
        },
        |c| {
            c.rect(20, 11, 5, 1, BRASS.light);
            c.rect(20, 12, 5, 6, FIRE_YELLOW);
            c.rect(21, 13, 3, 4, FIRE_WHITE);
            c.rect(20, 18, 5, 1, BRASS.dark);
        },
    );
}

/// A cart with hay and a sleeping crow; 52 wide and 34 high.
fn hay_cart(c: &mut Canvas, x: i32, y: i32) {
    at_night(
        c,
        Rect::new(x, y - 34, 52, 34),
        &[lamp(56, 8, 40, 40, CANDLE)],
        |c| {
            let hay = Tones {
                dark: OAK.dark,
                base: BRASS.base,
                light: BRASS.light,
            };
            for i in 0..40_i32 {
                let mid = (i - 19).abs();
                let top = 5 + mid * mid / 42 + pick(i / 2, 3, 2);
                c.vline(2 + i, top, 20 - top, hay.base);
                c.set(2 + i, top, hay.light);
                if i % 3 == 0 {
                    c.vline(2 + i, top + 3 + pick(i, 5, 4), 4, hay.dark);
                }
                if i % 5 == 1 {
                    c.vline(2 + i, top + 2, 3, hay.light);
                }
            }
            c.rect(0, 17, 44, 7, WOOD.base);
            c.hline(0, 17, 44, WOOD.light);
            c.hline(0, 20, 44, WOOD.dark);
            c.hline(0, 23, 44, WOOD.dark);
            for px in [1, 21, 41] {
                c.rect(px, 14, 2, 11, OAK.base);
            }
            c.line(43, 22, 51, 32, WOOD.light);
            c.line(43, 23, 50, 32, WOOD.dark);
            for px in [8, 32] {
                c.disc(px, 26, 7, WOOD.dark);
                c.disc(px, 26, 5, shade(WOOD.dark, 170));
                c.hline(px - 5, 26, 11, WOOD.light);
                c.vline(px, 21, 11, WOOD.light);
                c.line(px - 3, 23, px + 3, 29, WOOD.base);
                c.line(px + 3, 23, px - 3, 29, WOOD.base);
                c.rect(px - 1, 25, 3, 3, BRASS.base);
            }
            // The crow.
            let dark = rgb(0x4A4568);
            c.rect(11, 2, 6, 4, dark);
            c.rect(15, 1, 3, 3, dark);
            c.rect(9, 4, 3, 2, dark);
            c.set(18, 2, BRASS.base);
        },
        |_| {},
    );
}

/// The oak was here before the castle. It reaches from x to x + 66 and is 104 high.
fn oak(c: &mut Canvas, x: i32, y: i32) {
    const W: i32 = 66;
    let crown = [
        (14, 44, 13),
        (51, 46, 13),
        (33, 48, 15),
        (12, 30, 11),
        (54, 30, 11),
        (24, 20, 14),
        (42, 18, 14),
        (33, 32, 16),
    ];
    at_night(
        c,
        Rect::new(x, y - 104, W, 104),
        &[lamp(54, 68, 30, 34, CANDLE)],
        |c| {
            // The trunk with a hollow and spreading feet.
            for i in 0..58 {
                let foot = (i - 48).max(0);
                let half = 5 + foot * foot / 11 + (20 - i).max(0) / 5;
                let row = 46 + i;
                c.hline(33 - half, row, 2 * half + 1, TIMBER.base);
                c.hline(33 - half, row, 2, WOOD.base);
                c.hline(33 + half - 2, row, 3, TIMBER.dark);
                if i % 7 < 4 {
                    c.set(31 + pick(i / 7, 3, 5), row, TIMBER.dark);
                }
            }
            c.rect(33, 57, 28, 3, TIMBER.base);
            c.hline(33, 57, 28, WOOD.base);
            c.soft_rect(Rect::new(31, 72, 6, 9), shade(TIMBER.dark, 170));
            // The crown: dark below, moonlit above and to the left.
            for (dx, dy, r) in crown {
                c.disc(dx + 1, dy + 2, r, MOSS.dark);
            }
            for (dx, dy, r) in crown {
                c.disc(dx, dy, r - 2, mix(MOSS.dark, MOSS.base, 140));
            }
            for (dx, dy, r) in crown {
                c.disc(dx - 2, dy - 3, r - 6, MOSS.base);
            }
            for k in 0..46 {
                let (dx, dy, r) = crown[pick(k, 6, 8) as usize];
                let (px, py) = (pick(k, 7, r as u32) - r / 2, pick(k, 8, r as u32) - r / 2);
                let color = if px + py < 0 { MOSS.light } else { MOSS.dark };
                c.rect(dx + px - 2, dy + py - 2, 3, 1, color);
                c.rect(dx + px - 1, dy + py - 1, 3, 1, color);
            }
        },
        |c| {
            // Two eyes in the hollow.
            c.rect(32, 75, 1, 2, FIRE_YELLOW);
            c.rect(35, 75, 1, 2, FIRE_YELLOW);
        },
    );
    halo(c, (x + 55, y - 32), (30, 34), FIRE, 0.42);
    lantern(c, x + 55, y - 44, y - 32);
}

/// The road along the houses: worn cobbles between two rims of grass.
pub fn road(c: &mut Canvas, ox: i32, oy: i32, w: i32) {
    let y = oy + GROUND;
    let cool = |color: Color| times(color, NIGHT);
    for x in (-ox).div_euclid(9)..=(w - ox).div_euclid(9) {
        let r = hash(x, 77);
        // Here and there the grass has taken a stone.
        if r.is_multiple_of(9) {
            continue;
        }
        let tone = match r % 5 {
            0 => STONE_WARM.light,
            1 => STONE_WARM.dark,
            _ => STONE_WARM.base,
        };
        let px = ox + x * 9 + (r >> 5) as i32 % 2;
        let long = 7 + (r >> 8) as i32 % 2;
        c.rect(px, y, long, 3, cool(tone));
        c.hline(px + 1, y - 1, long - 2, cool(tint(tone, 40)));
        c.hline(px, y + 2, long, cool(shade(tone, 90)));
    }
}

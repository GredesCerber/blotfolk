//! The parts of the guild's castle that stand out of the scene, seen from outside.

use guild_core::layout::WIDTH;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, alpha, mix, rgb, shade};

use crate::around::{GROUND, Sight};
use crate::colors::*;
use crate::furniture::{Burn, banner, burn, torch};
use crate::paint::{halo, masonry, outlined, pick, times};

const NIGHT: [f32; 3] = [0.50, 0.50, 0.74];

/// The parts of the castle that stand out of the scene: side towers, spires, a chimney,
/// fires and flags on the wall.
pub fn towers(c: &mut Canvas, see: &Sight, ox: i32, oy: i32) {
    for (x, w, top, roof, cloth) in [(-30, 30, 44, &NAVY, &WINE), (WIDTH, 34, 92, &WINE, &NAVY)] {
        let r = Rect::new(ox + x, oy + top, w, GROUND + 1 - top);
        let teeth = Rect::new(r.x - 3, r.y - 8, w + 6, 10);
        // The scene hides the teeth on its own side.
        if see.fits(teeth) {
            side_tower(c, r, teeth, roof, cloth);
        }
    }
    let free = oy - see.top();
    on_the_wall(c, ox, oy, free);
    keep(c, Rect::new(ox + 206, oy, 68, 0), free, &WINE);
    keep(c, Rect::new(ox + 396, oy, 58, 0), free - 8, &PLUM);
    chimney(c, see, ox + 85, oy);
}

/// A round tower with a roof inside its battlements, a long banner and ivy.
fn side_tower(c: &mut Canvas, r: Rect, teeth: Rect, roof: &Tones, cloth: &Tones) {
    let mid = r.x + r.w / 2;
    spire(c, (mid, teeth.y + 5), (r.w / 2 - 1, 26), 7, roof);
    round_wall(c, r, NIGHT, 11 + r.w);
    crown(c, teeth, NIGHT);
    let cloth = dimmed(cloth, [0.72, 0.62, 0.86]);
    let high = r.y + 30;
    slit(c, mid - 3, r.y + 11, true);
    halo(c, (mid, r.y + 16), (15, 17), FIRE, 0.30);
    banner(c, Rect::new(mid - 7, high + 6, 14, 44), &cloth);
    for (i, y) in (high + 62..r.bottom() - 62).step_by(38).enumerate() {
        let x = mid - 3 + (i as i32 % 2 * 2 - 1) * 5;
        // The torch hangs in the place of the last one.
        if r.w > 30 && i > 0 {
            break;
        }
        slit(c, x, y, i % 3 != 1);
        if i % 3 != 1 {
            halo(c, (x + 2, y + 5), (15, 17), FIRE, 0.30);
        }
    }
    ivy(c, r);
    if r.w > 30 {
        // The market side has a torch; the houses light the other one.
        let y = r.bottom() - 58;
        halo(c, (mid - 5, y - 4), (30, 34), FIRE, 0.42);
        torch(c, mid - 5, y);
        burn(c, Burn::Torch, (mid - 5, y), 0.0);
    }
}

/// Leaves that climb up from the ground, denser at the foot.
fn ivy(c: &mut Canvas, r: Rect) {
    let t = dimmed(&MOSS, [0.52, 0.60, 0.72]);
    for k in 0..74 {
        let up = pick(k, 3, 62) * pick(k, 4, 62) / 62;
        // It keeps to one side and leaves the stones in sight.
        let across = pick(k, 5, 6 + (62 - up as u32) / 5);
        let x = if r.w > 30 {
            r.right() - 3 - across
        } else {
            r.x + across
        };
        let y = r.bottom() - 4 - up;
        c.rect(x, y, 3, 2, t.base);
        c.hline(x, y, 2, t.light);
        c.set(x + 2, y + 1, t.dark);
    }
}

/// Fires, flags and a dove on the battlements, as far as there is room over the scene.
fn on_the_wall(c: &mut Canvas, ox: i32, oy: i32, free: i32) {
    if free < 20 {
        return;
    }
    // Between the high keeps hangs a string of pennants, between low ones stand flags.
    let high = free >= 60;
    if high {
        pennants(c, ox, oy);
    }
    for (x, t) in [(32, &MOSS), (124, &NAVY), (303, &BRASS), (368, &WINE)] {
        if high && x > 274 {
            break;
        }
        let (x, y) = (ox + x, oy + 1);
        let t = dimmed(t, [0.76, 0.68, 0.88]);
        c.vline(x, y - 19, 19, dimmed(&BRASS, NIGHT).base);
        c.set(x, y - 20, dimmed(&BRASS, NIGHT).light);
        for i in 0..13 {
            // The cloth narrows to a tip and waves once.
            let wave = [0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1][i as usize];
            let half = 4 - i / 4;
            let mid = y - 15 + wave;
            c.vline(x + 1 + i, mid - half, half, t.light);
            c.vline(
                x + 1 + i,
                mid,
                half,
                if i % 7 < 3 { t.dark } else { t.base },
            );
        }
    }
    let dove = ["..kk..", ".kwkb.", ".kkk..", "kkkk..", "kkk...", "k.k..."];
    let colors = [('k', rgb(0x5C578C)), ('w', STAR), ('b', BRASS.dark)];
    c.sprite(&dove, &colors, ox + 146, oy - 5, false);
    for x in [165, 338] {
        let (x, y) = (ox + x, oy);
        halo(c, (x, y - 11), (30, 26), FIRE, 0.42);
        outlined(c, Rect::new(x - 4, y - 8, 9, 9), |c| {
            let t = dimmed(&IRON, [0.8, 0.7, 0.8]);
            c.rect(0, 0, 9, 3, t.base);
            c.hline(0, 0, 9, t.light);
            c.rect(2, 3, 5, 1, t.dark);
            c.rect(4, 4, 1, 5, t.base);
        });
        burn(c, Burn::Torch, (x, y - 8), 0.0);
    }
}

fn pennants(c: &mut Canvas, ox: i32, oy: i32) {
    let cloths = [&WINE, &BRASS, &MOSS, &NAVY, &PLUM].map(|t| dimmed(t, [0.80, 0.72, 0.90]));
    let (x0, x1) = (274, 396);
    for x in x0..x1 {
        let t = (x - x0) * (x1 - x);
        let y = oy - 21 + t * 12 / 3721;
        c.set(ox + x, y, dimmed(&PAPER, NIGHT).dark);
        let at = (x - x0) % 11;
        if (3..9).contains(&at) {
            let cloth = &cloths[((x - x0) / 11) as usize % 5];
            let long = 6 - (2 * at - 11).abs();
            c.vline(
                ox + x,
                y + 1,
                long + 1,
                if at < 6 { cloth.light } else { cloth.base },
            );
        }
    }
}

/// A tower over the roof of the scene. It takes the height that is free: a spire with a
/// flag, a low top with teeth, or nothing.
fn keep(c: &mut Canvas, foot: Rect, free: i32, roof: &Tones) {
    const POLE: i32 = 12;
    let (x, w) = (foot.x, foot.w);
    if free >= 36 {
        let wall = ((free - POLE) * 3 / 10).min(26);
        let tall = (free - 2 - POLE - wall).min(w);
        let r = Rect::new(x, foot.y - wall, w, wall);
        round_wall(c, r, NIGHT, w);
        if wall >= 19 && w > 60 {
            slit(c, x + 20, r.y + 6, true);
            slit(c, x + 43, r.y + 6, true);
        } else if wall >= 19 {
            slit(c, x + 26, r.y + 6, true);
        }
        spire(c, (x + w / 2, r.y), (w / 2 + 6, tall), POLE, roof);
    } else if free >= 12 {
        let wall = (free - 9).min(12);
        round_wall(c, Rect::new(x, foot.y - wall, w, wall), NIGHT, w);
        crown(c, Rect::new(x - 3, foot.y - wall - 7, w + 6, 9), NIGHT);
    }
}

/// Stands on a tooth of the wall; the fireplace of the tavern is far below it.
fn chimney(c: &mut Canvas, see: &Sight, x: i32, base: i32) {
    let r = Rect::new(x, base - 15, 13, 15);
    if !see.fits(Rect::new(x - 2, r.y - 3, 17, 18)) {
        return;
    }
    let t = dimmed(&BRICK, NIGHT);
    masonry(c, r, &t, (7, 4), 3);
    c.vline(r.x, r.y, r.h, t.light);
    c.rect(r.right() - 2, r.y, 2, r.h, t.dark);
    let cap = dimmed(&STONE, NIGHT);
    c.rect(x - 2, r.y - 3, 17, 4, cap.base);
    c.hline(x - 2, r.y - 3, 17, cap.light);
    c.hline(x - 2, r.y, 17, cap.dark);
    // Smoke in flat puffs, thinner and wider with every step.
    for (i, (dx, dy, wide)) in [
        (6, -7, 5),
        (9, -13, 8),
        (14, -21, 11),
        (22, -31, 14),
        (33, -42, 17),
    ]
    .into_iter()
    .enumerate()
    {
        let puff = Rect::new(x + dx - wide / 2, r.y + dy, wide, wide * 2 / 3);
        if !see.fits(puff) {
            break;
        }
        let a = 110 - 18 * i as u8;
        c.oval(puff, alpha(STAR_DIM, a));
        let side = Rect::new(puff.x + wide / 2, puff.y - 2, wide * 2 / 3, wide / 2);
        c.oval(side, alpha(STAR_DIM, a));
        let top = Rect::new(puff.x + 1, puff.y, wide / 2, wide / 4 + 1);
        c.oval(top, alpha(STAR, a / 2));
    }
}

fn dimmed(t: &Tones, night: [f32; 3]) -> Tones {
    Tones {
        dark: times(t.dark, night),
        base: times(t.base, night),
        light: times(t.light, night),
    }
}

/// A round tower wall: masonry with a lit left and a shaded right side.
fn round_wall(c: &mut Canvas, r: Rect, night: [f32; 3], seed: i32) {
    let t = dimmed(&STONE_COLD, night);
    masonry(c, r, &t, (13, 7), seed);
    let part = r.w / 5;
    c.rect(r.x, r.y, 1, r.h, t.light);
    c.rect(r.x + 1, r.y, part - 1, r.h, alpha(t.light, 60));
    c.rect(r.right() - 2 * part, r.y, part, r.h, alpha(t.dark, 110));
    c.rect(
        r.right() - part,
        r.y,
        part,
        r.h,
        alpha(shade(t.dark, 90), 170),
    );
}

/// Battlements on top of a wall.
fn crown(c: &mut Canvas, r: Rect, night: [f32; 3]) {
    let t = dimmed(&STONE_COLD, night);
    let mut x = r.x;
    while x < r.right() {
        let w = 6.min(r.right() - x);
        c.rect(x, r.y, w, 6, t.base);
        c.hline(x, r.y, w, t.light);
        c.vline(x, r.y, 6, t.light);
        c.vline(x + w - 1, r.y, 6, t.dark);
        x += 10;
    }
    c.rect(r.x, r.y + 5, r.w, r.h - 5, t.base);
    c.hline(r.x, r.y + 5, r.w, t.light);
    c.hline(r.x, r.bottom() - 1, r.w, t.dark);
}

fn slit(c: &mut Canvas, x: i32, y: i32, lit: bool) {
    c.rect(x - 1, y - 1, 7, 13, shade(STONE_COLD.dark, 150));
    let color = if lit { WINDOW_LIT } else { SKY[2] };
    c.rect(x, y + 1, 5, 10, color);
    c.hline(x + 1, y, 3, color);
    c.vline(x + 2, y, 11, shade(STONE_COLD.dark, 120));
    c.hline(x, y + 5, 5, shade(STONE_COLD.dark, 120));
}

/// A cone of shingles with a pennant: its foot, half width and height, and the pole.
fn spire(c: &mut Canvas, (x, base): (i32, i32), (half, tall): (i32, i32), pole: i32, roof: &Tones) {
    let t = dimmed(roof, [NIGHT[0] * 1.35, NIGHT[1] * 1.35, NIGHT[2] * 1.2]);
    for i in 0..tall {
        let w = half * (i + 2) / (tall + 1);
        let y = base - tall + i;
        for dx in -w..=w {
            let side = (dx + w) * 5 / (2 * w + 1);
            let mut color = match side {
                0 => t.light,
                1 | 2 => t.base,
                3 => mix(t.base, t.dark, 140),
                _ => t.dark,
            };
            // Rows of shingles.
            if i % 5 == 4 || (dx + i / 5 * 3).rem_euclid(6) == 0 && i % 5 > 1 {
                color = shade(color, 70);
            }
            c.set(x + dx, y, color);
        }
    }
    c.hline(x - half, base, 2 * half + 1, shade(t.dark, 90));
    let top = base - tall - pole;
    c.vline(x, top, pole + 1, BRASS.dark);
    for i in 0..7 {
        let long = 13 - 2 * i32::abs(i - 3);
        let color = if i < 3 { WINE.light } else { WINE.base };
        c.hline(x + 1, top + 1 + i, long, color);
    }
}

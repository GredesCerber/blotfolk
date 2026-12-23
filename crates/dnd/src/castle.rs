//! The parts of the guild's castle that stand out of the scene, seen from outside.

use guild_core::layout::{FLOORS, WIDTH};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, alpha, mix, shade};

use crate::around::Sight;
use crate::colors::*;
use crate::paint::{masonry, times};

const NIGHT: [f32; 3] = [0.50, 0.50, 0.74];

/// The parts of the castle that stand out of the scene: side towers, spires, a chimney.
pub fn towers(c: &mut Canvas, see: &Sight, ox: i32, oy: i32) {
    for (x, w, top) in [(-30, 30, 44), (WIDTH, 34, 92)] {
        let r = Rect::new(ox + x, oy + top, w, FLOORS[0] - top);
        let teeth = Rect::new(r.x - 3, r.y - 8, w + 6, 10);
        // The scene hides the teeth on its own side.
        if !see.fits(teeth) {
            continue;
        }
        round_wall(c, r, NIGHT, 11 + x);
        crown(c, teeth, NIGHT);
        for (i, dy) in [34, 92, 150].into_iter().enumerate() {
            let wx = r.x + w / 2 - 3 + (i as i32 % 2) * 4;
            if r.y + dy < oy + FLOORS[0] - 40 {
                slit(c, wx, r.y + dy, i != 1);
            }
        }
    }
    // A lower wall that goes on to the right, as long as there is room for it.
    let wall = |w: i32| Rect::new(ox + WIDTH + 34, oy + 206, w, FLOORS[0] - 206);
    let teeth = |r: Rect| Rect::new(r.x, r.y - 7, r.w + 3, 9);
    if let Some(r) = [wall(96), wall(46)]
        .into_iter()
        .find(|r| see.fits(teeth(*r)))
    {
        round_wall(c, r, NIGHT, 77);
        crown(c, teeth(r), NIGHT);
        slit(c, r.x + 30, r.y + 26, true);
        if r.w > 80 {
            slit(c, r.x + 66, r.y + 26, false);
        }
    }
    let free = oy - see.top();
    keep(c, Rect::new(ox + 206, oy, 68, 0), free, &WINE);
    keep(c, Rect::new(ox + 396, oy, 58, 0), free - 8, &PLUM);
    chimney(c, see, ox + 85, oy);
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
    for (i, (dx, dy, rad)) in [
        (6, -8, 3),
        (10, -16, 4),
        (16, -26, 5),
        (25, -38, 6),
        (37, -52, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let (px, py) = (x + dx, r.y + dy);
        if see.fits(Rect::new(px - rad, py - rad, 2 * rad + 1, 2 * rad + 1)) {
            c.disc(px, py, rad, alpha(STAR_DIM, 96 - 15 * i as u8));
        }
    }
}

pub fn dimmed(t: &Tones, night: [f32; 3]) -> Tones {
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

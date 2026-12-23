//! The street in front of the houses: pavement, cobbles, lamps, trees, the quay.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade, tint};

use crate::around::View;
use crate::colors::*;
use crate::props::noise;
use crate::shell;

/// Rows of the scene's own coordinates below the house.
const KERB: i32 = 306;
const ROAD: i32 = 310;
const QUAY: i32 = 330;
pub const WATER: i32 = 341;

pub fn paint(c: &mut Canvas, v: View) {
    let (ox, oy) = (v.ox, v.oy);
    let (x0, x1) = (-ox, c.width() - ox);
    let w = c.width();
    // Pavement: the scene's own rows and a few more.
    shell::pavement(c, x0, x1, ox, oy);
    let dim = |color: Color| mix(color, rgb(0x2A2150), 96);
    for y in oy + 292..oy + 300 {
        for x in 0..w {
            let color = c.get(x, y);
            c.set(x, y, dim(color));
        }
    }
    let stone = dim(STONE);
    c.rect(0, oy + 300, w, KERB - 300, stone);
    for x in x0.div_euclid(34)..=x1.div_euclid(34) {
        c.vline(ox + x * 34 + 9, oy + 300, KERB - 300, shade(stone, 70));
    }
    c.hline(0, oy + 300, w, tint(stone, 20));
    c.hline(0, oy + KERB - 1, w, tint(stone, 70));
    c.rect(0, oy + KERB, w, ROAD - KERB, shade(stone, 90));
    // Cobbles.
    let road = rgb(0x4A4068);
    c.rect(0, oy + ROAD, w, QUAY - ROAD, shade(road, 70));
    for row in 0..5 {
        let y = oy + ROAD + row * 4;
        let step = 9 + row;
        for i in x0.div_euclid(step)..=x1.div_euclid(step) {
            let n = noise(i, row, 14);
            let tone = match n % 6 {
                0 => tint(road, 26),
                1 => shade(road, 30),
                _ => road,
            };
            let x = ox + i * step + (row % 2) * step / 2;
            c.rect(x, y, step - 1, 3, tone);
            c.hline(x + 1, y, step - 3, tint(tone, 26));
        }
    }
    // Light of the ground floor on the street.
    for (x, w, a) in [(20, 70, 34), (110, 190, 38), (240, 90, 30), (370, 180, 18)] {
        for grow in [0, 14] {
            let r = Rect::new(ox + x - w / 2 - grow, oy + 301 - grow / 7, w + 2 * grow, 16);
            c.oval(r, alpha(LIGHT_WARM, a));
        }
    }
    // Quay wall down to the water.
    c.rect(0, oy + QUAY, w, 3, tint(stone, 30));
    c.hline(0, oy + QUAY, w, tint(stone, 90));
    // Without room for the canal the wall goes on down.
    let foot = if v.has_water() {
        oy + WATER
    } else {
        c.height().max(oy + WATER)
    };
    let wall = oy + QUAY + 3;
    c.rect(0, wall, w, foot - wall, shade(stone, 120));
    for i in x0.div_euclid(18)..=x1.div_euclid(18) {
        let n = noise(i, 7, 15) as i32;
        c.rect(ox + i * 18, oy + QUAY + 4 + n % 3, 14, 3, shade(stone, 90));
    }
    for x in (-900..1500).step_by(62) {
        // Bollards.
        if !v.fits(Rect::new(x + 24, QUAY - 7, 5, 8)) {
            continue;
        }
        let bx = ox + x + 24;
        c.rect(bx, oy + QUAY - 7, 5, 8, rgb(0x2C2244));
        c.rect(bx + 1, oy + QUAY - 7, 3, 7, rgb(0x5A4A78));
        c.vline(bx + 1, oy + QUAY - 7, 7, rgb(0x7A6A98));
    }
    for x in [-46, 526, -236, 716] {
        if v.fits(Rect::new(x - 7, QUAY - 93, 15, 93)) {
            street_lamp(c, ox + x, oy + QUAY - 2);
        }
    }
    for (x, n) in [(-112, 1), (596, 2), (-318, 3), (790, 4)] {
        if v.fits(Rect::new(x - 26, KERB - 98, 52, 100)) {
            tree(c, ox + x, oy + KERB + 1, n);
        }
    }
    for x in [-36, 546] {
        if v.fits(Rect::new(x, 285, 28, 18)) {
            bicycle(c, ox + x, oy + 303);
        }
    }
}

fn street_lamp(c: &mut Canvas, x: i32, bottom: i32) {
    let iron = rgb(0x2C2244);
    c.glow(x, bottom - 78, 14, rgb(0x5A3C1C), 130);
    c.glow(x, bottom - 78, 40, rgb(0x2A1C10), 90);
    c.oval(Rect::new(x - 26, bottom - 5, 53, 9), alpha(LIGHT_WARM, 46));
    c.rect(x - 1, bottom - 70, 3, 70, iron);
    c.vline(x - 1, bottom - 70, 66, rgb(0x54447A));
    c.rect(x - 3, bottom - 8, 7, 8, iron);
    c.rect(x - 6, bottom - 72, 13, 2, iron);
    c.rect(x - 5, bottom - 86, 11, 14, iron);
    c.rect(x - 4, bottom - 85, 9, 12, LAMP_WARM);
    c.rect(x - 2, bottom - 83, 5, 8, BULB);
    c.vline(x, bottom - 85, 3, iron);
    c.rect(x - 7, bottom - 88, 15, 2, iron);
    c.rect(x - 3, bottom - 91, 7, 3, iron);
}

fn tree(c: &mut Canvas, x: i32, bottom: i32, seed: i32) {
    let bark = rgb(0x3E2C4C);
    c.rect(x - 2, bottom - 56, 5, 56, bark);
    c.vline(x - 2, bottom - 56, 56, tint(bark, 30));
    c.line(x, bottom - 44, x - 14, bottom - 62, bark);
    c.line(x + 1, bottom - 48, x + 14, bottom - 66, bark);
    c.rect(x - 8, bottom - 2, 17, 3, shade(bark, 60));
    let leaf = rgb(0x465F62);
    let blobs = [
        (-14, -66, 11),
        (13, -70, 12),
        (0, -84, 14),
        (-10, -80, 10),
        (12, -88, 9),
        (1, -68, 11),
    ];
    for (dx, dy, r) in blobs {
        c.disc(x + dx + 1, bottom + dy + 2, r, shade(leaf, 90));
    }
    for (dx, dy, r) in blobs {
        c.disc(x + dx, bottom + dy, r - 1, leaf);
    }
    for (dx, dy, r) in blobs {
        c.disc(x + dx - 2, bottom + dy - 3, r * 3 / 5, tint(leaf, 34));
    }
    // Planned leaves on the lit side.
    for k in 0..26 {
        let n = noise(k, seed, 19) as i32;
        let (dx, dy) = (n % 44 - 22, -94 + (n >> 7) % 36);
        c.rect(
            x + dx,
            bottom + dy,
            2,
            1,
            if n % 3 == 0 {
                rgb(0xC08A5A)
            } else {
                tint(leaf, 70)
            },
        );
    }
}

fn bicycle(c: &mut Canvas, x: i32, bottom: i32) {
    let (rim, frame) = (rgb(0x241C3C), rgb(0xC25A50));
    for dx in [0, 17] {
        for (px, py) in [
            (3, 0),
            (4, 0),
            (5, 0),
            (6, 0),
            (1, 2),
            (2, 1),
            (7, 1),
            (8, 2),
            (0, 3),
            (0, 4),
            (0, 5),
            (0, 6),
            (9, 3),
            (9, 4),
            (9, 5),
            (9, 6),
            (1, 7),
            (2, 8),
            (7, 8),
            (8, 7),
            (3, 9),
            (4, 9),
            (5, 9),
            (6, 9),
        ] {
            c.set(x + dx + px, bottom - 10 + py, rim);
        }
    }
    c.line(x + 4, bottom - 5, x + 9, bottom - 13, frame);
    c.line(x + 9, bottom - 13, x + 20, bottom - 13, frame);
    c.line(x + 9, bottom - 13, x + 13, bottom - 5, frame);
    c.line(x + 13, bottom - 5, x + 20, bottom - 13, frame);
    c.line(x + 4, bottom - 5, x + 13, bottom - 5, frame);
    c.line(x + 20, bottom - 15, x + 22, bottom - 5, frame);
    c.rect(x + 7, bottom - 15, 5, 2, rim);
    c.rect(x + 19, bottom - 17, 5, 2, rim);
    c.rect(x + 23, bottom - 14, 2, 2, LAMP_WARM);
}

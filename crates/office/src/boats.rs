//! Three different boats on the canal.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, rgb, shade, tint};

use crate::around::View;
use crate::colors::*;
use crate::street::WATER;

const DARK: Color = rgb(0x2E2244);

type Boat = (Rect, fn(&mut Canvas, i32, i32));

/// Room each boat needs, relative to the corner of the scene, and its picture.
/// The picture is anchored at the left end of the deck.
const BOATS: [Boat; 3] = [
    (Rect::new(96, WATER + 1, 74, 42), houseboat),
    (Rect::new(-104, WATER + 4, 44, 30), rowing_boat),
    (Rect::new(506, WATER + 4, 72, 36), flower_barge),
];

pub fn paint(c: &mut Canvas, v: View) {
    for (room, draw) in BOATS {
        if v.fits(room) {
            draw(c, v.ox + room.x, v.oy + room.y + 19);
        }
    }
}

/// Streaks of light on the water under a lamp.
fn streaks(c: &mut Canvas, x: i32, y: i32, w: i32) {
    for k in 0..4 {
        let len = (w - 5 * k).max(2);
        c.rect(
            x + (k % 2) * 3,
            y + 3 * k,
            len,
            1,
            alpha(LAMP_WARM, 90 - 16 * k as u8),
        );
    }
}

/// Small and open, with a lantern on a pole and two oars.
fn rowing_boat(c: &mut Canvas, x: i32, y: i32) {
    let wood = rgb(0xA8744E);
    for k in 0..6 {
        let cut = [0, 1, 2, 3, 5, 8][k as usize];
        let color = if k == 0 {
            rgb(0xC8B498)
        } else {
            shade(wood, 14 * k as u8)
        };
        c.rect(x + cut, y + k, 40 - 2 * cut, 1, color);
    }
    // Bench, oar and lantern.
    c.rect(x + 15, y - 2, 10, 2, rgb(0x8A6450));
    c.line(x + 22, y - 3, x + 43, y + 7, rgb(0xA88A70));
    c.vline(x + 5, y - 12, 12, DARK);
    c.hline(x + 5, y - 12, 4, DARK);
    c.rect(x + 7, y - 11, 4, 5, DARK);
    c.rect(x + 8, y - 10, 2, 3, BULB);
    c.glow(x + 8, y - 8, 14, rgb(0x5A3C1C), 110);
    streaks(c, x + 4, y + 8, 12);
}

/// Long and low, full of flowers for the morning market.
fn flower_barge(c: &mut Canvas, x: i32, y: i32) {
    let hull = rgb(0x4F7C8E);
    for k in 0..8 {
        let cut = [0, 0, 1, 1, 2, 3, 5, 8][k as usize];
        let color = if k < 2 {
            rgb(0xB89AA0)
        } else {
            shade(hull, 12 * k as u8)
        };
        c.rect(x + cut, y + k, 68 - 2 * cut, 1, color);
    }
    let flowers = [
        rgb(0xE8707E),
        rgb(0xF2C254),
        rgb(0xB98AE0),
        rgb(0xF0A070),
        rgb(0xE88AB8),
    ];
    for (i, color) in flowers.into_iter().enumerate() {
        let bx = x + 5 + 10 * i as i32;
        c.rect(bx, y - 4, 9, 4, DARK);
        c.rect(bx + 1, y - 4, 7, 3, rgb(0x8A6048));
        c.rect(bx, y - 7, 9, 3, rgb(0x3E6A58));
        for k in 0..4 {
            let up = k % 2;
            c.rect(bx + 1 + 2 * k, y - 8 - up, 2, 2, color);
            c.set(bx + 1 + 2 * k, y - 8 - up, tint(color, 90));
        }
    }
    // Wheelhouse at the stern.
    c.rect(x + 56, y - 13, 10, 13, DARK);
    c.rect(x + 57, y - 12, 8, 12, rgb(0x9A5A5E));
    c.rect(x + 55, y - 15, 12, 2, rgb(0xC9A98C));
    c.rect(x + 58, y - 10, 6, 5, LAMP_WARM);
    c.glow(x + 61, y - 8, 14, rgb(0x4A3018), 90);
    streaks(c, x + 54, y + 10, 14);
}

/// A boat to live on, with a lit cabin.
fn houseboat(c: &mut Canvas, x: i32, y: i32) {
    let hull = rgb(0x7A3E48);
    for k in 0..9 {
        let cut = [0, 0, 1, 2, 3, 5, 7, 9, 12][k as usize];
        c.rect(
            x + cut / 2,
            y + k,
            74 - cut * 3 / 2,
            1,
            if k < 2 {
                rgb(0xC9A98C)
            } else {
                shade(hull, 12 * k as u8)
            },
        );
    }
    c.rect(x + 14, y - 13, 32, 13, rgb(0x2E2244));
    c.rect(x + 15, y - 12, 30, 12, rgb(0x5F7F86));
    c.rect(x + 12, y - 15, 36, 3, rgb(0xB89A88));
    for k in 0..3 {
        c.rect(x + 18 + 9 * k, y - 9, 6, 5, LAMP_WARM);
        c.hline(x + 18 + 9 * k, y - 9, 6, BULB);
    }
    c.vline(x + 56, y - 17, 17, rgb(0x2E2244));
    c.rect(x + 57, y - 17, 7, 5, rgb(0xD8605A));
    c.glow(x + 30, y - 5, 24, rgb(0x4A3018), 90);
    streaks(c, x + 16, y + 11, 30);
}

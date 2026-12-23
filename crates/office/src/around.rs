//! What is seen around the house when the window is larger than the scene: the roof,
//! the neighbours, the street and the canal with its reflections.

use std::sync::OnceLock;

use guild_core::layout::{HEIGHT, WIDTH};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade, tint};

use crate::colors::*;
use crate::props::noise;
use crate::street::{self, WATER};
use crate::{back, neighbours, sky};

/// Slates of the roofs. Everything here is already in the dark, no light pass follows.
pub const SLATE: Color = rgb(0x4A3A62);
const SMOKE: Color = rgb(0x8A78A8);

pub fn paint(c: &mut Canvas, scene: Rect) {
    let (ox, oy) = (scene.x, scene.y);
    sky::paint(c, ox, oy);
    neighbours::paint(c, ox, oy);
    roof(c, ox, oy);
    street::paint(c, ox, oy);
    let reflect = house();
    water(c, ox, oy, reflect);
    for (x, y) in [(96, 14), (-150, 20), (560, 12)] {
        let y = oy + WATER + y;
        if y + 14 < c.height() {
            boat(c, ox + x, y);
        }
    }
}

/// The still picture of the house, for its reflection.
fn house() -> &'static Canvas {
    static HOUSE: OnceLock<Canvas> = OnceLock::new();
    HOUSE.get_or_init(|| {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        back(&mut c);
        c
    })
}

// ---------------------------------------------------------------- roof

fn roof(c: &mut Canvas, ox: i32, oy: i32) {
    const H: i32 = 40;
    // Chimneys and masts stand behind the slope.
    for (x, h) in [(58, 24), (424, 30)] {
        chimney(c, ox + x, oy - H - h + 14, h);
    }
    mast(c, ox + 330, oy - H);
    for k in 0..H {
        // Steep at the bottom, flat at the top.
        let inset = if k < 30 { k / 3 } else { 10 + (k - 30) * 3 };
        let (x0, x1) = (inset - 6, WIDTH + 6 - inset);
        let y = oy - 1 - k;
        for x in x0..x1 {
            let row = k / 5;
            let col = (x + row % 2 * 5).div_euclid(10);
            let n = noise(col, row, 61);
            let tone = match n % 7 {
                0 => tint(SLATE, 18),
                1 => shade(SLATE, 30),
                _ => SLATE,
            };
            let in_tile = (x + row % 2 * 5).rem_euclid(10);
            let color = match (k % 5, in_tile) {
                (0, _) => shade(SLATE, 110),
                (1, 0 | 9) => shade(SLATE, 110),
                (4, _) => tint(tone, 22),
                _ => tone,
            };
            c.set(ox + x, y, color);
        }
        c.set(ox + x0, y, shade(SLATE, 150));
        c.set(ox + x1 - 1, y, shade(SLATE, 150));
    }
    let top = 30 + 10;
    c.rect(
        ox + top - 6,
        oy - H - 2,
        WIDTH + 12 - 2 * top,
        3,
        shade(SLATE, 140),
    );
    c.hline(
        ox + top - 6,
        oy - H - 2,
        WIDTH + 12 - 2 * top,
        tint(SLATE, 60),
    );
    for (x, lit) in [(92, true), (240, true), (388, false)] {
        dormer(c, ox + x, oy - 5, lit);
    }
    // Gutter: the cornice of the scene runs on a little.
    let gutter = rgb(0x6E5470);
    c.rect(ox - 8, oy - 3, WIDTH + 16, 4, shade(gutter, 130));
    c.rect(ox - 8, oy - 3, WIDTH + 16, 2, gutter);
    c.hline(ox - 8, oy - 3, WIDTH + 16, tint(gutter, 60));
    for (x, w) in [(-8, 8), (WIDTH, 8)] {
        c.rect(ox + x, oy, w, 5, shade(gutter, 40));
        c.rect(ox + x, oy + 4, w, 2, shade(gutter, 140));
    }
}

fn dormer(c: &mut Canvas, x: i32, bottom: i32, lit: bool) {
    let wall = rgb(0x8A5A5E);
    for k in 0..14 {
        c.rect(x - k - 2, bottom - 38 + k, 2 * k + 5, 1, shade(SLATE, 130));
        if k > 2 {
            c.rect(x - k + 1, bottom - 38 + k, 2 * k - 1, 1, wall);
        }
    }
    c.rect(x - 13, bottom - 24, 27, 24, shade(wall, 150));
    c.rect(x - 12, bottom - 24, 25, 23, wall);
    c.vline(x - 12, bottom - 24, 23, tint(wall, 40));
    c.vline(x + 12, bottom - 24, 23, shade(wall, 80));
    let g = Rect::new(x - 7, bottom - 24, 15, 19);
    c.rect(g.x - 2, g.y - 2, 19, 23, shade(wall, 150));
    c.rect(g.x - 1, g.y - 1, 17, 21, rgb(0xB08A78));
    if lit {
        c.gradient(g, rgb(0xFFD88A), rgb(0xF0A050), 3);
        // Somebody's plant and a curtain.
        c.rect(g.x, g.y, 4, 19, rgb(0xD9785A));
        c.rect(g.x + 10, g.y + 12, 3, 4, rgb(0x5A7A4A));
        c.rect(g.x + 10, g.y + 16, 3, 3, rgb(0x8A4A3A));
        c.glow(x, g.y + 9, 20, rgb(0x5A3818), 90);
    } else {
        c.gradient(g, rgb(0x4A3A78), rgb(0x7A5088), 3);
    }
    c.vline(x, g.y, 19, rgb(0xB08A78));
    c.hline(g.x, g.y + 8, 15, rgb(0xB08A78));
}

fn chimney(c: &mut Canvas, x: i32, y: i32, h: i32) {
    let brick = rgb(0x7A4650);
    c.rect(x - 8, y, 17, h, shade(brick, 150));
    c.rect(x - 7, y, 15, h, brick);
    for k in (3..h).step_by(4) {
        c.hline(x - 7, y + k, 15, shade(brick, 70));
    }
    c.rect(x + 4, y, 4, h, shade(brick, 60));
    c.rect(x - 10, y - 3, 21, 4, shade(brick, 150));
    c.rect(x - 9, y - 2, 19, 2, tint(brick, 40));
    for dx in [-5, 2] {
        c.rect(x + dx, y - 8, 4, 5, shade(CLAY, 90));
    }
    // Smoke drifts to the right in flat puffs.
    for (k, w) in [5, 8, 11, 15, 18, 20].into_iter().enumerate() {
        let k = k as i32;
        let (px, py) = (x - 5 + k * k * 2, y - 13 - k * 8);
        let a = 120 - 18 * k;
        c.oval(Rect::new(px, py, w, w * 2 / 3), alpha(SMOKE, a as u8));
        c.oval(
            Rect::new(px + w / 2, py - 3, w * 2 / 3, w / 2),
            alpha(SMOKE, a as u8),
        );
        c.oval(
            Rect::new(px + 1, py, w / 2, w / 4 + 1),
            alpha(tint(SMOKE, 80), a as u8),
        );
    }
}

/// Aerial and dish of the web room.
fn mast(c: &mut Canvas, x: i32, y: i32) {
    let metal = rgb(0x5A4A78);
    c.vline(x, y - 34, 40, metal);
    for (dy, w) in [(-32, 9), (-27, 13), (-22, 17)] {
        c.hline(x - w / 2, y + dy, w, metal);
        for k in (0..w).step_by(4) {
            c.vline(x - w / 2 + k, y + dy - 1, 3, metal);
        }
    }
    c.rect(x - 1, y - 36, 2, 2, LED_RED);
    c.disc(x + 14, y - 8, 7, shade(metal, 90));
    c.disc(x + 15, y - 9, 6, tint(metal, 90));
    c.line(x + 15, y - 9, x + 21, y - 15, metal);
    c.rect(x + 20, y - 16, 2, 2, tint(metal, 120));
    c.vline(x + 13, y - 2, 6, metal);
}

// ---------------------------------------------------------------- water

/// Mirrors what stands above, darker, broken into short waves.
fn water(c: &mut Canvas, ox: i32, oy: i32, house: &Canvas) {
    let top = oy + WATER;
    let deep = rgb(0x1C1840);
    for y in top..c.height() {
        let depth = y - top;
        let row = depth / 2;
        let from = oy + 288 - depth * 9 / 5;
        let sway = [0, 1, 2, 1, 0, -1, -2, -1][(row % 8) as usize] * (1 + depth / 40);
        for x in 0..c.width() {
            let wave = noise((x + row * 5).div_euclid(9), row, 33) as i32 % 5;
            let sx = x + sway + wave - 2;
            let (hx, hy) = (sx - ox, from - oy);
            let seen = if (0..WIDTH).contains(&hx) && (14..HEIGHT).contains(&hy) {
                house.get(hx, hy)
            } else {
                c.get(sx.clamp(0, c.width() - 1), from.clamp(0, top - 1))
            };
            let seen = if seen >> 24 == 0 { deep } else { seen };
            let t = (112 + depth).min(190) as u8;
            c.set(x, y, mix(seen, deep, t));
        }
    }
    c.rect(0, top, c.width(), 2, rgb(0x151234));
    // Glints of the sky on the crests.
    for y in (top + 4..c.height()).step_by(5) {
        for i in 0..c.width() / 40 + 1 {
            let n = noise(i, y - oy, 44) as i32;
            if n % 3 != 0 {
                let len = 5 + (n >> 4) % 12;
                let x = i * 40 + (n >> 9) % 40;
                c.hline(x, y, len, alpha(rgb(0xB89AD8), 44));
            }
        }
    }
}

/// A small boat with a lit cabin, only drawn where there is water.
fn boat(c: &mut Canvas, x: i32, y: i32) {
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
    // Reflection.
    for k in 0..4 {
        c.rect(
            x + 16 + (k % 2) * 3,
            y + 11 + 3 * k,
            30 - 5 * k,
            1,
            alpha(LAMP_WARM, 90 - 16 * k as u8),
        );
    }
}

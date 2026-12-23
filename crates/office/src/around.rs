//! What is seen around the house when the window is larger than the scene: the roof,
//! the neighbours, the street and the canal with its reflections.

use std::sync::OnceLock;

use guild_core::layout::{HEIGHT, WIDTH};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade, tint};

use crate::colors::*;
use crate::props::noise;
use crate::street::{self, WATER};
use crate::{back, boats, neighbours, sky};

/// Slates of the roofs. Everything here is already in the dark, no light pass follows.
pub const SLATE: Color = rgb(0x4A3A62);
const SMOKE: Color = rgb(0x8A78A8);

/// Bars of the interface that cover the window at the left, top and bottom.
const BARS: (i32, i32, i32) = (150, 24, 36);

/// The part of the canvas that stays visible: all of it, or what the app leaves free.
fn visible(c: &Canvas, scene: Rect) -> Rect {
    let whole = Rect::new(0, 0, c.width(), c.height());
    let (side, top, bottom) = BARS;
    let free = Rect::new(side, top, whole.w - side, whole.h - top - bottom);
    let x = free.x + (free.w - WIDTH) / 2;
    let y = free.y + (free.h - HEIGHT) / 2;
    if (scene.x, scene.y) == (x, y) {
        free
    } else {
        whole
    }
}

/// Things are drawn whole or not at all: a cut chimney looks like a stray brick.
#[derive(Clone, Copy)]
pub struct View {
    pub ox: i32,
    pub oy: i32,
    seen: Rect,
}

impl View {
    /// Whether a thing of the scene's own coordinates is seen whole.
    pub fn fits(&self, r: Rect) -> bool {
        let r = Rect::new(r.x + self.ox, r.y + self.oy, r.w, r.h);
        r.intersect(&self.seen) == r
    }

    /// The canal needs some depth to be recognised.
    pub fn has_water(&self) -> bool {
        self.oy + WATER + 16 <= self.seen.bottom()
    }
}

pub fn paint(c: &mut Canvas, scene: Rect) {
    let v = View {
        ox: scene.x,
        oy: scene.y,
        seen: visible(c, scene),
    };
    let (ox, oy) = (v.ox, v.oy);
    sky::paint(c, ox, oy);
    neighbours::paint(c, ox, oy);
    roof(c, v);
    street::paint(c, v);
    if v.has_water() {
        water(c, ox, oy, house());
        boats::paint(c, v);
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

fn roof(c: &mut Canvas, v: View) {
    const H: i32 = 40;
    let (ox, oy) = (v.ox, v.oy);
    // Chimneys and masts stand behind the slope.
    for (x, h) in [(58, 24), (424, 30)] {
        if v.fits(Rect::new(x - 10, 6 - H - h, 21, h)) {
            chimney(c, ox + x, oy - H - h + 14, h);
        }
    }
    if v.fits(Rect::new(321, -H - 36, 32, 36)) {
        mast(c, ox + 330, oy - H);
    }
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
        if v.fits(Rect::new(x - 15, -43, 31, 38)) {
            dormer(c, ox + x, oy - 5, lit);
        }
    }
    // Gutter: the cornice of the scene runs on a little.
    let gutter = rgb(0x6E5470);
    c.rect(ox - 8, oy - 3, WIDTH + 16, 4, shade(gutter, 130));
    c.rect(ox - 8, oy - 3, WIDTH + 16, 2, gutter);
    c.hline(ox - 8, oy - 3, WIDTH + 16, tint(gutter, 60));
    for x in [-8, WIDTH] {
        if v.fits(Rect::new(x, -3, 8, 9)) {
            c.rect(ox + x, oy, 8, 5, shade(gutter, 40));
            c.rect(ox + x, oy + 4, 8, 2, shade(gutter, 140));
        }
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

//! Drawing helpers of this world: planned texture, automatic outlines, arches and the
//! light map that gives a room its mood.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, shade, tint};

use crate::colors::Tones;

/// A stable pseudo-random number for planned irregularity.
pub fn hash(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// `hash` limited to `0..n`.
pub fn pick(a: i32, b: i32, n: u32) -> i32 {
    (hash(a, b) % n) as i32
}

/// Number of the current animation step: live things change in steps, not every frame.
pub fn step(time: f32, per_second: f32) -> i32 {
    (time * per_second) as i32
}

/// Draws a thing on its own small canvas (corner of `area` is the origin) and puts it
/// on `c` with a one-pixel outline tinted by the thing's own colour.
pub fn outlined(c: &mut Canvas, area: Rect, draw: impl FnOnce(&mut Canvas)) {
    // Nothing to see, and `Canvas::blit` cannot take a picture that is wholly outside.
    if area
        .inset(-1)
        .intersect(&Rect::new(0, 0, c.width(), c.height()))
        .is_empty()
    {
        return;
    }
    let mut thing = Canvas::new(area.w + 2, area.h + 2);
    thing.within(Rect::new(1, 1, area.w, area.h), draw);
    outline(&mut thing);
    c.blit(&thing, area.x - 1, area.y - 1);
}

/// Adds a tinted outline around everything opaque on `thing`.
pub fn outline(thing: &mut Canvas) {
    let solid = thing.clone();
    for y in 0..thing.height() {
        for x in 0..thing.width() {
            if solid.get(x, y) >> 24 > 128 {
                continue;
            }
            let near = [(0, 1), (1, 0), (0, -1), (-1, 0)]
                .into_iter()
                .map(|(dx, dy)| solid.get(x + dx, y + dy))
                .find(|n| n >> 24 == 255);
            if let Some(n) = near {
                thing.set(x, y, shade(n, 178));
            }
        }
    }
}

/// A box lit from the upper left.
pub fn block(c: &mut Canvas, r: Rect, t: &Tones) {
    c.fill(r, t.base);
    c.vline(r.right() - 1, r.y, r.h, t.dark);
    c.hline(r.x, r.bottom() - 1, r.w, t.dark);
    c.hline(r.x, r.y, r.w, t.light);
}

/// Rows of blocks with a few lighter and darker ones.
pub fn masonry(c: &mut Canvas, area: Rect, t: &Tones, size: (i32, i32), seed: i32) {
    let seam = mix(t.base, t.dark, 170);
    let lit = mix(t.base, t.light, 70);
    let dim = mix(t.base, t.dark, 90);
    c.within(area, |c| {
        c.rect(0, 0, area.w, area.h, t.base);
        for row in 0..=area.h / size.1 {
            let y = row * size.1;
            let mut x = -pick(seed, row, size.0 as u32);
            let mut n = 0;
            while x < area.w {
                let w = size.0 + pick(row * 31 + n, seed, 5) - 2;
                match hash(row * 57 + n, seed + 7) % 11 {
                    0 | 1 => {
                        c.rect(x, y, w, size.1, lit);
                        c.hline(x + 1, y + 1, w - 2, mix(t.base, t.light, 130));
                    }
                    2 | 3 => c.rect(x, y, w, size.1, dim),
                    _ => {}
                }
                c.vline(x, y, size.1, seam);
                x += w;
                n += 1;
            }
            c.hline(0, y, area.w, seam);
        }
    });
}

/// Rows of an arch as `(y, x, width)`; `pointed` gives a gothic one.
pub fn arch(r: Rect, pointed: bool) -> Vec<(i32, i32, i32)> {
    let w = r.w as f32;
    let rise = if pointed { w * 0.92 } else { w / 2.0 };
    (0..r.h)
        .map(|row| {
            let up = rise - row as f32 - 0.5;
            let half = if up <= 0.0 {
                w / 2.0
            } else if pointed {
                // Two circles with their centres near the opposite edges.
                let k = 1.0964;
                let radius = w * k;
                (radius * radius - (up * up).min(radius * radius)).sqrt() - radius + w / 2.0
            } else {
                (rise * rise - up * up).max(0.0).sqrt()
            };
            let half = half.round().max(1.0) as i32;
            let x = r.x + r.w / 2 - half;
            (r.y + row, x, (2 * half + r.w % 2).min(r.w))
        })
        .collect()
}

pub fn fill_arch(c: &mut Canvas, r: Rect, pointed: bool, color: Color) {
    for (y, x, w) in arch(r, pointed) {
        c.hline(x, y, w, color);
    }
}

/// Strength of light per channel.
pub type Glow = [f32; 3];

pub const CANDLE: Glow = [0.62, 0.40, 0.14];
pub const TORCH: Glow = [0.66, 0.42, 0.17];
pub const HEARTH: Glow = [0.95, 0.52, 0.12];
pub const MOONSHINE: Glow = [0.20, 0.34, 0.62];

/// A lamp: an oval pool of light.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub at: (i32, i32),
    pub reach: (i32, i32),
    pub glow: Glow,
}

pub const fn lamp(x: i32, y: i32, rx: i32, ry: i32, glow: Glow) -> Light {
    Light {
        at: (x, y),
        reach: (rx, ry),
        glow,
    }
}

const BANDS: f32 = 9.0;

/// Multiplies everything already painted in `area` by the light that falls on it: flat
/// bands with a thin dithered edge, so that it stays pixel art.
pub fn light_up(c: &mut Canvas, area: Rect, ambient: Glow, lights: &[Light]) {
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            let under = c.get(x, y);
            if under >> 24 == 0 {
                continue;
            }
            let mut sum = ambient;
            for l in lights {
                let dx = (x - l.at.0) as f32 / l.reach.0 as f32;
                let dy = (y - l.at.1) as f32 / l.reach.1 as f32;
                let near = (1.0 - dx.hypot(dy)) * BANDS;
                if near <= 0.0 {
                    continue;
                }
                let mut level = near.floor();
                if near.fract() > 0.84 && (x + y) & 1 == 0 {
                    level += 1.0;
                }
                for (s, g) in sum.iter_mut().zip(l.glow) {
                    *s += g * level / BANDS;
                }
            }
            c.set(x, y, times(under, sum));
        }
    }
}

/// Soft shine around something bright: adds light in thin flat rings, unlike
/// `Canvas::glow` without a visible edge. For the still layers only.
pub fn halo(c: &mut Canvas, at: (i32, i32), reach: (i32, i32), color: Color, strength: f32) {
    let glow = [16, 8, 0].map(|s| ((color >> s) & 255) as f32 * strength);
    for y in at.1 - reach.1..=at.1 + reach.1 {
        for x in at.0 - reach.0..=at.0 + reach.0 {
            let under = c.get(x, y);
            let dx = (x - at.0) as f32 / reach.0 as f32;
            let dy = (y - at.1) as f32 / reach.1 as f32;
            let near = ((1.0 - dx.hypot(dy)) * 8.0).floor() / 8.0;
            if under >> 24 == 0 || near <= 0.0 {
                continue;
            }
            let ch = |shift: u32, add: f32| {
                let v = ((under >> shift) & 255) as f32 + add * near * near;
                (v.min(255.0) as u32) << shift
            };
            c.set(
                x,
                y,
                0xFF00_0000 | ch(16, glow[0]) | ch(8, glow[1]) | ch(0, glow[2]),
            );
        }
    }
}

/// A colour under a light; the alpha stays.
pub fn times(color: Color, light: Glow) -> Color {
    let ch = |shift: u32, k: f32| {
        let v = ((color >> shift) & 255) as f32 * k.min(1.22);
        (v.min(255.0) as u32) << shift
    };
    (color & 0xFF00_0000) | ch(16, light[0]) | ch(8, light[1]) | ch(0, light[2])
}

/// A slanted ray from a window: every row moves by `slant` (in 1/16 pixel).
pub fn ray(c: &mut Canvas, r: Rect, slant: i32, color: Color) {
    for row in 0..r.h {
        c.hline(r.x + row * slant / 16, r.y + row, r.w, color);
    }
}

/// Darker and lighter neighbours of a single colour, for one-off things.
pub fn tones_of(color: Color) -> Tones {
    Tones {
        dark: shade(color, 90),
        base: color,
        light: tint(color, 90),
    }
}

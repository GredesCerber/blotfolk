//! The night around the guild hall. Everything is a function of the position relative to
//! the scene, so the picture continues the scene's edges for a window of any size.

use guild_core::layout::WIDTH;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, shade};

use crate::caves;
use crate::colors::*;
use crate::furniture::{Burn, burn, sign};
use crate::paint::{hash, masonry, outlined, pick};

/// Where the ground begins.
const GROUND: i32 = 288;
const HORIZON: i32 = 236;

/// A mountain range: peaks every `gap` pixels, between `low` and `high` above the horizon.
struct Range {
    gap: i32,
    low: i32,
    high: i32,
    seed: i32,
}

const FAR: Range = Range {
    gap: 58,
    low: 34,
    high: 118,
    seed: 3,
};
const NEAR: Range = Range {
    gap: 43,
    low: 4,
    high: 64,
    seed: 9,
};

impl Range {
    fn node(&self, n: i32) -> i32 {
        self.low + pick(n, self.seed, (self.high - self.low) as u32)
    }

    /// Height of the ridge with small teeth on the long slopes.
    fn ridge(&self, x: i32) -> i32 {
        let (n, at) = (x.div_euclid(self.gap), x.rem_euclid(self.gap));
        let wide = self.node(n) + (self.node(n + 1) - self.node(n)) * at / self.gap;
        let (m, on) = (x.div_euclid(11), x.rem_euclid(11));
        let small = |k: i32| pick(k, self.seed + 5, 9);
        wide + small(m) + (small(m + 1) - small(m)) * on / 11
    }

    /// The moon lights the left flank of every peak; the edge of the light runs down
    /// from the top in jags.
    fn is_lit(&self, x: i32, below: i32) -> bool {
        let x = x - below * 2 / 5 - pick(below.div_euclid(5), x.div_euclid(self.gap), 7);
        let n = x.div_euclid(self.gap);
        self.node(n + 1) > self.node(n)
    }
}

/// Colour of the open air at a position relative to the scene.
pub fn backdrop(x: i32, y: i32) -> Color {
    let far = HORIZON - FAR.ridge(x);
    let near = HORIZON - NEAR.ridge(x);
    if y >= near {
        let lit = NEAR.is_lit(x, y - near);
        return haze(
            if lit { PEAK_NEAR_LIT } else { PEAK_NEAR },
            x,
            y,
            HORIZON - 14,
        );
    }
    if y >= far {
        let lit = FAR.is_lit(x, y - far);
        // Only high peaks are white, the higher the deeper.
        let snow = y - far < (HORIZON - far - 88) / 2 + pick(x / 3, 7, 6) - 3;
        let color = match (lit, snow) {
            (true, true) => mix(PEAK_FAR_LIT, STAR, 130),
            (false, true) => mix(PEAK_FAR, STAR, 60),
            (true, false) => PEAK_FAR_LIT,
            (false, false) => PEAK_FAR,
        };
        return haze(color, x, y, HORIZON - 50);
    }
    sky(x, y)
}

/// Mist that gathers at the foot of a mountain.
fn haze(color: Color, x: i32, y: i32, from: i32) -> Color {
    match y - from {
        ..0 => color,
        0..6 if (x + y) & 1 == 0 => color,
        0..18 => mix(color, HAZE, 70),
        18..24 if (x + y) & 1 == 0 => mix(color, HAZE, 70),
        _ => mix(color, HAZE, 130),
    }
}

fn sky(x: i32, y: i32) -> Color {
    let bands = SKY.len() as i32;
    let t = (y + 170).max(0);
    let size = 52;
    let mut band = t / size;
    // The next band shows through more and more: every fourth pixel, every second, three
    // of four.
    let step = (size - 1 - t % size) / 4;
    let cell = [[0, 2], [3, 1]][(y & 1) as usize][(x & 1) as usize];
    if cell < 3 - step {
        band += 1;
    }
    let color = SKY[band.min(bands - 1) as usize];
    // One star in some cells of a coarse grid.
    let cell = (x.div_euclid(13), y.div_euclid(13));
    let r = hash(cell.0, cell.1);
    if y < 150 && r.is_multiple_of(3) {
        let (sx, sy) = (2 + (r >> 4) % 9, 2 + (r >> 9) % 9);
        let (dx, dy) = (x.rem_euclid(13) - sx as i32, y.rem_euclid(13) - sy as i32);
        let bright = (r >> 14).is_multiple_of(5);
        if dx == 0 && dy == 0 {
            return if bright { STAR } else { STAR_DIM };
        }
        if bright && (r >> 18).is_multiple_of(3) && dx.abs() + dy.abs() == 1 {
            return mix(color, STAR_DIM, 150);
        }
    }
    color
}

/// Earth under the house: darker with depth, with stones.
pub fn soil(x: i32, y: i32) -> Color {
    let depth = y - GROUND;
    let base = match depth {
        ..16 => EARTH.light,
        16..19 if (x + y) & 1 == 0 => EARTH.light,
        16..46 => EARTH.base,
        46..49 if (x + y) & 1 == 0 => EARTH.base,
        _ => EARTH.dark,
    };
    let cell = (x.div_euclid(17), y.div_euclid(11));
    let r = hash(cell.0 + 91, cell.1);
    if depth > 7 && r.is_multiple_of(if depth < 46 { 4 } else { 9 }) {
        let (w, h) = (3 + (r >> 3) % 6, 2 + (r >> 6) % 3);
        let (left, top) = (1 + (r >> 9) % 8, 1 + (r >> 13) % 6);
        let (dx, dy) = (
            x.rem_euclid(17) - left as i32,
            y.rem_euclid(11) - top as i32,
        );
        let (w, h) = (w as i32, h as i32);
        let corner = (dx == 0 || dx == w - 1) && (dy == 0 || dy == h - 1);
        if (0..w).contains(&dx) && (0..h).contains(&dy) && !(corner && h > 2) {
            let stone = mix(base, STONE.dark, 110);
            return if dy == 0 {
                mix(stone, STONE.light, 60)
            } else {
                stone
            };
        }
    }
    base
}

/// Grass with single blades standing out, along the line `y`.
pub fn turf(c: &mut Canvas, x0: i32, x1: i32, y: i32, seed: i32) {
    for x in x0..x1 {
        let deep = 3 + pick(x / 2, seed, 3);
        c.vline(x, y, deep, GRASS.dark);
        c.vline(x, y, 2, GRASS.base);
        match hash(x, seed + 3) % 9 {
            0 => c.vline(x, y - 2, 3, GRASS.light),
            1 | 2 => c.set(x, y - 1, GRASS.base),
            3 | 4 => c.set(x, y, GRASS.light),
            _ => {}
        }
    }
}

/// Paints all of `c`; the scene will be drawn over `scene`.
pub fn paint(c: &mut Canvas, scene: Rect) {
    let (ox, oy) = (scene.x, scene.y);
    let (w, h) = (c.width(), c.height());
    for y in 0..h {
        for x in 0..w {
            let (rx, ry) = (x - ox, y - oy);
            let color = if ry >= GROUND {
                soil(rx, ry)
            } else {
                backdrop(rx, ry)
            };
            c.set(x, y, color);
        }
    }
    moon(c, ox - 58, oy + 30);
    clouds(c, ox, oy);
    far_castle(c, ox + 556, oy + 176);
    village(c, ox - 150, oy + 236);
    forest(c, ox, oy, w);
    towers(c, ox, oy);
    let (left, right) = (0, w);
    turf(c, left, right, oy + GROUND, 1);
    road(c, ox, oy);
    roots(c, ox, oy, w);
    caves::paint(c, ox, oy);
}

fn moon(c: &mut Canvas, x: i32, y: i32) {
    c.disc(x, y, 38, alpha(MOONLIGHT, 14));
    c.disc(x, y, 28, alpha(MOONLIGHT, 20));
    c.disc(x, y, 20, alpha(MOONLIGHT, 34));
    c.disc(x, y, 14, MOON);
    for (dx, dy, r) in [(4, 3, 4), (-6, -4, 2), (-4, 6, 2), (6, -6, 1)] {
        c.disc(x + dx, y + dy, r, MOON_DARK);
    }
    for (dx, dy, w) in [(-9, -9, 6), (-11, -7, 3)] {
        c.hline(x + dx, y + dy, w, STAR);
    }
}

fn clouds(c: &mut Canvas, ox: i32, oy: i32) {
    let tone = alpha(SKY[6], 120);
    let top = alpha(STAR_DIM, 90);
    for (x, y, w) in [
        (-96, 38, 58),
        (-240, 84, 74),
        (-190, -40, 52),
        (-70, -86, 70),
        (150, -70, 90),
        (330, -104, 66),
        (498, 34, 62),
        (600, -30, 80),
        (690, 86, 70),
        (470, -66, 48),
    ] {
        let (x, y) = (ox + x, oy + y);
        c.hline(x + 8, y - 2, w - 26, top);
        c.hline(x + 4, y - 1, w - 12, tone);
        c.hline(x, y, w, tone);
        c.hline(x + 10, y + 1, w - 16, tone);
        c.hline(x + 22, y + 2, w - 40, tone);
    }
}

/// Another castle on a rock, far away.
fn far_castle(c: &mut Canvas, x: i32, y: i32) {
    let (wall, edge) = (shade(PEAK_NEAR, 70), mix(PEAK_NEAR_LIT, STAR_DIM, 60));
    for i in 0..62 {
        let half = 22 + i * 4 / 6 + pick(i / 4, 5, 7) - i32::from(i < 5) * 4;
        c.hline(
            x + 26 - half,
            y + i,
            half * 2,
            if i < 40 { wall } else { shade(PEAK_NEAR, 40) },
        );
    }
    for (dx, w, tall) in [
        (4, 44, 16),
        (0, 10, 30),
        (16, 13, 44),
        (34, 9, 26),
        (43, 8, 36),
    ] {
        let top = y - tall;
        c.rect(x + dx, top, w, tall + 2, wall);
        c.vline(x + dx, top, tall, edge);
        if w < 20 {
            let mut half = w / 2 + 2;
            let mut row = top;
            while half > 0 {
                c.hline(
                    x + dx + w / 2 - half,
                    row,
                    2 * half + w % 2,
                    shade(wall, 60),
                );
                c.set(x + dx + w / 2 - half, row, edge);
                row -= 2;
                c.hline(
                    x + dx + w / 2 - half + 1,
                    row + 1,
                    2 * half - 2 + w % 2,
                    shade(wall, 60),
                );
                half -= 1;
            }
        }
    }
    for (dx, dy) in [
        (4, -20),
        (21, -34),
        (23, -18),
        (37, -16),
        (46, -26),
        (12, -8),
        (30, -7),
    ] {
        c.rect(x + dx, y + dy, 2, 3, WINDOW_LIT);
    }
}

/// Lit roofs in the valley.
fn village(c: &mut Canvas, x: i32, y: i32) {
    for (i, dx) in [0, 13, 24, 40, 52, 69, 84].into_iter().enumerate() {
        let i = i as i32;
        let (w, h) = (9 + i % 3 * 2, 6 + i % 2 * 2);
        let base = y + 10 + i % 3 * 3;
        c.rect(x + dx, base - h, w, h + 12, FOREST_FAR);
        for k in 0..5 {
            c.hline(
                x + dx - 1 + k,
                base - h - k,
                w + 2 - 2 * k,
                shade(FOREST_FAR, 60),
            );
        }
        c.rect(x + dx + 2 + i % 3, base - h + 2, 2, 2, WINDOW_LIT);
    }
}

/// Three rows of firs, the nearest the darkest.
fn forest(c: &mut Canvas, ox: i32, oy: i32, w: i32) {
    for (row, (gap, low, tall, color)) in [
        (7, 262, 20, FOREST_FAR),
        (10, 276, 28, FOREST),
        (15, 290, 38, FOREST_NEAR),
    ]
    .into_iter()
    .enumerate()
    {
        let row = row as i32;
        let first = (-ox).div_euclid(gap) - 2;
        let last = (w - ox).div_euclid(gap) + 2;
        c.rect(0, oy + low - 4, w, GROUND - low + 4, color);
        for n in first..=last {
            let x = ox + n * gap + pick(n, row, gap as u32 / 2 + 1);
            let h = tall * (60 + pick(n, row + 20, 45)) / 100;
            fir(c, x, oy + low, h, color);
        }
    }
}

fn fir(c: &mut Canvas, x: i32, base: i32, h: i32, color: Color) {
    let lit = mix(color, PEAK_FAR_LIT, 70);
    for i in 0..h {
        // Branches widen in steps.
        let half = i / 4 + (i % 5) / 2;
        c.hline(x - half, base - h + i, 2 * half + 1, color);
        if half > 0 && i % 5 > 1 && i < h * 2 / 3 {
            c.set(x - half, base - h + i, lit);
        }
    }
}

/// The parts of the castle that stand out of the scene: side towers, spires, a chimney.
fn towers(c: &mut Canvas, ox: i32, oy: i32) {
    let night = [0.50, 0.50, 0.74];
    // Side towers.
    for (x, w, top) in [(-30, 30, 44), (WIDTH, 34, 92)] {
        let r = Rect::new(ox + x, oy + top, w, GROUND - top);
        round_wall(c, r, night, 11 + x);
        crown(c, Rect::new(r.x - 3, r.y - 8, w + 6, 10), night);
        for (i, dy) in [34, 92, 150].into_iter().enumerate() {
            let wx = r.x + w / 2 - 3 + (i as i32 % 2) * 4;
            if r.y + dy < oy + GROUND - 40 {
                slit(c, wx, r.y + dy, i != 1);
            }
        }
    }
    // A lower wall that goes on to the right.
    let r = Rect::new(ox + WIDTH + 34, oy + 206, 96, GROUND - 206);
    round_wall(c, r, night, 77);
    crown(c, Rect::new(r.x, r.y - 7, r.w + 3, 9), night);
    slit(c, r.x + 30, r.y + 26, true);
    slit(c, r.x + 66, r.y + 26, false);
    // Over the roof of the scene.
    let r = Rect::new(ox + 206, oy - 34, 68, 34);
    round_wall(c, r, night, 5);
    slit(c, r.x + 20, r.y + 10, true);
    slit(c, r.x + 43, r.y + 10, true);
    spire(c, r.x + 34, r.y, 40, 62, &WINE, night);
    let r = Rect::new(ox + 396, oy - 26, 58, 26);
    round_wall(c, r, night, 6);
    slit(c, r.x + 26, r.y + 7, true);
    spire(c, r.x + 29, r.y, 35, 74, &PLUM, night);
    let r = Rect::new(ox + 84, oy - 20, 18, 20);
    masonry(c, r, &dimmed(&BRICK, night), (7, 4), 3);
    c.rect(r.x - 2, r.y - 3, 22, 4, dimmed(&STONE, night).light);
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
        c.disc(r.x + dx, r.y + dy, rad, alpha(STAR_DIM, 96 - 15 * i as u8));
    }
}

fn dimmed(t: &Tones, night: [f32; 3]) -> Tones {
    use crate::paint::times;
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

/// A cone of shingles with a pennant.
fn spire(c: &mut Canvas, x: i32, base: i32, half: i32, tall: i32, t: &Tones, night: [f32; 3]) {
    let t = dimmed(t, [night[0] * 1.35, night[1] * 1.35, night[2] * 1.2]);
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
    let top = base - tall;
    c.vline(x, top - 16, 17, BRASS.dark);
    for i in 0..7 {
        c.hline(
            x + 1,
            top - 15 + i,
            13 - 2 * (i - 3).abs(),
            if i < 3 { WINE.light } else { WINE.base },
        );
    }
}

/// The way to the door: a path, a signpost and a lamp.
fn road(c: &mut Canvas, ox: i32, oy: i32) {
    let y = oy + GROUND;
    for i in 0..9 {
        let x = ox - 12 - i * 27 - pick(i, 3, 8);
        c.hline(x, y, 9 + pick(i, 5, 6), mix(EARTH.light, STONE.base, 90));
        c.hline(x + 1, y + 1, 7, EARTH.light);
    }
    let x = ox - 62;
    outlined(c, Rect::new(x - 12, y - 36, 26, 36), |c| {
        let t = dimmed(&WOOD, [0.78, 0.70, 0.86]);
        c.rect(11, 3, 3, 33, t.base);
        c.vline(11, 3, 33, t.light);
        for (y, w, x) in [(5, 22, 3), (15, 18, 0)] {
            c.rect(x, y, w, 7, t.base);
            c.hline(x, y, w, t.light);
            c.hline(x, y + 6, w, t.dark);
            c.hline(x + 4, y + 3, w - 9, t.dark);
        }
        c.rect(24, 6, 2, 5, t.base);
    });
    let x = ox - 88;
    outlined(c, Rect::new(x - 4, y - 32, 9, 32), |c| {
        c.rect(3, 9, 3, 23, IRON.dark);
        c.vline(3, 9, 23, IRON.base);
        c.hline(1, 0, 7, IRON.base);
        c.rect(1, 1, 7, 8, WINDOW_LIT);
        c.vline(4, 1, 8, IRON.dark);
    });
    c.disc(x, y - 27, 16, alpha(FIRE_YELLOW, 22));
    c.disc(x, y - 27, 9, alpha(FIRE_YELLOW, 40));
    // The guild's stone further away.
    let x = ox - 196;
    outlined(c, Rect::new(x, y - 18, 15, 18), |c| {
        let t = dimmed(&STONE_COLD, [0.62, 0.62, 0.86]);
        c.soft_rect(Rect::new(0, 0, 15, 20), t.base);
        c.vline(0, 2, 16, t.light);
        c.vline(14, 2, 16, t.dark);
        sign(c, 7, 4, t.dark);
    });
    c.rect(x - 5, y - 4, 3, 4, WAX.dark);
    c.vline(x - 5, y - 4, 4, WAX.base);
    burn(c, Burn::Candle, (x - 4, y - 5), 0.0);
    c.disc(x - 4, y - 7, 7, alpha(FIRE_YELLOW, 26));
}

fn roots(c: &mut Canvas, ox: i32, oy: i32, w: i32) {
    let first = (-ox).div_euclid(90) - 1;
    let last = (w - ox).div_euclid(90) + 1;
    for n in first..=last {
        let (mut x, mut y) = (ox + n * 90 + pick(n, 2, 50), oy + GROUND + 4);
        for k in 0..14 {
            c.rect(x, y, 2, 2, mix(EARTH.dark, WOOD.dark, 120));
            x += pick(n * 31 + k, 8, 5) - 2;
            y += 2;
        }
    }
}

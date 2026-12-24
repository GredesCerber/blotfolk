//! The night around the guild hall. Everything is a function of the position relative to
//! the scene, so the picture continues the scene's edges for a window of any size.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, shade};

use crate::colors::*;
use crate::paint::{halo, hash, pick};
use crate::{castle, caves, village, wayside};

/// Where the ground begins.
pub const GROUND: i32 = 288;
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
    let see = Sight::of(c, scene);
    for y in 0..h.min(oy + GROUND) {
        for x in 0..w {
            c.set(x, y, backdrop(x - ox, y - oy));
        }
    }
    moon(c, &see, ox, oy);
    clouds(c, ox, oy);
    far_castle(c, ox + 527, oy + 178);
    firs(c, ox, oy, 0);
    village::cottages(c, ox, oy, w);
    firs(c, ox, oy, 1);
    firs(c, ox, oy, 2);
    village::houses(c, ox, oy + GROUND);
    castle::towers(c, &see, ox, oy);
    caves::paint(c, &see, ox, oy);
    turf(c, 0, w, oy + GROUND, 1);
    wayside::road(c, ox, oy, w);
    wayside::paint(c, &see, ox, oy);
}

/// The part of the window where the night is really seen. A cut moon or half a chest
/// looks like a mistake, so things are drawn only when they fit in whole.
pub struct Sight(Rect);

impl Sight {
    fn of(c: &Canvas, scene: Rect) -> Self {
        let (w, h) = (c.width(), c.height());
        // The app puts the scene in the middle of what its panels leave free; a scene in
        // the middle of the whole canvas has no panels around it.
        if (scene.x - (w - scene.right())).abs() <= 1 {
            return Self(Rect::new(0, 0, w, h));
        }
        let (left, top, bottom) = guild_kit::PANELS;
        Self(Rect::new(left, top, w - left, h - top - bottom))
    }

    pub fn top(&self) -> i32 {
        self.0.y
    }

    pub fn left(&self) -> i32 {
        self.0.x
    }

    pub fn fits(&self, r: Rect) -> bool {
        self.0.intersect(&r) == r
    }
}

/// A large moon to the left, behind the tower when the window is narrow. Something small
/// with wings is on its way home.
fn moon(c: &mut Canvas, see: &Sight, ox: i32, oy: i32) {
    const R: i32 = 21;
    let x = (ox - 74).max(see.left() + R + 5);
    let y = (oy + 40).max(see.top() + R + 5);
    // A window without room beside the house has none.
    if x > ox - 30 {
        return;
    }
    halo(c, (x, y), (74, 74), MOONLIGHT, 0.34);
    c.disc(x, y, R + 3, alpha(MOONLIGHT, 60));
    c.disc(x, y, R, MOON_DARK);
    c.disc(x - 1, y - 1, R - 1, MOON);
    for (dx, dy, r) in [
        (7, 5, 5),
        (-9, -7, 3),
        (-6, 9, 4),
        (9, -9, 2),
        (-14, 2, 2),
        (0, -2, 2),
    ] {
        c.disc(x + dx, y + dy, r, MOON_DARK);
        c.disc(x + dx + 1, y + dy + 1, r - 1, mix(MOON_DARK, MOON, 90));
    }
    let far = [('k', SKY[2])];
    let flyer = [
        "............k..............",
        "...........kk......k.......",
        "..........kkk.....kk.......",
        ".........kkkk....kkk.......",
        "........kkkkk...kkkk.......",
        ".......kkkkkk..kkkkk....k..",
        "......kkkkkkk.kkkkk...kkkk.",
        ".....kk.k.kkkkkkkk...kkkkkk",
        ".........kkkkkkkkk..kkk....",
        "k......kkkkkkkkkkkkkkk.....",
        ".kk..kkkkkkkkkkkkkkk.......",
        "..kkkkk.....kk.kk..........",
    ];
    c.sprite(&flyer, &far, x - 14, y - 7, false);
}

/// Flat clouds with a moonlit upper edge.
fn clouds(c: &mut Canvas, ox: i32, oy: i32) {
    const PUFFS: [(i32, i32); 5] = [(10, 5), (26, 9), (44, 12), (62, 8), (78, 4)];
    for (x, y, w) in [
        (-118, 62, 74),
        (-196, 18, 90),
        (-150, -44, 64),
        (-40, -66, 88),
        (130, -58, 60),
        (300, -40, 76),
        (508, 28, 84),
        (556, -46, 96),
        (610, 82, 70),
        (690, 40, 90),
        (-300, 70, 90),
    ] {
        let (x, y) = (ox + x, oy + y);
        // A little lighter than the sky it floats in.
        let air = SKY[((y - oy + 170).max(0) / 52).min(6) as usize];
        let body = mix(air, STAR_DIM, 46);
        for (grow, color) in [(0, mix(air, STAR_DIM, 130)), (1, body)] {
            for (at, up) in PUFFS {
                let r = up * w / 90;
                let px = x + at * w / 90;
                // Only the half above the flat foot.
                for row in grow..=r {
                    let half = ((r * r - (r - row) * (r - row)) as f32).sqrt() * 1.7;
                    let half = half as i32 - grow;
                    if half > 0 {
                        c.hline(px - half, y - r + row, 2 * half, color);
                    }
                }
            }
        }
        c.hline(x + w / 12, y + 1, w * 3 / 4, alpha(body, 170));
        c.hline(x + w / 4, y + 2, w / 3, alpha(body, 120));
    }
}

/// Another castle on a rock, far away.
fn far_castle(c: &mut Canvas, x: i32, y: i32) {
    let (wall, edge) = (shade(PEAK_NEAR, 70), mix(PEAK_NEAR_LIT, STAR_DIM, 60));
    for i in 0..84 {
        let half = 22 + i * 4 / 6 + pick(i / 4, 5, 7) - i32::from(i < 5) * 4;
        c.hline(x + 26 - half, y + i, half * 2, wall);
    }
    // The way up, with a lamp at every bend.
    let bends = [(14, 0), (34, 10), (10, 21), (44, 32), (8, 43)];
    for pair in bends.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        for up in 0..2 {
            c.line(
                x + x0,
                y + y0 + up,
                x + x1,
                y + y1 + up,
                mix(wall, edge, 70),
            );
        }
    }
    for (dx, dy) in &bends[1..] {
        c.rect(x + dx, y + dy - 3, 1, 2, WINDOW_LIT);
        c.set(x + dx, y + dy - 1, edge);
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

/// One of three rows of firs, the nearest the darkest.
fn firs(c: &mut Canvas, ox: i32, oy: i32, row: i32) {
    let (gap, low, tall, color) = [
        (7, 254, 20, FOREST_FAR),
        (13, 278, 26, FOREST),
        (17, 292, 36, FOREST_NEAR),
    ][row as usize];
    let w = c.width();
    c.rect(0, oy + low - 4, w, GROUND - low + 4, color);
    for n in (-ox).div_euclid(gap) - 2..=(w - ox).div_euclid(gap) + 2 {
        let x = ox + n * gap + pick(n, row, gap as u32 / 2 + 1);
        let h = tall * (60 + pick(n, row + 20, 45)) / 100;
        fir(c, x, oy + low, h, color);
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

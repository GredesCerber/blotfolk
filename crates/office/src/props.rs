//! Shared furniture and building parts. Coordinates are scene pixels; `floor` is the
//! line of the feet, furniture stands four pixels behind it.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade, tint};

use crate::colors::*;

/// Small stable noise for planned irregularities.
pub fn noise(a: i32, b: i32, seed: u32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) >> 4
}

/// Dark line around a thing, tinted by its colour.
pub fn edge(color: Color) -> Color {
    shade(color, 175)
}

/// An outlined box lit from the upper left: the base of most furniture.
pub fn block(c: &mut Canvas, r: Rect, color: Color) {
    c.soft_rect(r, edge(color));
    plate(c, r.inset(1), color);
}

/// The same without the outline, for things far away or inside others.
pub fn plate(c: &mut Canvas, r: Rect, color: Color) {
    c.fill(r, color);
    c.vline(r.right() - 1, r.y, r.h, shade(color, 55));
    c.hline(r.x, r.bottom() - 1, r.w, shade(color, 70));
    c.vline(r.x, r.y, r.h, tint(color, 26));
    c.hline(r.x, r.y, r.w, tint(color, 60));
}

/// A sunken area: dark at the top and left.
pub fn hollow(c: &mut Canvas, r: Rect, color: Color) {
    c.fill(r, color);
    c.hline(r.x, r.y, r.w, shade(color, 90));
    c.vline(r.x, r.y, r.h, shade(color, 60));
    c.hline(r.x, r.bottom() - 1, r.w, tint(color, 30));
}

// ---------------------------------------------------------------- walls and floors

/// Bricks of 8x4 with a joint of one pixel.
pub fn bricks(c: &mut Canvas, r: Rect, color: Color, seed: u32) {
    let joint = shade(color, 58);
    c.fill(r, joint);
    c.within(r, |c| {
        for row in 0..=r.h / 4 {
            let shift = if row % 2 == 0 { 0 } else { -4 };
            for col in 0..=r.w / 8 + 1 {
                let n = noise(col, row, seed);
                let tone = match n % 9 {
                    0 => shade(color, 30),
                    1 => tint(color, 22),
                    2 => mix(color, rgb(0x7A5A7A), 60),
                    _ => color,
                };
                let (x, y) = (col * 8 + shift, row * 4);
                c.rect(x, y, 7, 3, tone);
                c.hline(x, y, 6, tint(tone, 16));
            }
        }
    });
}

/// Framed wall panels up to the skirting.
pub fn panelling(c: &mut Canvas, r: Rect, color: Color, step: i32) {
    c.fill(r, color);
    c.hline(r.x, r.y, r.w, tint(color, 90));
    c.hline(r.x, r.y + 1, r.w, tint(color, 36));
    c.hline(r.x, r.y + 2, r.w, shade(color, 70));
    let count = (r.w / step).max(1);
    for i in 0..count {
        let x0 = r.x + r.w * i / count;
        let x1 = r.x + r.w * (i + 1) / count;
        let p = Rect::new(x0 + 3, r.y + 6, x1 - x0 - 6, r.h - 9);
        c.fill(p, shade(color, 22));
        c.hline(p.x, p.y, p.w, shade(color, 80));
        c.vline(p.x, p.y, p.h, shade(color, 80));
        c.hline(p.x, p.bottom() - 1, p.w, tint(color, 40));
        c.vline(p.right() - 1, p.y, p.h, tint(color, 24));
    }
}

/// Wooden floor seen a little from above, eight rows deep.
pub fn planks(c: &mut Canvas, x0: i32, x1: i32, floor: i32, color: Color) {
    let y = floor - 4;
    let w = x1 - x0;
    c.rect(x0, y, w, 8, color);
    for (row, dy) in [0, 2, 5].into_iter().enumerate() {
        let h = [2, 3, 3][row];
        let mut x = x0 - (noise(row as i32, floor, 3) % 30) as i32;
        let mut i = 0;
        while x < x1 {
            let n = noise(i, row as i32, floor as u32);
            let len = 26 + (n % 22) as i32;
            let tone = match n / 32 % 5 {
                0 => shade(color, 22),
                1 => tint(color, 24),
                _ => color,
            };
            let (a, b) = (x.max(x0), (x + len).min(x1));
            if b > a {
                c.rect(a, y + dy, b - a, h, tone);
                if x >= x0 {
                    c.vline(x, y + dy, h, shade(color, 80));
                }
            }
            x += len;
            i += 1;
        }
        c.hline(x0, y + dy + h - 1, w, shade(color, 48));
    }
    c.hline(x0, y, w, shade(color, 90));
    c.hline(x0, floor + 3, w, tint(color, 60));
}

/// Checkered tiles in perspective.
pub fn tiles(c: &mut Canvas, x0: i32, x1: i32, floor: i32, light: Color, dark: Color) {
    let y = floor - 4;
    for (row, (dy, h)) in [(0, 2), (2, 3), (5, 3)].into_iter().enumerate() {
        for x in x0..x1 {
            let odd = (x.div_euclid(12) + row as i32) & 1 == 0;
            c.vline(x, y + dy, h, if odd { light } else { dark });
        }
    }
    c.hline(x0, y, x1 - x0, shade(dark, 70));
    c.hline(x0, floor + 3, x1 - x0, tint(light, 50));
}

pub fn skirting(c: &mut Canvas, x0: i32, x1: i32, floor: i32, color: Color) {
    c.rect(x0, floor - 8, x1 - x0, 4, color);
    c.hline(x0, floor - 8, x1 - x0, tint(color, 60));
    c.hline(x0, floor - 5, x1 - x0, shade(color, 60));
}

/// Soft shadow under furniture that stands on the floor.
pub fn ground(c: &mut Canvas, x: i32, w: i32, floor: i32) {
    c.rect(x - 1, floor - 1, w + 2, 1, alpha(rgb(0x1A1030), 110));
    c.rect(x, floor, w + 1, 1, alpha(rgb(0x1A1030), 60));
}

/// A rug with fringes lying on the floor strip.
pub fn rug(c: &mut Canvas, x0: i32, x1: i32, floor: i32, color: Color) {
    let (y, w) = (floor - 3, x1 - x0);
    c.rect(x0, y, w, 5, color);
    c.hline(x0, y, w, shade(color, 50));
    c.hline(x0, y + 4, w, shade(color, 70));
    c.hline(x0 + 2, y + 1, w - 4, tint(color, 70));
    for x in (x0 + 4..x1 - 4).step_by(6) {
        c.rect(x, y + 2, 3, 1, tint(color, 110));
        c.set(x + 1, y + 3, tint(color, 60));
    }
    for y in [y, y + 2, y + 4] {
        c.set(x0 - 1, y, PAPER);
        c.set(x1, y, PAPER);
    }
}

// ---------------------------------------------------------------- windows

/// Frame of a window with `cols` x `rows` panes; the glass is left untouched.
pub fn window_frame(c: &mut Canvas, r: Rect, cols: i32, rows: i32, color: Color) {
    let out = Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4);
    c.frame(out, edge(color));
    c.frame(out.inset(1), color);
    c.hline(out.x + 1, out.y + 1, out.w - 2, tint(color, 60));
    for i in 1..cols {
        let x = r.x + r.w * i / cols;
        c.vline(x, r.y, r.h, color);
    }
    for i in 1..rows {
        let y = r.y + r.h * i / rows;
        c.hline(r.x, y, r.w, color);
        c.hline(r.x, y + 1, r.w, shade(color, 110));
    }
    // Sill.
    let s = Rect::new(r.x - 4, r.bottom() + 1, r.w + 8, 4);
    c.fill(s, color);
    c.hline(s.x, s.y, s.w, tint(color, 100));
    c.hline(s.x, s.y + 3, s.w, edge(color));
}

/// A slanted shine on glass.
pub fn glint(c: &mut Canvas, r: Rect) {
    let white = alpha(rgb(0xFFF6E8), 34);
    c.within(r, |c| {
        for y in 0..r.h {
            let x = r.w * 2 / 3 - y / 2;
            c.rect(x, y, 4, 1, white);
            c.rect(x + 6, y, 1, 1, white);
        }
    });
}

/// One half of a curtain gathered at the side; `flip` for the right one.
pub fn curtain(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, color: Color, flip: bool) {
    for i in 0..w {
        let tone = match i % 4 {
            0 => tint(color, 34),
            1 => color,
            2 => shade(color, 34),
            _ => shade(color, 76),
        };
        let px = if flip { x + w - 1 - i } else { x + i };
        // The inner folds are tied up at two thirds of the height.
        let tie = h * 2 / 3;
        let from = if i > w / 2 { (i - w / 2) * 3 } else { 0 };
        c.vline(px, y, tie - from, tone);
        if i <= w / 2 {
            c.vline(px, y + tie, h - tie, tone);
        }
    }
    let band = if flip { x + w - 1 - w / 2 } else { x };
    c.rect(band, y + h * 2 / 3, w / 2 + 1, 2, BRASS);
}

// ---------------------------------------------------------------- lamps

/// Hanging lamp: cord and dome shade, `y` is the lower rim. The bulb is separate.
pub fn pendant(c: &mut Canvas, x: i32, ceiling: i32, y: i32, half: i32, color: Color) {
    c.vline(x, ceiling, y - ceiling - 6, shade(IRON, 60));
    c.rect(x - 1, y - 8, 3, 2, BRASS);
    let line = edge(color);
    let widths = [half / 3, half * 3 / 5, half * 4 / 5, half - 1, half, half];
    for (i, w) in widths.into_iter().enumerate() {
        let py = y - 6 + i as i32;
        c.rect(x - w - 1, py, 2 * w + 3, 1, line);
        c.rect(x - w, py, 2 * w + 1, 1, color);
        c.rect(x - w, py, w / 2 + 1, 1, tint(color, 70));
        c.rect(x + w - w / 3, py, w / 3 + 1, 1, shade(color, 60));
    }
    c.rect(x - half - 1, y, 2 * half + 3, 1, line);
}

/// Bulb and halo under a pendant.
pub fn bulb(c: &mut Canvas, x: i32, y: i32, half: i32) {
    c.rect(x - half + 1, y, 2 * half - 1, 1, LAMP_WARM);
    c.rect(x - 2, y, 5, 2, BULB);
    c.rect(x - 1, y + 2, 3, 1, LAMP_WARM);
    c.glow(x, y + 2, half + 5, rgb(0x6A4A20), 90);
}

/// Small wall lamp, light goes up and down.
pub fn sconce(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x - 1, y + 5, 3, 3, BRASS);
    c.set(x, y + 8, shade(BRASS, 60));
    c.rect(x - 3, y, 7, 5, edge(BRASS));
}

pub fn sconce_light(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x - 2, y, 5, 5, LAMP_WARM);
    c.rect(x - 1, y + 1, 3, 3, BULB);
    c.glow(x, y + 2, 12, rgb(0x6A4A20), 110);
}

// ---------------------------------------------------------------- books, paper, pictures

/// A row of books standing on `bottom`, up to `h` high.
pub fn books(c: &mut Canvas, x0: i32, x1: i32, bottom: i32, h: i32, seed: u32) {
    let mut x = x0;
    let mut i = 0;
    while x < x1 {
        let n = noise(i, bottom, seed);
        i += 1;
        let kind = n % 16;
        let w = 2 + (n >> 4) as i32 % 3;
        if kind == 0 {
            // A gap with a leaning book.
            if x + 6 <= x1 {
                let color = BOOKS[(n >> 8) as usize % BOOKS.len()];
                for k in 0..h - 3 {
                    let dx = k * 4 / (h - 3);
                    c.rect(x + dx, bottom - 1 - k, 2, 1, color);
                    c.set(x + dx, bottom - 1 - k, tint(color, 50));
                }
            }
            x += 7;
            continue;
        }
        if kind == 1 && x + 9 <= x1 {
            // A flat pile.
            for k in 0..2 + (n >> 6) as i32 % 2 {
                let color = BOOKS[(n >> (8 + k)) as usize % BOOKS.len()];
                c.rect(x + k % 2, bottom - 2 - 2 * k, 7, 2, color);
                c.hline(x + k % 2, bottom - 2 - 2 * k, 7, tint(color, 50));
            }
            x += 9;
            continue;
        }
        let w = w.min(x1 - x);
        let tall = h - (n >> 9) as i32 % 4;
        let color = BOOKS[(n >> 12) as usize % BOOKS.len()];
        c.rect(x, bottom - tall, w, tall, color);
        c.vline(x, bottom - tall, tall, tint(color, 46));
        if w > 2 {
            c.vline(x + w - 1, bottom - tall, tall, shade(color, 66));
        }
        if n & 0x1_0000 != 0 && w > 2 {
            // Bands on the spine.
            c.hline(x, bottom - tall + 2, w, tint(color, 110));
            c.hline(x, bottom - 3, w, tint(color, 70));
        }
        x += w;
    }
}

/// An open bookcase: `rows` shelves, each with its books.
pub fn bookcase(c: &mut Canvas, r: Rect, rows: i32, color: Color, seed: u32) {
    block(c, r, color);
    let inner = Rect::new(r.x + 3, r.y + 3, r.w - 6, r.h - 5);
    c.fill(inner, shade(color, 150));
    for i in 0..rows {
        let top = inner.y + inner.h * i / rows;
        let bottom = inner.y + inner.h * (i + 1) / rows - 2;
        books(
            c,
            inner.x,
            inner.right(),
            bottom,
            bottom - top - 2,
            seed + i as u32,
        );
        c.rect(inner.x, bottom, inner.w, 2, color);
        c.hline(inner.x, bottom, inner.w, tint(color, 70));
        c.hline(inner.x, top, inner.w, shade(color, 175));
    }
}

/// Lower cupboards with calm doors and small knobs.
pub fn cupboard(c: &mut Canvas, r: Rect, doors: i32, color: Color) {
    block(c, r, color);
    for i in 0..doors {
        let x0 = r.x + 1 + (r.w - 2) * i / doors;
        let x1 = r.x + 1 + (r.w - 2) * (i + 1) / doors;
        let d = Rect::new(x0 + 2, r.y + 4, x1 - x0 - 4, r.h - 8);
        c.fill(d, shade(color, 24));
        c.hline(d.x, d.y, d.w, shade(color, 84));
        c.vline(d.x, d.y, d.h, shade(color, 60));
        c.hline(d.x, d.bottom() - 1, d.w, tint(color, 34));
        if i > 0 {
            c.vline(x0, r.y + 2, r.h - 4, shade(color, 100));
        }
        let knob = if i % 2 == 0 { d.right() - 2 } else { d.x + 1 };
        c.rect(knob, r.y + r.h / 2 - 1, 1, 2, BRASS);
    }
}

/// Picture frame; the picture itself is painted by `inside`.
pub fn framed(c: &mut Canvas, r: Rect, color: Color, inside: impl FnOnce(&mut Canvas, i32, i32)) {
    c.rect(r.x + 1, r.bottom(), r.w, 1, alpha(rgb(0x1A1030), 90));
    block(c, r, color);
    let i = r.inset(2);
    c.fill(i, PAPER);
    c.within(i, |c| inside(c, i.w, i.h));
}

/// A certificate: lines of text and a seal.
pub fn certificate(c: &mut Canvas, r: Rect) {
    framed(c, r, BRASS, |c, w, h| {
        c.hline(w / 2 - 2, 1, 5, shade(PAPER, 130));
        for y in (3..h - 1).step_by(2) {
            c.hline(2, y, w - 5, shade(PAPER, 56));
        }
        c.rect(w - 4, h - 3, 2, 2, RED);
    });
}

/// A pile of papers and books on `bottom`.
pub fn pile(c: &mut Canvas, x: i32, bottom: i32, w: i32, count: i32, seed: u32) {
    for k in 0..count {
        let n = noise(k, x, seed);
        let color = if n.is_multiple_of(3) {
            PAPER
        } else {
            BOOKS[n as usize % BOOKS.len()]
        };
        let dx = (n >> 5) as i32 % 3 - 1;
        let y = bottom - 2 * (k + 1);
        c.rect(x + dx, y, w, 2, color);
        c.hline(x + dx, y, w, tint(color, 80));
        c.set(x + dx + w - 1, y + 1, shade(color, 90));
    }
}

/// Cardboard box with a label.
pub fn carton(c: &mut Canvas, r: Rect) {
    let color = rgb(0xC09262);
    block(c, r, color);
    c.rect(r.x + r.w / 2 - 2, r.y + 1, 4, r.h - 2, tint(color, 44));
    c.rect(r.x + 2, r.bottom() - 5, 4, 2, PAPER);
}

// ---------------------------------------------------------------- plants

const PLANT: [(char, Color); 6] = [
    ('g', LEAF),
    ('l', rgb(0x8CC86A)),
    ('d', LEAF_DARK),
    ('o', rgb(0x234A42)),
    ('t', rgb(0x8A6A48)),
    ('f', rgb(0xF08FA8)),
];

/// Pot with its bottom on `bottom`, `w` wide at the rim.
pub fn pot(c: &mut Canvas, x: i32, bottom: i32, w: i32, h: i32, color: Color) {
    let left = x - w / 2;
    c.rect(left + 1, bottom - h + 2, w - 2, h - 2, edge(color));
    c.rect(left + 2, bottom - h + 2, w - 4, h - 3, color);
    c.vline(left + w - 3, bottom - h + 2, h - 3, shade(color, 70));
    c.vline(left + 2, bottom - h + 2, h - 3, tint(color, 50));
    block(c, Rect::new(left, bottom - h, w, 4), color);
}

/// Broad leaves on long stems, about 22 wide and 30 high with the pot.
pub fn monstera(c: &mut Canvas, x: i32, bottom: i32, color: Color) {
    const ART: [&str; 22] = [
        "........ooo...........",
        ".......oglgo...oo.....",
        "..ooo.oglllgo.oglo....",
        ".oglgooggllgooglllo...",
        "ogllloogdlgdooglllgo..",
        "oglllgo.odgdo.ogllgo..",
        "ogdllgo..odo..ogdlgo..",
        ".oogdgo..odo.oogdoo...",
        "...oodo..odoodgoo.....",
        ".....odo.ododdo.......",
        "..oo..odooddo..ooo....",
        ".oglo..odddo.oogllo...",
        "oglllo.oddooogglllgo..",
        "ogllgo..odddodggllgo..",
        ".ogdgodoodo.o.odgdgo..",
        "..oodddodo.....oooo...",
        "....ooodddo...........",
        "......oddo............",
        ".......odo............",
        ".......odo............",
        ".......odo............",
        ".......odo............",
    ];
    c.sprite(&ART, &PLANT, x - 9, bottom - 30, false);
    pot(c, x, bottom, 13, 10, color);
}

/// Upright leaves of a snake plant.
pub fn snake_plant(c: &mut Canvas, x: i32, bottom: i32, color: Color) {
    const ART: [&str; 15] = [
        ".....o.....",
        "....olo..o.",
        ".o..olo.olo",
        "olo.oglooglo",
        "olo.oglooglo",
        "oglooglogdo",
        "oglogglogdo",
        ".oglgglgdo.",
        ".oglogdgdo.",
        ".ogdogdgdo.",
        "..odogdgo..",
        "..odogddo..",
        "..odoggdo..",
        "...ooodo...",
        "...ooooo...",
    ];
    c.sprite(&ART, &PLANT, x - 5, bottom - 21, false);
    pot(c, x, bottom, 11, 8, color);
}

/// A small round plant for shelves and sills, about 9 wide.
pub fn herb(c: &mut Canvas, x: i32, bottom: i32, color: Color, flowers: bool) {
    const ART: [&str; 6] = [
        "..olo.oo.",
        ".ollgolgo",
        "olgglggdo",
        "ogflgdgo.",
        ".oggdgdo.",
        "..oodoo..",
    ];
    let mut colors = PLANT;
    if !flowers {
        colors[5].1 = LEAF;
    }
    c.sprite(&ART, &colors, x - 4, bottom - 9, false);
    c.rect(x - 2, bottom - 4, 5, 4, edge(color));
    c.rect(x - 1, bottom - 4, 3, 3, color);
    c.hline(x - 2, bottom - 4, 5, tint(color, 50));
}

/// Ivy that hangs from `(x, y)`.
pub fn ivy(c: &mut Canvas, x: i32, y: i32, strands: &[i32]) {
    for (i, len) in strands.iter().enumerate() {
        let sx = x + 3 * i as i32;
        for k in 0..*len {
            let n = noise(k, sx, 8);
            let wave = [0, 0, 1, 1][(k / 2 % 4) as usize];
            c.set(sx + wave, y + k, LEAF_DARK);
            if k % 3 == i as i32 % 3 {
                let side = if k % 2 == 0 { -1 } else { 1 };
                let color = if n.is_multiple_of(3) {
                    rgb(0x8CC86A)
                } else {
                    LEAF
                };
                c.rect(sx + wave + side, y + k, 2, 2, color);
            }
        }
    }
}

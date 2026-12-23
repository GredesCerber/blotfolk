//! The evening outside: sky, moon, clouds and the far city. One picture in scene
//! coordinates, seen through every window and around the house.

use guild_core::layout::{HEIGHT, WIDTH};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade, tint};

use crate::props::noise;

/// Height and colour, from the top down.
const SKY: [(i32, Color); 8] = [
    (-150, rgb(0x171534)),
    (-40, rgb(0x201C48)),
    (30, rgb(0x2F2862)),
    (75, rgb(0x473578)),
    (108, rgb(0x73498E)),
    (134, rgb(0xAE6494)),
    (156, rgb(0xE08C8C)),
    (190, rgb(0xEFA581)),
];

pub fn sky_color(y: i32) -> Color {
    let last = SKY[SKY.len() - 1];
    if y <= SKY[0].0 {
        return SKY[0].1;
    }
    SKY.windows(2).find(|w| y < w[1].0).map_or(last.1, |w| {
        let t = (y - w[0].0) * 255 / (w[1].0 - w[0].0);
        mix(w[0].1, w[1].1, t as u8)
    })
}

/// The moon stands in the window of the study.
const MOON: (i32, i32) = (441, 38);

/// Paints the whole canvas; the scene's corner is at `(ox, oy)`.
pub fn paint(c: &mut Canvas, ox: i32, oy: i32) {
    let (w, h) = (c.width(), c.height());
    for y in 0..h {
        for x in 0..w {
            // Bands of seven rows, two of them dithered.
            let bias = [[0, 4], [6, 2]][((y - oy) & 1) as usize][((x - ox) & 1) as usize] / 3;
            let band = (y - oy + bias).div_euclid(7) * 7;
            c.set(x, y, sky_color(band));
        }
    }
    let seen = Rect::new(-ox, -oy, w, h);
    stars(c, ox, oy, seen);
    moon(c, ox + MOON.0, oy + MOON.1);
    clouds(c, ox, oy, seen);
    for layer in &LAYERS {
        skyline(c, ox, oy, seen, layer);
    }
}

/// The picture behind the scene itself, for the windows.
pub fn behind_scene() -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    paint(&mut c, 0, 0);
    c
}

fn stars(c: &mut Canvas, ox: i32, oy: i32, seen: Rect) {
    const CELL: (i32, i32) = (13, 12);
    for cy in seen.y.div_euclid(CELL.1)..=(seen.bottom().min(96)).div_euclid(CELL.1) {
        for cx in seen.x.div_euclid(CELL.0)..=seen.right().div_euclid(CELL.0) {
            let n = noise(cx, cy, 5);
            if n % 7 < 1 {
                continue;
            }
            let x = cx * CELL.0 + (n >> 4) as i32 % CELL.0;
            let y = cy * CELL.1 + (n >> 12) as i32 % CELL.1;
            if y > 92 {
                continue;
            }
            let sky = sky_color(y);
            let bright = n % 19 == 3 && y < 60;
            let white = rgb(0xFFF1DC);
            c.set(
                ox + x,
                oy + y,
                mix(sky, white, if bright { 240 } else { 130 }),
            );
            if bright {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    c.set(ox + x + dx, oy + y + dy, mix(sky, white, 90));
                }
            }
        }
    }
}

fn moon(c: &mut Canvas, x: i32, y: i32) {
    c.glow(x, y, 26, rgb(0x6A5A9C), 60);
    c.disc(x, y, 9, rgb(0xE9D3B0));
    c.disc(x - 1, y - 1, 8, rgb(0xFBEBC8));
    let crater = rgb(0xE4CDA8);
    c.rect(x - 4, y - 4, 3, 2, crater);
    c.rect(x + 2, y - 1, 3, 3, crater);
    c.rect(x - 3, y + 3, 2, 2, crater);
    c.set(x + 1, y - 6, crater);
}

fn clouds(c: &mut Canvas, ox: i32, oy: i32, seen: Rect) {
    // Long flat clouds, lit from below by the last sun.
    const LANES: [(i32, i32, i32); 6] = [
        (-96, 210, 74),
        (-52, 260, 96),
        (6, 150, 52),
        (44, 170, 48),
        (84, 170, 70),
        (118, 150, 88),
    ];
    for (lane, (y, period, length)) in LANES.into_iter().enumerate() {
        let lane = lane as i32;
        let from = (seen.x - length * 2).div_euclid(period);
        for i in from..=seen.right().div_euclid(period) {
            let n = noise(i, lane, 11) as i32;
            let x = ox + i * period + (n >> 3) % 70;
            let y = oy + y + (n >> 9) % 14;
            let len = length + (n >> 14) % 40 - 20;
            let sky = sky_color(y - oy);
            let body = mix(sky, rgb(0x8C5C9C), 90);
            let low = mix(sky, rgb(0xF0988E), if y - oy > 60 { 130 } else { 60 });
            c.rect(x + len / 6, y - 2, len / 3, 2, body);
            c.rect(x + len / 2, y - 1, len / 4, 1, body);
            c.rect(x, y, len, 2, body);
            c.rect(x + len / 8, y + 2, len * 5 / 8, 1, low);
            c.rect(x + 3, y + 1, len / 3, 1, low);
            c.rect(x - 8, y + 1, 6, 1, body);
            c.rect(x + len + 3, y, 7, 1, body);
        }
    }
}

struct Layer {
    seed: u32,
    width: (i32, i32),
    top: (i32, i32),
    color: Color,
    /// Colour of lit windows and how many of 16 are lit.
    lit: (Color, u32),
    gables: bool,
}

const LAYERS: [Layer; 3] = [
    Layer {
        seed: 21,
        width: (14, 30),
        top: (120, 156),
        color: rgb(0x7A5090),
        lit: (rgb(0xF0B090), 2),
        gables: false,
    },
    Layer {
        seed: 34,
        width: (16, 34),
        top: (134, 164),
        color: rgb(0x48346A),
        lit: (rgb(0xFFC67C), 6),
        gables: false,
    },
    Layer {
        seed: 55,
        width: (18, 32),
        top: (152, 186),
        color: rgb(0x2E224E),
        lit: (rgb(0xFFD084), 5),
        gables: true,
    },
];

fn skyline(c: &mut Canvas, ox: i32, oy: i32, seen: Rect, layer: &Layer) {
    let mut x = -1400;
    let mut i = 0;
    while x < seen.right() {
        let n = noise(i, 0, layer.seed) as i32 & 0xFF_FFFF;
        let w = layer.width.0 + n % (layer.width.1 - layer.width.0);
        let top = layer.top.0 + (n >> 6) % (layer.top.1 - layer.top.0);
        if x + w + 8 > seen.x {
            house(c, ox + x, oy + top, w, oy + 300, layer, n);
        }
        x += w + i32::from(n & 3 == 0) * 3;
        i += 1;
    }
}

fn house(c: &mut Canvas, x: i32, top: i32, w: i32, bottom: i32, layer: &Layer, n: i32) {
    let color = layer.color;
    c.rect(x, top, w, bottom - top, color);
    // The side away from the sun.
    c.rect(x + w - 3, top, 3, bottom - top, shade(color, 40));
    c.rect(x, top, w, 1, tint(color, 26));
    match (n >> 12) % 6 {
        0 if layer.gables => {
            for k in 0..w / 2 {
                c.rect(x + k, top - 1 - k * 2 / 3, w - 2 * k, 1, color);
            }
        }
        1 if layer.gables => {
            // Stepped gable.
            for k in 1..4 {
                c.rect(x + k * 3, top - 3 * k, (w - 6 * k).max(3), 3, color);
            }
        }
        0 => {
            // A mast with a red light.
            c.vline(x + w / 2, top - 13, 13, color);
            c.set(x + w / 2, top - 14, rgb(0xFF7468));
        }
        1 => {
            c.oval(Rect::new(x + 2, top - (w - 4) / 2, w - 4, w - 4), color);
            c.vline(x + w / 2, top - w / 2 - 5, 7, color);
        }
        2 => c.rect(x + 3, top - 5, w / 3, 5, color),
        3 => {
            c.rect(x + w / 2, top - 4, 4, 4, color);
            c.rect(x + 3, top - 7, 3, 7, color);
        }
        4 if !layer.gables => {
            for k in 0..w / 2 {
                c.rect(x + k, top - 1 - 2 * k, w - 2 * k, 2, color);
            }
        }
        _ => {}
    }
    let (light, share) = layer.lit;
    let dim = mix(color, light, 34);
    for (row, wy) in (top + 5..bottom - 8).step_by(7).enumerate() {
        for (col, wx) in (x + 3..x + w - 4).step_by(5).enumerate() {
            let k = noise(col as i32, row as i32, n as u32);
            let glass = if k % 16 < share { light } else { dim };
            c.rect(wx, wy, 2, 3, glass);
        }
    }
}

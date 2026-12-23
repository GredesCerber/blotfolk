//! The narrow old houses at both sides of ours, seen from the street.

use guild_core::layout::WIDTH;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, rgb, shade, tint};

use crate::around::SLATE;
use crate::colors::*;
use crate::props::noise;

struct Facade {
    w: i32,
    top: i32,
    color: Color,
    gable: u8,
}

const FACADES: [Facade; 6] = [
    Facade {
        w: 82,
        top: 62,
        color: rgb(0x6B4460),
        gable: 0,
    },
    Facade {
        w: 66,
        top: 104,
        color: rgb(0x4C5478),
        gable: 1,
    },
    Facade {
        w: 90,
        top: 34,
        color: rgb(0x74505A),
        gable: 2,
    },
    Facade {
        w: 74,
        top: 88,
        color: rgb(0x54406E),
        gable: 1,
    },
    Facade {
        w: 86,
        top: 70,
        color: rgb(0x6E5660),
        gable: 0,
    },
    Facade {
        w: 70,
        top: 112,
        color: rgb(0x445A6E),
        gable: 2,
    },
];

pub fn paint(c: &mut Canvas, ox: i32, oy: i32) {
    let mut x = -1;
    let mut i = 0;
    while ox + x > -8 {
        let f = &FACADES[i % 6];
        facade(c, ox + x - f.w, oy, f, i as i32);
        x -= f.w;
        i += 1;
    }
    let mut x = WIDTH + 1;
    let mut i = 3;
    while ox + x < c.width() {
        let f = &FACADES[i % 6];
        facade(c, ox + x, oy, f, i as i32 + 20);
        x += f.w;
        i += 1;
    }
}

/// The front of a narrow old house with its street door.
fn facade(c: &mut Canvas, x: i32, oy: i32, f: &Facade, seed: i32) {
    let (top, bottom) = (oy + f.top, oy + 292);
    let wall = f.color;
    let trim = tint(wall, 60);
    let mid = x + f.w / 2;
    match f.gable {
        0 => {
            // Steps.
            for k in 0..5 {
                let half = f.w / 2 - 6 - k * 7;
                c.rect(mid - half - 1, top - 8 * (k + 1), 2 * half + 2, 9, wall);
                c.rect(mid - half - 2, top - 8 * (k + 1), 2 * half + 4, 2, trim);
            }
        }
        1 => {
            // A bell shape.
            for k in 0..34 {
                let bow = [0, 3, 8, 12, 14, 16, 18, 22][(k / 5) as usize];
                let half = f.w / 2 - 4 - bow;
                c.rect(mid - half, top - k, 2 * half, 1, wall);
                c.rect(mid - half - 1, top - k, 2, 1, trim);
                c.rect(mid + half - 1, top - k, 2, 1, trim);
            }
            c.rect(mid - 9, top - 36, 18, 3, trim);
        }
        _ => {
            // A roof with a cornice.
            for k in 0..22 {
                c.rect(x + 2 + k, top - k, f.w - 4 - 2 * k, 1, shade(SLATE, 40));
                if k % 5 == 0 {
                    c.rect(x + 2 + k, top - k, f.w - 4 - 2 * k, 1, shade(SLATE, 100));
                }
            }
        }
    }
    c.rect(x, top, f.w, bottom - top, wall);
    // Quiet courses of brick.
    for y in (top + 4..bottom).step_by(4) {
        for bx in (x + 2..x + f.w - 8).step_by(8) {
            if noise(bx - x, y - top, seed as u32).is_multiple_of(7) {
                c.rect(bx, y, 7, 3, shade(wall, 22));
            }
        }
    }
    c.vline(x, top, bottom - top, shade(wall, 130));
    c.vline(x + f.w - 1, top, bottom - top, shade(wall, 130));
    c.vline(x + 1, top, bottom - top, tint(wall, 20));
    c.rect(x - 1, top, f.w + 2, 3, trim);
    c.hline(x - 1, top + 3, f.w + 2, shade(wall, 120));
    if f.gable < 2 {
        pane(c, mid - 5, top - 14, 11, 12, trim, seed * 7 + 5);
    }
    // Rows of windows, the street floor has a door and a shop window.
    let count = if f.w > 78 { 3 } else { 2 };
    let mut row = 0;
    let mut y = top + 14;
    while y + 40 < oy + 236 {
        for k in 0..count {
            let wx = x + f.w * (2 * k + 1) / (2 * count) - 7;
            pane(c, wx, y, 14, 24, trim, seed * 31 + row * 5 + k);
        }
        y += 44;
        row += 1;
    }
    ground_floor(c, x, oy + 292, f, seed);
}

fn pane(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, trim: Color, n: i32) {
    let k = noise(n, 3, 71);
    let lit = k % 5 < 3;
    c.rect(x - 2, y - 2, w + 4, h + 3, trim);
    let g = Rect::new(x, y, w, h);
    if lit {
        let (a, b) = [
            (rgb(0xFFD98E), rgb(0xF2A65A)),
            (rgb(0xF6BE74), rgb(0xD9854E)),
            (rgb(0xE8C8A0), rgb(0xC98C78)),
        ][(k >> 4) as usize % 3];
        c.gradient(g, a, b, 3);
        match (k >> 8) % 4 {
            0 => {
                let color = rgb(0xB8564E);
                c.rect(x, y, 3, h, color);
                c.rect(x + w - 3, y, 3, h, color);
            }
            1 => {
                c.rect(x + 3, y + h - 6, 5, 4, rgb(0x5A7A4A));
                c.rect(x + 4, y + h - 2, 3, 2, rgb(0x7A4238));
            }
            2 => c.rect(x, y, w, h / 3, rgb(0xD98E60)),
            _ => {
                // Somebody is at home.
                c.disc(x + w / 2 + 2, y + h - 6, 2, rgb(0x6A3A48));
                c.rect(x + w / 2 - 1, y + h - 3, 7, 3, rgb(0x6A3A48));
            }
        }
        c.glow(x + w / 2, y + h / 2, h / 2 + 7, rgb(0x4A2C18), 80);
    } else {
        c.gradient(g, rgb(0x2E2656), rgb(0x55407A), 3);
        c.line(x + 2, y + h - 3, x + w - 3, y + 3, rgb(0x6E5890));
    }
    c.vline(x + w / 2, y, h, trim);
    c.hline(x, y + h / 3, w, trim);
    c.rect(x - 3, y + h, w + 6, 2, tint(trim, 40));
    c.hline(x - 3, y + h + 2, w + 6, shade(trim, 150));
}

fn ground_floor(c: &mut Canvas, x: i32, street: i32, f: &Facade, seed: i32) {
    let y = street - 52;
    let trim = tint(f.color, 60);
    c.rect(x, y - 4, f.w, 3, trim);
    c.hline(x, y - 1, f.w, shade(f.color, 130));
    let left = seed % 2 == 0;
    let door = if left { x + 8 } else { x + f.w - 26 };
    let color = [rgb(0x3F6A62), rgb(0x7A3A48), rgb(0x40508A)][seed as usize % 3];
    c.rect(door - 2, y + 4, 22, 48, trim);
    c.rect(door, y + 6, 18, 8, rgb(0xF2B56A));
    c.rect(door, y + 16, 18, 34, shade(color, 120));
    c.rect(door + 1, y + 17, 16, 32, color);
    c.rect(door + 3, y + 20, 12, 10, shade(color, 60));
    c.rect(door + 3, y + 34, 12, 12, shade(color, 60));
    c.rect(door + 14, y + 31, 2, 2, BRASS);
    c.rect(door - 4, street - 3, 26, 3, tint(shade(STONE, 90), 10));
    // Shop window with a striped awning.
    let (sx, sw) = if left {
        (x + 34, f.w - 42)
    } else {
        (x + 8, f.w - 42)
    };
    let g = Rect::new(sx, y + 14, sw, 28);
    c.rect(g.x - 2, g.y - 2, g.w + 4, g.h + 4, trim);
    c.gradient(g, rgb(0xFFE0A0), rgb(0xEFA45C), 4);
    for k in 0..sw / 9 {
        let n = noise(k, seed, 88) as i32;
        let h = 4 + n % 8;
        let color = BOOKS[(n >> 4) as usize % BOOKS.len()];
        c.rect(g.x + 2 + 9 * k, g.bottom() - h, 6, h, shade(color, 30));
    }
    c.hline(g.x, g.bottom() - 9, g.w, rgb(0xB0704A));
    let stripe = [rgb(0xB8564E), rgb(0x4F8C80), rgb(0x8A62A8)][(seed as usize + 1) % 3];
    for k in 0..7 {
        for px in g.x - 2 - k / 2..g.right() + 2 + k / 2 {
            let color = if (px - g.x).div_euclid(5) % 2 == 0 {
                stripe
            } else {
                rgb(0xCDB6B0)
            };
            c.set(px, y + 7 + k, if k == 6 { shade(color, 70) } else { color });
        }
    }
    c.oval(
        Rect::new(g.x - 6, street + 1, g.w + 12, 9),
        alpha(LIGHT_WARM, 40),
    );
}

//! The beast of failed checks: a bog drake that wears the broken seals of checks that
//! did not hold. It glows through its cracks and falls apart into gold.

use guild_core::stage::Monster;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb};

use crate::colors::*;
use crate::paint::{hash, outline, pick, step};

const SIZE: (i32, i32) = (54, 52);
/// The point between the feet on the small canvas.
const FEET: (i32, i32) = (28, 50);

const HIDE: Tones = Tones {
    dark: rgb(0x2C4B52),
    base: rgb(0x44765F),
    light: rgb(0x74A766),
};
const SEAL: Tones = Tones {
    dark: rgb(0x8C1F3A),
    base: rgb(0xD23B45),
    light: rgb(0xF57C6A),
};

pub fn paint(c: &mut Canvas, m: &Monster, x: i32, y: i32, time: f32) {
    if let Some(t) = m.beaten {
        return fall(c, x, y, t);
    }
    // A round of the fight lasts three seconds: a blow a second, each pushes it back a
    // little; one of them strikes a spark, and once it answers with fire.
    let k = step(time, 6.0) % 18;
    let back = match (m.fought, k % 6) {
        (true, 3) => 2,
        (true, 4) => 1,
        _ => 0,
    };
    let breath = i32::from(step(time, 1.7) % 2 == 0);
    let body = draw(breath, m.fought, step(time, 3.0));
    // It climbs out of the ground at first.
    let hidden = ((0.4 - m.age).max(0.0) * 120.0) as i32;
    shadow(c, x, y);
    let part = Rect::new(0, 0, SIZE.0, SIZE.1 - hidden);
    c.blit_part(&body, part, x - FEET.0 + back, y - FEET.1 + hidden, false);
    if m.fought && (3..6).contains(&k) {
        clash(c, x - 15, y - 16, k - 3);
    }
    if m.fought && (11..14).contains(&k) {
        breathe_fire(c, x - 25, y - 23, k - 11);
    }
}

/// Where the blade meets the hide: a small star that flies apart.
fn clash(c: &mut Canvas, x: i32, y: i32, k: i32) {
    let reach = [2, 4, 0][k.clamp(0, 2) as usize];
    if reach > 0 {
        c.hline(x - reach, y, 2 * reach + 1, FIRE_YELLOW);
        c.vline(x, y - reach, 2 * reach + 1, FIRE_YELLOW);
        c.rect(x - 1, y - 1, 3, 3, FIRE_WHITE);
    }
    if k > 0 {
        let far = 2 + 2 * k;
        for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            c.set(x + dx * far, y + dy * far, FIRE);
        }
    }
}

fn shadow(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x - 17, y - 1, 36, 1, alpha(rgb(0x100A20), 110));
    c.rect(x - 20, y, 41, 1, alpha(rgb(0x100A20), 80));
}

fn flash(body: &mut Canvas, strength: u8) {
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let color = body.get(x, y);
            if color >> 24 == 255 {
                body.set(x, y, mix(color, FIRE_WHITE, strength));
            }
        }
    }
}

/// An oval with a lit upper left and a shaded lower right.
fn lump(c: &mut Canvas, r: Rect, t: &Tones) {
    c.oval(r, t.dark);
    c.oval(Rect::new(r.x, r.y, r.w - 2, r.h - 2), t.base);
    c.oval(Rect::new(r.x + 2, r.y + 1, r.w / 2, r.h / 3), t.light);
}

fn draw(breath: i32, angry: bool, k: i32) -> Canvas {
    let mut c = Canvas::new(SIZE.0, SIZE.1);
    // Six rows above the head are for the seals.
    let area = Rect::new(0, 6, SIZE.0, SIZE.1 - 6);
    c.within(area, |c| body(c, -breath, angry, k));
    c.within(Rect::new(0, 0, SIZE.0, SIZE.1), |c| crown(c, 6 - breath));
    outline(&mut c);
    c
}

/// `b` moves everything that breathes.
fn body(c: &mut Canvas, b: i32, angry: bool, k: i32) {
    tail(c);
    wing(c, b);
    // Hind leg, body, belly.
    lump(c, Rect::new(31, 30, 14, 13), &HIDE);
    lump(c, Rect::new(14, 15 + b, 31, 27 - b), &HIDE);
    c.oval(Rect::new(14, 24 + b, 14, 18 - b), rgb(0x9DB07A));
    c.oval(Rect::new(13, 24 + b, 13, 17 - b), rgb(0xC8CE96));
    for i in 0..4 {
        c.hline(14, 28 + b + i * 3, 11, rgb(0x8A9C6E));
    }
    spikes(c, b);
    for x in [13, 33] {
        c.rect(x, 38, 11, 6, HIDE.base);
        c.hline(x + 1, 38, 8, HIDE.light);
        c.rect(x + 9, 39, 2, 5, HIDE.dark);
        for i in 0..3 {
            c.rect(x - 1 + i * 4, 42, 2, 2, BONE.light);
        }
    }
    arm(c, b);
    head(c, b, angry);
    cracks(c, b, k);
}

fn tail(c: &mut Canvas) {
    for (x, y, r) in [
        (42, 38, 4),
        (46, 36, 3),
        (49, 32, 3),
        (50, 28, 2),
        (49, 24, 2),
    ] {
        c.disc(x, y, r, HIDE.dark);
        c.disc(x - 1, y - 1, r - 1, HIDE.base);
    }
    for (x, y) in [(48, 21), (50, 20), (51, 22)] {
        c.rect(x, y, 2, 2, BONE.base);
    }
}

fn wing(c: &mut Canvas, b: i32) {
    let skin = tones_wing();
    // Torn skin between three bones.
    for (i, (x, y, h)) in [
        (33, 9, 14),
        (37, 5, 17),
        (41, 3, 17),
        (45, 6, 11),
        (48, 10, 5),
    ]
    .into_iter()
    .enumerate()
    {
        c.rect(
            x,
            y + b,
            4,
            h,
            if i % 2 == 0 { skin.base } else { skin.dark },
        );
        c.hline(x, y + b, 4, skin.light);
    }
    c.line(34, 20 + b, 41, 2 + b, HIDE.light);
    c.line(35, 20 + b, 42, 2 + b, HIDE.base);
    c.line(42, 2 + b, 51, 11 + b, HIDE.light);
    c.set(41, 1 + b, BONE.light);
}

fn tones_wing() -> Tones {
    Tones {
        dark: rgb(0x5A2E58),
        base: rgb(0x7F3F68),
        light: rgb(0xB0607A),
    }
}

fn spikes(c: &mut Canvas, b: i32) {
    for (x, y) in [(29, 14), (34, 16), (38, 19), (42, 24)] {
        c.rect(x, y + b, 3, 3, BONE.dark);
        c.rect(x + 1, y - 2 + b, 1, 3, BONE.light);
    }
}

fn arm(c: &mut Canvas, b: i32) {
    lump(c, Rect::new(19, 25 + b, 9, 11), &HIDE);
    c.rect(13, 31 + b, 9, 4, HIDE.base);
    c.hline(13, 31 + b, 8, HIDE.light);
    for i in 0..3 {
        c.rect(10, 30 + b + i * 2, 3, 1, BONE.light);
    }
}

fn head(c: &mut Canvas, b: i32, angry: bool) {
    let open = if angry { 3 } else { 1 };
    // Lower jaw, mouth, upper jaw.
    c.soft_rect(Rect::new(5, 20 + b + open, 17, 5), HIDE.dark);
    c.soft_rect(Rect::new(5, 19 + b + open, 16, 4), HIDE.base);
    c.rect(4, 17 + b, 15, 3 + open, rgb(0x5E1A38));
    c.rect(8, 18 + b + open, 9, 1, rgb(0xE0607A));
    lump(c, Rect::new(9, 6 + b, 21, 16), &HIDE);
    c.soft_rect(Rect::new(2, 11 + b, 16, 7), HIDE.base);
    c.hline(3, 11 + b, 12, HIDE.light);
    c.hline(4, 12 + b, 7, HIDE.light);
    c.rect(4, 13 + b, 2, 1, HIDE.dark);
    // Teeth.
    for x in [3, 7, 11, 15] {
        c.rect(x, 17 + b, 2, 2, BONE.light);
        c.set(x, 19 + b, BONE.light);
    }
    for x in [5, 10, 14] {
        c.rect(x, 18 + b + open, 1, 2, BONE.light);
    }
    // A slit eye under a heavy brow.
    c.rect(12, 10 + b, 7, 5, rgb(0x1B2A38));
    c.rect(13, 11 + b, 5, 3, FIRE_YELLOW);
    c.rect(16, 11 + b, 2, 3, FIRE);
    c.set(13, 11 + b, FIRE_WHITE);
    c.vline(15, 10 + b, 4, rgb(0x2A1020));
    c.line(11, 11 + b, 18, 9 + b, HIDE.dark);
    c.line(11, 10 + b, 18, 8 + b, HIDE.light);
    // Horns that sweep back.
    for i in 0..9 {
        let t = 3 - i / 3;
        c.rect(
            26 + i,
            8 + b - i / 2,
            1,
            t,
            if i % 3 == 2 { BONE.dark } else { BONE.base },
        );
        c.set(26 + i, 8 + b - i / 2, BONE.light);
    }
}

/// A golden band with three broken wax seals on its points.
fn crown(c: &mut Canvas, b: i32) {
    for i in 0..19 {
        let y = 6 + b - i / 9;
        c.rect(
            10 + i,
            y,
            1,
            3,
            if i < 9 { BRASS.light } else { BRASS.base },
        );
        c.set(10 + i, y + 2, BRASS.dark);
    }
    // What is left of three seals: shards with jagged upper edges.
    let shards = [
        [
            "r......", "rr...r.", "Lrr.rr.", "LrrrrrD", "LLrrrrD", ".rrrrD.", "..rDD..",
        ],
        [
            "...r...", "r..rr..", "rr.rrrr", "LrrrrrD", "LLrrrrD", ".rrrrD.", "..rDD..",
        ],
        [
            ".....r.", "..r.rrr", ".rrrrrD", "LrrrrrD", "LLrrrDD", ".rrrrD.", "..rDD..",
        ],
    ];
    let colors = [('r', SEAL.base), ('L', SEAL.light), ('D', SEAL.dark)];
    for ((x, y), art) in [(7, 0), (15, -2), (23, -2)].into_iter().zip(shards) {
        c.sprite(&art, &colors, x, y + b, false);
    }
}

fn cracks(c: &mut Canvas, b: i32, k: i32) {
    let (edge, core) = if k % 4 < 2 {
        (FIRE_RED, FIRE)
    } else {
        (FIRE, FIRE_YELLOW)
    };
    let lines: [&[(i32, i32)]; 3] = [
        &[(27, 21), (30, 24), (29, 27), (33, 30), (32, 34)],
        &[(33, 30), (37, 31)],
        &[(37, 21), (36, 25), (39, 27)],
    ];
    for line in lines {
        for p in line.windows(2) {
            c.line(p[0].0 + 1, p[0].1 + b, p[1].0 + 1, p[1].1 + b, edge);
            c.line(p[0].0, p[0].1 + b, p[1].0, p[1].1 + b, core);
        }
    }
}

/// A small puff to the left that grows with `at`; `(x, y)` is the mouth.
fn breathe_fire(c: &mut Canvas, x: i32, y: i32, at: i32) {
    for (i, (dx, dy, r)) in [(-3, 0, 2), (-7, -1, 3), (-10, 1, 3), (-13, -1, 2)]
        .into_iter()
        .enumerate()
    {
        if i as i32 > at + 1 {
            break;
        }
        let rise = pick(i as i32, at, 2);
        c.disc(x + dx, y + dy - rise, r, FIRE);
        c.disc(x + dx + 1, y + dy - rise, r - 1, FIRE_YELLOW);
        if r > 2 {
            c.set(x + dx + 1, y + dy - rise, FIRE_WHITE);
        }
    }
}

/// Bursts into gold: every piece of the beast flies its own way and turns into a coin.
fn fall(c: &mut Canvas, x: i32, y: i32, t: f32) {
    let mut body = draw(0, true, 0);
    if t < 0.22 {
        flash(&mut body, if step(t, 14.0) % 2 == 0 { 220 } else { 110 });
        c.blit(&body, x - FEET.0 + step(t, 18.0) % 2 * 2 - 1, y - FEET.1);
        return;
    }
    let t = t - 0.22;
    let life = Monster::DEATH - 0.22;
    for cy in 0..SIZE.1 / 3 {
        for cx in 0..SIZE.0 / 3 {
            let color = body.get(cx * 3 + 1, cy * 3 + 1);
            if color >> 24 != 255 {
                continue;
            }
            let r = hash(cx, cy);
            let side = (cx * 3 - FEET.0) as f32 * 1.6 + (r % 21) as f32 - 10.0;
            let up = 40.0 + ((r >> 6) % 50) as f32;
            let px = (x - FEET.0 + cx * 3) as f32 + side * t;
            let py = (y - FEET.1 + cy * 3) as f32 - up * t + 95.0 * t * t;
            let (px, mut py) = (px as i32, py as i32);
            let landed = py > y - 2;
            if landed {
                py = y - 2 + (r >> 12) as i32 % 3;
            }
            let coin = (r >> 9).is_multiple_of(3);
            let left = 1.0 - t / life;
            if left < 0.35 && !(r >> 15).is_multiple_of(3) || left < 0.12 {
                continue;
            }
            if coin {
                let shine = (step(t, 9.0) + cx) % 4 == 0;
                c.rect(px, py, 3, 3, BRASS.base);
                c.rect(px, py, 2, 2, if shine { FIRE_WHITE } else { BRASS.light });
            } else if t < 0.45 {
                c.rect(px, py, 3, 3, color);
            } else {
                let ember: Color = if t < 0.8 { FIRE_YELLOW } else { FIRE };
                c.rect(px, py, 1, 1, ember);
            }
        }
    }
}

//! The bug of a failed check: a fat beetle grown out of error signs and torn cables.

use guild_core::stage::Monster;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade, tint};

use crate::colors::{LED_AMBER, LED_GREEN, PAPER};
use crate::props::noise;

const SHELL: Color = rgb(0xD63B40);
const SKIN: Color = rgb(0xA04A8C);
const LINE: Color = rgb(0x32102E);
const EYE: Color = rgb(0xFFF0A0);
const CABLES: [Color; 3] = [rgb(0x3FA9D8), rgb(0xF0B83C), rgb(0x54B86A)];

/// Seconds between the blows that get through.
const BLOW: f32 = 2.8;

const SIZE: (i32, i32) = (60, 60);
/// Where the feet are on the scratch canvas.
const FEET: (i32, i32) = (31, 52);

/// What the beetle is doing with its body right now.
#[derive(Clone, Copy, Default)]
struct Pose {
    /// Breathing in: the shell is a pixel higher.
    breath: i32,
    /// Which leg is lifted.
    step: i32,
    /// Hit: eyes shut.
    hurt: bool,
    /// Legs in the air.
    kick: bool,
    spark: bool,
}

pub fn paint(c: &mut Canvas, m: &Monster, x: i32, y: i32, time: f32) {
    if let Some(t) = m.beaten {
        die(c, x, y, t);
        return;
    }
    let mut pose = Pose {
        breath: (time * 1.8) as i32 % 2,
        step: (time * 2.5) as i32 % 6,
        spark: (time * 5.0) as i32 % 5 == 0,
        ..Pose::default()
    };
    // It crawls out of the hole.
    let out = ((1.0 - m.age / 0.7).max(0.0) * 14.0) as i32;
    let mut back = 0;
    let mut hit = false;
    if m.fought {
        // A blow gets through every now and then: a push and a small spark.
        match ((time % BLOW) * 9.0) as i32 {
            0 | 1 => (back, hit, pose.hurt) = (2, true, true),
            2 | 3 => (back, pose.hurt) = (1, true),
            _ => pose.step = (time * 5.0) as i32 % 6,
        }
    }
    let body = beetle(pose);
    c.rect(x - 15, y - 1, 32, 2, alpha(rgb(0x100A20), 110));
    c.blit(&body, x - FEET.0 + back + out, y - FEET.1);
    if hit {
        let star = [
            "...y...", ".y.y.y.", "..ywy..", "yywwwyy", "..ywy..", ".y.y.y.", "...y...",
        ];
        let colors = [('y', rgb(0xFFD23F)), ('w', rgb(0xFFFDF5))];
        c.sprite(&star, &colors, x - 25, y - 21, false);
    }
}

/// Falls on its back, kicks, and turns into pixels; a closed ticket is left.
fn die(c: &mut Canvas, x: i32, y: i32, t: f32) {
    let k = (t / Monster::DEATH).clamp(0.0, 1.0);
    let left = x - FEET.0;
    if k < 0.18 {
        let hop = [3, 7, 9][((k / 0.06) as usize).min(2)];
        let mut body = beetle(Pose {
            hurt: true,
            ..Pose::default()
        });
        repaint(&mut body, |color| mix(color, rgb(0xFFF4E0), 120));
        c.blit(&body, left + 2, y - FEET.1 - hop);
        return;
    }
    if k < 0.95 {
        let kick = (t * 10.0) as i32 % 2 == 0 && k < 0.5;
        let body = beetle(Pose {
            hurt: true,
            kick,
            ..Pose::default()
        });
        // Upside down: the shell touches the floor.
        let gone = ((k - 0.45).max(0.0) * 2.1 * 16.0) as u32;
        for py in 0..SIZE.1 {
            for px in 0..SIZE.0 {
                let color = body.get(px, py);
                if color >> 24 == 0 {
                    continue;
                }
                // Blocks of 2x2 leave one after another and float up.
                let n = noise(px / 2, py / 2, 5) % 16;
                if n < gone {
                    if n + 3 >= gone {
                        let up = (gone - n) as i32 * 5;
                        let ty = y + 14 - FEET.1 + SIZE.1 - py - up;
                        c.set(left + px, ty - 14 + 6, tint(color, 90));
                    }
                    continue;
                }
                c.set(left + px, y - 1 - (py - (FEET.1 - 38 - 4)), color);
            }
        }
    }
    if k > 0.6 {
        let rise = (((k - 0.6) / 0.25).min(1.0) * 12.0) as i32;
        ticket(c, x, y - 6 - rise);
    }
}

/// "Fixed."
fn ticket(c: &mut Canvas, x: i32, y: i32) {
    c.soft_rect(Rect::new(x - 8, y - 10, 17, 20), LINE);
    c.rect(x - 7, y - 9, 15, 18, PAPER);
    c.rect(x - 7, y - 9, 15, 3, LED_GREEN);
    c.hline(x - 5, y + 4, 11, shade(PAPER, 70));
    c.hline(x - 5, y + 6, 7, shade(PAPER, 70));
    let art = [
        ".......gg",
        "......ggg",
        "gg...ggg.",
        "ggg.ggg..",
        ".ggggg...",
        "..ggg....",
    ];
    c.sprite(&art, &[('g', rgb(0x3FA65A))], x - 4, y - 4, false);
}

fn repaint(c: &mut Canvas, f: impl Fn(Color) -> Color) {
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let color = c.get(x, y);
            if color >> 24 != 0 {
                c.set(x, y, f(color));
            }
        }
    }
}

/// A cable two pixels thick with a dark outline through `points`.
fn cable(c: &mut Canvas, points: &[(i32, i32)], color: Color) {
    for w in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for k in 0..=steps {
            let (x, y) = (x0 + (x1 - x0) * k / steps, y0 + (y1 - y0) * k / steps);
            c.rect(x - 1, y, 4, 2, LINE);
            c.rect(x, y - 1, 2, 4, LINE);
        }
    }
    for w in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for k in 0..=steps {
            let (x, y) = (x0 + (x1 - x0) * k / steps, y0 + (y1 - y0) * k / steps);
            c.rect(x, y, 2, 2, color);
            c.set(x, y, tint(color, 70));
        }
    }
}

/// A plug at the end of a feeler, prongs to the left.
fn plug(c: &mut Canvas, x: i32, y: i32) {
    let metal = rgb(0xDADDEA);
    c.rect(x - 1, y - 2, 5, 6, LINE);
    c.rect(x, y - 1, 3, 4, rgb(0xA098B4));
    c.vline(x, y - 1, 4, rgb(0xCFC8DC));
    c.hline(x - 3, y - 1, 3, metal);
    c.hline(x - 3, y + 2, 3, metal);
}

fn beetle(p: Pose) -> Canvas {
    let mut canvas = Canvas::new(SIZE.0, SIZE.1);
    let c = &mut canvas;
    let (x, y) = FEET;
    let lift = p.breath;
    // The torn tail.
    cable(
        c,
        &[
            (x + 12, y - 9),
            (x + 18, y - 13),
            (x + 19, y - 6),
            (x + 15, y - 4),
        ],
        CABLES[1],
    );
    c.rect(x + 13, y - 4, 2, 2, rgb(0xF6A060));
    legs(c, p, false);
    shell(c, x, y - lift);
    legs(c, p, true);
    head(c, x, y - lift / 2, p);
    canvas
}

/// Three legs of a side: from the belly up to a knee and down to a prong.
fn legs(c: &mut Canvas, p: Pose, near: bool) {
    // Hip, knee and foot, relative to the feet line.
    const NEAR: [[(i32, i32); 3]; 3] = [
        [(-6, -8), (-11, -7), (-14, -2)],
        [(3, -8), (2, -5), (0, -2)],
        [(10, -9), (16, -11), (18, -2)],
    ];
    const FAR: [[(i32, i32); 3]; 3] = [
        [(-8, -9), (-17, -8), (-20, -3)],
        [(0, -8), (-5, -7), (-7, -3)],
        [(8, -9), (10, -7), (10, -3)],
    ];
    let (x, y) = FEET;
    for (i, leg) in if near { NEAR } else { FAR }.into_iter().enumerate() {
        let index = 2 * i as i32 + i32::from(near);
        let up = if p.kick {
            2 + (index % 2) * 2
        } else {
            i32::from(p.step == index) * 2
        };
        let color = CABLES[(index as usize + i) % 3];
        let color = if near { color } else { shade(color, 100) };
        let [hip, knee, foot] = leg.map(|(dx, dy)| (x + dx, y + dy));
        let foot = (foot.0, foot.1 - up);
        cable(c, &[hip, (knee.0, knee.1 - up / 2), foot], color);
        c.rect(foot.0 - 1, foot.1 + 1, 4, 2, LINE);
        c.rect(foot.0, foot.1 + 1, 2, 1, rgb(0xDADDEA));
    }
}

fn shell(c: &mut Canvas, x: i32, y: i32) {
    let r = Rect::new(x - 11, y - 35, 29, 29);
    c.oval(r, LINE);
    let i = r.inset(1);
    c.oval(i, shade(SHELL, 100));
    c.oval(Rect::new(i.x, i.y, i.w - 3, i.h - 3), SHELL);
    c.oval(
        Rect::new(i.x + 3, i.y + 2, i.w - 14, i.h - 17),
        tint(SHELL, 40),
    );
    c.rect(i.x + 7, i.y + 3, 6, 2, tint(SHELL, 130));
    c.rect(i.x + 5, i.y + 5, 3, 2, tint(SHELL, 130));
    // Seam of the wing cases.
    c.line(x + 2, y - 34, x + 6, y - 22, shade(SHELL, 140));
    c.line(x + 6, y - 22, x + 5, y - 8, shade(SHELL, 140));
    // Error sign: a white disc with a cross.
    c.disc(x + 10, y - 21, 6, LINE);
    c.disc(x + 10, y - 21, 5, PAPER);
    let cross = [
        "rr...rr", "rrr.rrr", ".rrrrr.", "..rrr..", ".rrrrr.", "rrr.rrr", "rr...rr",
    ];
    c.sprite(&cross, &[('r', rgb(0xC22A38))], x + 7, y - 24, false);
    // A torn error window.
    c.rect(x - 7, y - 30, 11, 9, LINE);
    c.rect(x - 6, y - 29, 9, 7, rgb(0xEADFD2));
    c.rect(x - 6, y - 29, 9, 2, rgb(0x4A6CB0));
    c.set(x + 1, y - 29, rgb(0xFF8A7A));
    c.hline(x - 5, y - 25, 6, shade(PAPER, 110));
    c.hline(x - 5, y - 23, 4, shade(PAPER, 110));
    // A warning triangle.
    for k in 0..7 {
        c.rect(x + 9 - k / 2 - 1, y - 15 + k, 2 * (k / 2) + 3, 1, LINE);
    }
    for k in 0..5 {
        c.rect(x + 9 - k / 2, y - 14 + k, 2 * (k / 2) + 1, 1, LED_AMBER);
    }
    c.set(x + 9, y - 12, LINE);
    // A cable tied around.
    cable(
        c,
        &[
            (x - 8, y - 17),
            (x - 2, y - 13),
            (x + 5, y - 11),
            (x + 13, y - 12),
        ],
        CABLES[0],
    );
}

fn head(c: &mut Canvas, x: i32, y: i32, p: Pose) {
    // Feelers with sparks at the ends.
    let wag = i32::from(p.step > 2);
    cable(
        c,
        &[
            (x - 13, y - 22),
            (x - 19 - wag, y - 30),
            (x - 22, y - 33 + wag),
        ],
        CABLES[2],
    );
    cable(
        c,
        &[(x - 8, y - 23), (x - 11, y - 33), (x - 15 + wag, y - 38)],
        CABLES[0],
    );
    plug(c, x - 24, y - 34 + wag);
    plug(c, x - 17 + wag, y - 39);
    if p.spark {
        for (dx, dy) in [(-29, -36), (-27, -32), (-31, -33), (-22, -42)] {
            c.rect(x + dx, y + dy, 2, 1, EYE);
            c.set(x + dx, y + dy - 1, EYE);
        }
    }
    let r = Rect::new(x - 22, y - 26, 20, 19);
    c.oval(r, LINE);
    let i = r.inset(1);
    c.oval(i, shade(SKIN, 70));
    c.oval(Rect::new(i.x, i.y, i.w - 2, i.h - 3), SKIN);
    c.rect(i.x + 5, i.y + 1, 6, 1, tint(SKIN, 80));
    // Eyes.
    for (ex, w) in [(x - 20, 7), (x - 11, 7)] {
        let ey = y - 22;
        if p.hurt {
            c.line(ex + 1, ey + 1, ex + 4, ey + 3, LINE);
            c.line(ex + 4, ey + 3, ex + 1, ey + 5, LINE);
            c.line(ex + 1, ey + 2, ex + 3, ey + 3, LINE);
            continue;
        }
        c.oval(Rect::new(ex - 1, ey - 1, w + 2, 9), LINE);
        c.oval(Rect::new(ex, ey, w, 7), EYE);
        c.rect(ex + 1, ey + 2, 2, 4, LINE);
        c.set(ex + 1, ey + 2, rgb(0xFFFDF5));
    }
    if !p.hurt {
        // Angry brows.
        for k in 0..8 {
            c.rect(x - 21 + k, y - 25 + k / 2, 1, 2, LINE);
            c.rect(x - 12 + k, y - 22 - k / 2, 1, 2, LINE);
        }
    }
    // A wide mouth with crooked teeth.
    c.rect(x - 19, y - 13, 14, 4, LINE);
    c.rect(x - 18, y - 12, 12, 2, rgb(0x8E1F38));
    for (dx, h) in [(-18, 2), (-14, 1), (-11, 2), (-8, 1)] {
        c.rect(x + dx, y - 13, 2, h, PAPER);
    }
    c.rect(x - 16, y - 11, 2, 2, PAPER);
    c.rect(x - 9, y - 11, 1, 2, PAPER);
}

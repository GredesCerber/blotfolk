//! The staircase in the middle: two flights along `layout::STAIRS`, portraits of the
//! founders and a long lamp down the shaft.

use guild_core::layout::{FLOORS, STAIRS};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell::{self, PARTITION, WALL_LEFT, WALL_RIGHT};

const X0: i32 = WALL_LEFT + PARTITION;
const X1: i32 = WALL_RIGHT;

pub const MOODS: [Mood; 3] = [
    Mood {
        area: Rect::new(X0, 14, X1 - X0 + PARTITION, 90),
        ambient: shell::DARK,
        lamps: &[Lamp::oval(241, 50, 56, 64, LIGHT_WARM, 85)],
    },
    Mood {
        area: Rect::new(X0, 108, X1 - X0 + PARTITION, 90),
        ambient: shell::DARK,
        lamps: &[Lamp::oval(266, 142, 54, 62, LIGHT_WARM, 85)],
    },
    Mood {
        area: Rect::new(X0, 202, X1 - X0 + PARTITION, 90),
        ambient: shell::DARK,
        lamps: &[Lamp::oval(213, 238, 56, 66, LIGHT_WARM, 85)],
    },
];

const SCONCES: [(i32, i32); 2] = [(266, 138), (213, 236)];
const OCULUS: Rect = Rect::new(258, 26, 13, 13);

pub fn wall(c: &mut Canvas) {
    for floor in FLOORS {
        let top = shell::ceiling(floor);
        let w = X1 - X0;
        c.rect(X0, top, w, 82, STAIR_OCHRE);
        for x in (X0 + 2..X1).step_by(8) {
            c.vline(x, top, 60, shade(STAIR_OCHRE, 24));
            c.vline(x + 1, top, 60, tint(STAIR_OCHRE, 18));
        }
        c.rect(X0, top, w, 3, shade(WALNUT, 40));
        c.hline(X0, top + 3, w, shade(STAIR_OCHRE, 80));
        panelling(c, Rect::new(X0, floor - 30, w, 24), WALNUT, 18);
        skirting(c, X0, X1, floor, WALNUT);
        if floor == FLOORS[0] {
            tiles(c, X0, X1, floor, rgb(0xC9A98C), rgb(0x8C5A54));
        } else {
            planks(c, X0, X1, floor, OAK);
        }
    }
}

pub fn things(c: &mut Canvas) {
    for floor in FLOORS {
        shell::partition(c, WALL_LEFT, PARTITION, floor, PLASTER);
        shell::partition(c, WALL_RIGHT, PARTITION, floor, PLASTER);
    }
    portrait(c, Rect::new(244, 116, 15, 18), rgb(0x9C6FE4));
    portrait(c, Rect::new(208, 208, 13, 16), rgb(0xE2587C));
    portrait(c, Rect::new(225, 212, 13, 16), rgb(0xEFB03C));
    portrait(c, Rect::new(209, 34, 13, 16), rgb(0x62BD5B));
    for (x, y) in SCONCES {
        sconce(c, x, y);
    }
    trophies(c, 255, 62);
    closet(c);
    flight(c, 0);
    flight(c, 1);
    monstera(c, 215, FLOORS[1] - 2, CLAY);
    snake_plant(c, 267, FLOORS[2] - 2, rgb(0x6E86B8));
    pendant(c, 241, 14, 46, 9, rgb(0xC8573F));
    guard(c, 216, 258, FLOORS[2]);
    newel(c, 257, FLOORS[2] - 2);
}

pub fn shine(c: &mut Canvas) {
    for (x, y) in SCONCES {
        sconce_light(c, x, y);
    }
    bulb(c, 241, 47, 9);
}

/// A shelf with the cup for the fastest fix of the year.
fn trophies(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x, y, 20, 3, edge(WALNUT));
    c.rect(x, y, 20, 2, shade(WALNUT, 70));
    let colors = [
        ('o', edge(BRASS)),
        ('y', BRASS),
        ('l', tint(BRASS, 150)),
        ('s', shade(BRASS, 70)),
    ];
    let cup = [
        ".ooooooo.",
        "oolyyysoo",
        "o.olyso.o",
        ".oolysoo.",
        "...oyo...",
        "..olyso..",
        "..ooooo..",
    ];
    c.sprite(&cup, &colors, x + 1, y - 7, false);
    herb(c, x + 15, y, CLAY, true);
}

/// A portrait of a founder: an ink drop, very serious.
fn portrait(c: &mut Canvas, r: Rect, skin: Color) {
    let skin = mix(skin, rgb(0x8A7080), 110);
    framed(c, r, BRASS, |c, w, h| {
        c.rect(0, 0, w, h, rgb(0x5A4A68));
        let x = w / 2;
        c.rect(x - 2, h - 9, 3, 2, skin);
        c.set(x + 1, h - 10, skin);
        c.soft_rect(Rect::new(x - 4, h - 8, 9, 10), skin);
        c.vline(x + 4, h - 7, 8, shade(skin, 60));
        c.rect(x - 2, h - 6, 2, 2, PAPER);
        c.rect(x + 1, h - 6, 2, 2, PAPER);
        c.set(x - 1, h - 5, rgb(0x2A2038));
        c.set(x + 2, h - 5, rgb(0x2A2038));
        c.hline(x - 1, h - 2, 3, shade(skin, 130));
    });
}

/// A cupboard under the stairs, its door a little open for a mouse.
fn closet(c: &mut Canvas) {
    let floor = FLOORS[0] - 4;
    let color = WALNUT;
    let r = Rect::new(250, floor - 30, 18, 30);
    block(c, r, color);
    for y in [floor - 26, floor - 12] {
        let p = Rect::new(r.x + 4, y, 10, 10);
        c.fill(p, shade(color, 34));
        c.hline(p.x, p.y, p.w, shade(color, 100));
        c.hline(p.x, p.bottom() - 1, p.w, tint(color, 40));
    }
    c.rect(r.x + 14, floor - 15, 2, 3, BRASS);
    // A mouse hole in the skirting.
    let (x, y) = MOUSE;
    c.rect(x, y - 5, 5, 5, edge(WALNUT));
    c.rect(x + 1, y - 6, 3, 1, edge(WALNUT));
}

const MOUSE: (i32, i32) = (237, FLOORS[0] - 4);

/// Looks out for crumbs now and then.
pub fn live(c: &mut Canvas, time: f32) {
    let t = time % 17.0;
    if !(4.0..7.0).contains(&t) {
        return;
    }
    let (x, y) = MOUSE;
    let out = if (4.3..6.7).contains(&t) { 0 } else { 2 };
    let colors = [
        ('g', rgb(0xB8A8B8)),
        ('p', rgb(0xF0A8A8)),
        ('k', rgb(0x2A1A30)),
    ];
    let nose = if (time * 5.0) as i32 % 2 == 0 {
        "ggkgp"
    } else {
        "gkggp"
    };
    c.sprite(
        &["p.g..", "ggg..", nose, "gggg."],
        &colors,
        x + 1 - out,
        y - 4,
        false,
    );
}

const STEPS: i32 = 14;

fn flight(c: &mut Canvas, n: usize) {
    let (from, to) = STAIRS[n];
    let (bottom, top) = (FLOORS[n], FLOORS[n + 1]);
    let dir = (to - from).signum();
    let run = (to - from).abs();
    let rise = bottom - top;
    let line = |k: i32| bottom - rise * k / run;
    let step_y = |i: i32| bottom - rise * (2 * i + 1) / (2 * STEPS);
    let side = STAIR_PAINT;
    // Painted side board with the steps cut into it.
    for k in 0..run {
        let x = from + dir * k;
        let i = k * STEPS / run;
        let (y, low) = (step_y(i), (line(k) + 15).min(bottom));
        c.vline(x, y, low - y, side);
        c.vline(x, y + 2, 1, shade(side, 120));
        c.vline(x, y + 3, 2, shade(side, 50));
    }
    for dy in 0..rise - 15 {
        // The lower edge, row by row too.
        let x = from + dir * ((dy + 15) * run / rise);
        let y = bottom - dy;
        let at = |inner: i32| if dir > 0 { x - inner } else { x + inner };
        c.set(at(0), y, edge(side));
        c.set(at(1), y, shade(side, 90));
        c.set(at(2), y, tint(side, 60));
    }
    let tread = run / STEPS;
    for i in 0..STEPS {
        let y = step_y(i);
        let k = run * i / STEPS;
        let x = if dir > 0 {
            from + k - 1
        } else {
            from - k - tread
        };
        c.rect(x, y, tread + 2, 2, OAK);
        c.hline(x, y, tread + 2, tint(OAK, 110));
        let riser = if dir > 0 { from + k } else { from - k - 1 };
        c.vline(riser, y + 2, 4, shade(side, 90));
    }
    railing(c, from, dir, run, &line);
}

fn railing(c: &mut Canvas, from: i32, dir: i32, run: i32, line: &dyn Fn(i32) -> i32) {
    for k in (6..run - 2).step_by(4) {
        let x = from + dir * k;
        c.vline(x, line(k) - 17, 15, shade(BRASS, 90));
    }
    // Row by row: a steep line stays clean this way.
    let rise = line(0) - line(run);
    let rows = |c: &mut Canvas, x: i32, w: i32, color: Color| {
        for dy in 3..rise - 2 {
            let at = from + dir * (dy * run / rise);
            c.rect(at + x, line(0) - 20 - dy, w, 1, color);
        }
    };
    rows(c, -2, 5, edge(MAHOGANY));
    rows(c, -1, 3, MAHOGANY);
    rows(c, -1, 1, tint(MAHOGANY, 90));
    for k in [2, run - 1] {
        newel(c, from + dir * k, line(k));
    }
}

fn newel(c: &mut Canvas, x: i32, floor: i32) {
    block(c, Rect::new(x - 2, floor - 23, 5, 22), MAHOGANY);
    c.rect(x - 2, floor - 27, 5, 4, edge(BRASS));
    c.rect(x - 1, floor - 27, 3, 3, BRASS);
    c.set(x - 1, floor - 27, tint(BRASS, 150));
}

/// The guard around the opening on the top floor.
fn guard(c: &mut Canvas, x0: i32, x1: i32, floor: i32) {
    for x in (x0 + 3..x1).step_by(4) {
        c.vline(x, floor - 17, 14, shade(BRASS, 90));
    }
    c.rect(x0, floor - 20, x1 - x0, 4, edge(MAHOGANY));
    c.rect(x0, floor - 19, x1 - x0, 2, MAHOGANY);
    c.hline(x0, floor - 19, x1 - x0, tint(MAHOGANY, 90));
    c.rect(x0, floor - 4, x1 - x0, 2, shade(MAHOGANY, 90));
}

/// The round window at the top of the shaft.
pub fn glass(c: &mut Canvas, sky: &Canvas) {
    let r = OCULUS;
    c.disc(r.x + 6, r.y + 6, 8, edge(WALNUT));
    c.disc(r.x + 6, r.y + 6, 7, WALNUT);
    let mut pane = Canvas::new(r.w, r.h);
    pane.oval(Rect::new(0, 0, r.w, r.h), rgb(0));
    for y in 0..r.h {
        for x in 0..r.w {
            if pane.get(x, y) != 0 {
                c.set(r.x + x, r.y + y, sky.get(r.x + x, r.y + y));
            }
        }
    }
    c.vline(r.x + 6, r.y, r.h, WALNUT);
    c.hline(r.x, r.y + 6, r.w, WALNUT);
}

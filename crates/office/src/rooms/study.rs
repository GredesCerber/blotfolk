//! Top right, second half: the advisor's cabinet.

use guild_core::layout::FLOORS;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell;

use super::pane;
use super::web::STUDY_WALL;

const F: i32 = FLOORS[2];
const TOP: i32 = shell::ceiling(F);
const X0: i32 = STUDY_WALL + 5;
const X1: i32 = 472;

pub const MOODS: [Mood; 1] = [Mood {
    area: Rect::new(X0, TOP, X1 + 1 - X0, 90),
    ambient: shell::DARK,
    lamps: &[
        Lamp::oval(411, 32, 30, 36, LIGHT_WARM, 70),
        Lamp::oval(448, 84, 44, 34, LIGHT_GOLD, 80),
        Lamp::oval(440, 98, 40, 12, LIGHT_DUSK, 30),
        Lamp::oval(441, 40, 34, 30, LIGHT_DUSK, 25),
    ],
}];

const WINDOW: Rect = Rect::new(424, 23, 32, 38);
const TALL_CLOCK: i32 = 460;

pub fn wall(c: &mut Canvas) {
    let w = X1 - X0;
    c.rect(X0, TOP, w, 82, STUDY_RED);
    for x in (X0 + 3..X1).step_by(6) {
        c.rect(x, TOP, 2, 60, shade(STUDY_RED, 30));
    }
    c.rect(X0, TOP, w, 4, MAHOGANY);
    c.hline(X0, TOP + 1, w, tint(MAHOGANY, 70));
    c.hline(X0, TOP + 4, w, shade(STUDY_RED, 110));
    panelling(c, Rect::new(X0, F - 34, w, 28), MAHOGANY, 21);
    skirting(c, X0, X1, F, MAHOGANY);
    planks(c, X0, X1, F, WALNUT);
}

pub fn glass(c: &mut Canvas, sky: &Canvas) {
    pane(c, sky, WINDOW);
    glint(c, WINDOW);
}

pub fn things(c: &mut Canvas) {
    // The wall between the two rooms, seen from its end.
    shell::partition(c, STUDY_WALL, 5, F, WALNUT);
    rug(c, 394, 458, F, rgb(0x6A3A78));
    window_frame(c, WINDOW, 2, 3, rgb(0xA06A50));
    c.rect(416, 18, 48, 2, BRASS);
    c.rect(414, 17, 3, 4, BRASS);
    c.rect(463, 17, 3, 4, BRASS);
    curtain(c, 418, 20, 10, 46, CURTAIN, false);
    curtain(c, 453, 20, 10, 46, CURTAIN, true);
    duck(c, 442, WINDOW.bottom() + 1);
    certificate(c, Rect::new(391, 26, 15, 12));
    certificate(c, Rect::new(393, 42, 12, 10));
    framed(c, Rect::new(408, 41, 8, 12), WALNUT, |c, w, h| {
        // A diagram of a clever plan.
        c.rect(0, 0, w, h, rgb(0x4A6A8C));
        c.line(0, h - 1, w, 1, PAPER);
        c.set(w - 1, 1, RED);
    });
    sconce(c, 411, 27);
    wing_chair(c, 438);
    tall_clock(c);
}

/// Listens to every plan before the advisor does.
fn duck(c: &mut Canvas, x: i32, bottom: i32) {
    let colors = [
        ('o', rgb(0x6A3A28)),
        ('y', rgb(0xF6CC4A)),
        ('l', rgb(0xFFE88A)),
        ('r', rgb(0xE8743A)),
        ('k', rgb(0x2A2038)),
    ];
    let art = [
        "..ooo...", ".olyyo..", "roykyo.o", ".oyyyooo", ".olyyyyo", ".oyyyyo.", "..oooo..",
    ];
    c.sprite(&art, &colors, x - 4, bottom - 7, false);
}

fn wing_chair(c: &mut Canvas, x: i32) {
    let color = LEATHER_DARK;
    let floor = F - 1;
    c.soft_rect(Rect::new(x - 12, floor - 32, 25, 32), edge(color));
    c.soft_rect(Rect::new(x - 11, floor - 31, 23, 30), color);
    c.rect(x - 9, floor - 31, 19, 2, tint(color, 60));
    c.rect(x - 8, floor - 27, 17, 22, shade(color, 40));
    for row in 0..3 {
        for col in 0..3 {
            let dx = col * 6 - 6 + (row % 2) * 3 - 1;
            c.set(x + dx, floor - 24 + row * 5, BRASS);
        }
    }
    c.vline(x - 11, floor - 28, 26, tint(color, 40));
    c.vline(x + 11, floor - 28, 26, shade(color, 90));
}

fn tall_clock(c: &mut Canvas) {
    let floor = F - 4;
    let r = Rect::new(TALL_CLOCK, floor - 52, 11, 52);
    ground(c, r.x, r.w, F - 3);
    block(c, r, WALNUT);
    c.rect(r.x - 1, r.y - 2, 13, 4, edge(WALNUT));
    c.rect(r.x, r.y - 1, 11, 2, tint(WALNUT, 60));
    c.disc(r.x + 5, r.y + 8, 4, BRASS);
    c.disc(r.x + 5, r.y + 8, 3, PAPER);
    c.vline(r.x + 5, r.y + 6, 3, IRON);
    c.hline(r.x + 5, r.y + 8, 3, IRON);
    // The case of the pendulum.
    hollow(c, Rect::new(r.x + 2, r.y + 16, 7, 20), shade(WALNUT, 150));
    c.rect(r.x + 2, r.y + 40, 7, 8, shade(WALNUT, 40));
}

pub fn shine(c: &mut Canvas) {
    sconce_light(c, 411, 27);
}

/// The heavy desk: chess on the left, a green lamp on the right.
pub fn front(c: &mut Canvas) {
    let r = Rect::new(417, F - 6, 40, 10);
    block(c, r, MAHOGANY);
    c.rect(r.x + 1, r.y + 1, r.w - 2, 2, tint(MAHOGANY, 70));
    c.hline(r.x + 1, r.y + 3, r.w - 2, shade(MAHOGANY, 110));
    for x in [r.x + 3, r.x + 15, r.x + 27] {
        c.rect(x, r.y + 5, 10, 4, shade(MAHOGANY, 40));
        c.hline(x, r.y + 5, 10, shade(MAHOGANY, 120));
        c.rect(x + 4, r.y + 6, 2, 1, BRASS);
    }
    chess(c, 419, F - 6);
    // Lamp.
    c.rect(449, F - 9, 6, 2, edge(BRASS));
    c.rect(450, F - 9, 4, 1, BRASS);
    c.vline(452, F - 15, 6, BRASS);
    c.soft_rect(Rect::new(446, F - 20, 12, 6), edge(LAMP_GREEN));
    c.soft_rect(Rect::new(447, F - 19, 10, 4), LAMP_GREEN);
    c.hline(448, F - 19, 7, tint(LAMP_GREEN, 110));
}

fn chess(c: &mut Canvas, x: i32, bottom: i32) {
    for k in 0..10 {
        c.set(x + k, bottom, if k % 2 == 0 { PAPER } else { WALNUT });
    }
    let dark = rgb(0x3A2034);
    for (dx, h, color) in [(0, 7, PAPER), (3, 4, PAPER), (6, 4, dark), (8, 6, dark)] {
        c.rect(x + dx, bottom - h, 2, h, color);
        c.vline(x + dx, bottom - h, h, tint(color, 70));
        c.set(x + dx + 1, bottom - h + 2, edge(color));
    }
}

pub fn front_shine(c: &mut Canvas) {
    c.hline(448, F - 15, 8, BULB);
}

pub fn live(c: &mut Canvas, time: f32) {
    // The pendulum has four positions.
    let x = TALL_CLOCK + 5 + [-1, 0, 1, 0][(time * 2.0) as usize % 4];
    let y = FLOORS[2] - 4 - 52 + 17;
    c.line(TALL_CLOCK + 5, y, x, y + 11, shade(BRASS, 60));
    c.rect(x - 1, y + 11, 3, 3, BRASS);
    c.set(x - 1, y + 11, tint(BRASS, 140));
}

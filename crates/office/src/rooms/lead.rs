//! Middle left: desks of the main chats under brass lamps, and the task board.

use guild_core::layout::{FLOORS, Place, spots};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell::{self, PARTITION, WALL_LEFT};

use super::pane;

const F: i32 = FLOORS[1];
const TOP: i32 = shell::ceiling(F);
const X0: i32 = 8;
const RIM: i32 = TOP + 24;

const fn over_desk(x: i32) -> Lamp {
    Lamp::cone((x, RIM), (9, 24, 64), LIGHT_WARM, 105)
}

pub const MOODS: [Mood; 1] = [Mood {
    area: Rect::new(X0 - 1, TOP, WALL_LEFT + 6 - X0 + 1, 90),
    ambient: shell::DARK,
    lamps: &[
        over_desk(30),
        over_desk(66),
        over_desk(102),
        over_desk(138),
        Lamp::oval(174, 136, 40, 44, LIGHT_WARM, 75),
        Lamp::oval(174, 192, 26, 14, LIGHT_WARM, 40),
    ],
}];

const WINDOWS: [Rect; 3] = [
    Rect::new(38, 119, 20, 36),
    Rect::new(74, 119, 20, 36),
    Rect::new(110, 119, 20, 36),
];
const BOARD: Rect = Rect::new(150, 120, 46, 38);

pub fn wall(c: &mut Canvas) {
    let w = WALL_LEFT - X0;
    bricks(c, Rect::new(X0, TOP, w, 82), LEAD_BRICK, 12);
    // A patch of old plaster near the ceiling.
    let plaster = tint(LEAD_BRICK, 60);
    for (x, y, w) in [(140, 0, 58), (143, 4, 55), (147, 8, 51), (146, 12, 52)] {
        c.rect(x, TOP + y, w, 4, plaster);
    }
    c.rect(150, TOP + 16, 48, 42, plaster);
    c.rect(156, TOP + 58, 42, 6, plaster);
    c.rect(170, TOP + 64, 28, 4, plaster);
    c.rect(X0, TOP, w, 3, BEAM);
    c.hline(X0, TOP + 3, w, shade(LEAD_BRICK, 130));
    skirting(c, X0, WALL_LEFT, F, WALNUT);
    planks(c, X0, WALL_LEFT + PARTITION, F, OAK);
}

pub fn glass(c: &mut Canvas, sky: &Canvas) {
    for r in WINDOWS {
        pane(c, sky, r);
        glint(c, r);
    }
}

pub fn things(c: &mut Canvas) {
    for (i, r) in WINDOWS.into_iter().enumerate() {
        window_frame(c, r, 2, 3, IRON);
        // Brick lintel.
        for x in (r.x - 2..r.right() + 2).step_by(4) {
            c.rect(x, r.y - 7, 3, 5, tint(LEAD_BRICK, 30));
        }
        let sill = r.bottom() + 1;
        match i {
            0 => herb(c, r.x + 5, sill, CLAY, true),
            1 => pile(c, r.x + 10, sill, 8, 3, 5),
            _ => {
                herb(c, r.x + 5, sill, MINT, false);
                herb(c, r.x + 15, sill, CLAY, true);
            }
        }
        radiator(c, Rect::new(r.x + 1, sill + 9, 19, 16));
    }
    for s in spots(Place::Lead) {
        pendant(c, s.x, TOP, RIM, 8, LAMP_GREEN);
        chair(c, s.x);
    }
    board(c);
    basket(c, 157);
}

fn radiator(c: &mut Canvas, r: Rect) {
    let color = CERAMIC;
    c.rect(r.x + 1, r.bottom(), 2, 4, shade(color, 130));
    c.rect(r.right() - 4, r.bottom(), 2, 4, shade(color, 130));
    c.rect(r.x - 1, r.y + 1, r.w + 1, r.h - 2, shade(color, 160));
    for x in (r.x..r.right() - 2).step_by(3) {
        c.rect(x, r.y, 2, r.h, shade(color, 40));
        c.vline(x, r.y + 1, r.h - 2, color);
        c.hline(x, r.y, 2, tint(color, 120));
    }
    for y in [r.y + 3, r.bottom() - 4] {
        c.hline(r.x, y, r.w - 1, shade(color, 100));
    }
    // Pipe into the floor.
    c.vline(r.right(), r.bottom() - 4, 9, shade(BRASS, 60));
}

/// The back of the chair peeks out behind the chief.
fn chair(c: &mut Canvas, x: i32) {
    let color = LEATHER;
    c.soft_rect(Rect::new(x - 10, F - 22, 20, 20), edge(color));
    c.soft_rect(Rect::new(x - 9, F - 21, 18, 18), color);
    c.rect(x - 7, F - 21, 14, 1, tint(color, 90));
    c.rect(x - 6, F - 18, 12, 12, shade(color, 40));
}

fn board(c: &mut Canvas) {
    let r = BOARD;
    c.rect(r.x + 1, r.bottom(), r.w, 2, shade(LEAD_BRICK, 120));
    block(c, r, PALE_WOOD);
    let i = r.inset(3);
    let cork = rgb(0xB98A62);
    c.fill(i, cork);
    for y in 0..i.h {
        for x in 0..i.w {
            if noise(x, y, 41).is_multiple_of(13) {
                c.set(i.x + x, i.y + y, shade(cork, 30));
            }
        }
    }
    c.hline(i.x, i.y, i.w, shade(cork, 90));
    // Three columns: to do, doing, done.
    for k in 0..3 {
        let x = i.x + 2 + k * 13;
        c.rect(x, i.y + 2, 11, 3, PAPER);
        c.hline(x + 2, i.y + 3, 5 + k, IRON);
        if k > 0 {
            c.vline(x - 2, i.y + 2, i.h - 3, shade(cork, 80));
        }
    }
    let notes = [
        (0, 0, 0),
        (0, 1, 2),
        (0, 2, 0),
        (0, 3, 1),
        (1, 0, 4),
        (1, 1, 1),
        (1, 3, 2),
        (2, 0, 3),
        (2, 1, 3),
        (2, 2, 0),
        (2, 4, 3),
    ];
    for (n, (col, slot, color)) in notes.into_iter().enumerate() {
        let n = n as i32;
        let x = i.x + 2 + col * 13 + (slot % 2) * 6;
        let y = i.y + 8 + (slot / 2) * 8 + n % 2;
        note(c, x, y, NOTES[color as usize]);
    }
    c.line(i.x + 5, i.y + 10, i.x + 17, i.y + 18, RED);
    // A lamp over the board.
    c.vline(r.x + r.w / 2, r.y - 5, 3, BRASS);
    c.rect(r.x + 13, r.y - 6, 20, 2, BRASS);
    c.hline(r.x + 13, r.y - 6, 20, tint(BRASS, 100));
}

fn note(c: &mut Canvas, x: i32, y: i32, color: guild_gfx::Color) {
    c.rect(x + 1, y + 6, 5, 1, shade(rgb(0xB98A62), 90));
    c.rect(x, y, 5, 6, color);
    c.hline(x, y, 5, shade(color, 40));
    c.hline(x + 1, y + 2, 3, shade(color, 110));
    c.hline(x + 1, y + 4, 2, shade(color, 110));
}

fn basket(c: &mut Canvas, x: i32) {
    let floor = F - 2;
    ground(c, x - 4, 9, floor);
    // Crumpled plans on top.
    c.soft_rect(Rect::new(x - 4, floor - 12, 5, 4), PAPER);
    c.soft_rect(Rect::new(x, floor - 13, 5, 5), shade(PAPER, 30));
    let color = STEEL;
    for k in 0..9 {
        let half = 5 - k / 4;
        c.rect(x - half, floor - 9 + k, 2 * half + 1, 1, edge(color));
        if k > 0 && k < 8 {
            for dx in (1 - half..half).step_by(2) {
                c.set(x + dx, floor - 9 + k, color);
            }
        }
    }
    c.soft_rect(Rect::new(x + 8, floor - 3, 4, 4), PAPER);
    c.set(x + 10, floor - 1, shade(PAPER, 90));
}

pub fn shine(c: &mut Canvas) {
    for s in spots(Place::Lead) {
        bulb(c, s.x, RIM + 1, 8);
    }
    let m = BOARD.x + BOARD.w / 2;
    c.hline(m - 9, BOARD.y - 4, 18, LAMP_WARM);
    c.glow(m, BOARD.y - 3, 14, rgb(0x5A4020), 100);
}

pub fn front(c: &mut Canvas) {
    for (i, s) in spots(Place::Lead).iter().enumerate() {
        let r = Rect::new(s.x - 14, F - 6, 28, 10);
        block(c, r, OAK);
        c.rect(r.x + 1, r.y + 1, r.w - 2, 2, tint(OAK, 80));
        c.hline(r.x + 1, r.y + 3, r.w - 2, shade(OAK, 110));
        for x in [r.x + 2, r.right() - 9] {
            c.rect(x, r.y + 5, 7, 4, shade(OAK, 40));
            c.hline(x, r.y + 5, 7, shade(OAK, 110));
        }
        // Name plate with a star.
        c.rect(s.x - 5, F - 3, 10, 5, edge(BRASS));
        c.rect(s.x - 4, F - 2, 8, 3, BRASS);
        c.hline(s.x - 3, F - 1, 6, shade(BRASS, 120));
        things_on_desk(c, i, s.x);
    }
}

/// One low thing at the left end of a desk: the chief sits in the middle and those who
/// bring results stand at the right, nothing may hide their eyes.
fn things_on_desk(c: &mut Canvas, i: usize, x: i32) {
    let (left, y) = (x - 14, F - 6);
    match i {
        0 => pile(c, left + 1, y, 5, 3, 1),
        1 => succulent(c, left + 1, y, CLAY),
        2 => {
            // A red telephone.
            c.rect(left, y - 3, 7, 3, edge(RED));
            c.rect(left + 1, y - 3, 5, 2, RED);
            c.rect(left, y - 5, 7, 2, edge(RED));
            c.hline(left, y - 5, 7, tint(RED, 40));
        }
        _ => {
            // Pencils in a cup.
            c.rect(left + 1, y - 4, 5, 4, edge(STEEL));
            c.rect(left + 2, y - 4, 3, 3, STEEL);
            c.vline(left + 2, y - 7, 3, rgb(0xF6CC4A));
            c.vline(left + 4, y - 6, 2, rgb(0xE2587C));
        }
    }
    // Papers lie flat on the other end.
    c.rect(x + 6, y + 1, 6, 2, PAPER);
    c.hline(x + 7, y + 2, 4, shade(PAPER, 90));
}

/// A tiny plant, five pixels wide and six high.
pub fn succulent(c: &mut Canvas, x: i32, bottom: i32, color: guild_gfx::Color) {
    let light = rgb(0x8CC86A);
    c.rect(x, bottom - 5, 5, 2, LEAF_DARK);
    c.rect(x + 1, bottom - 6, 3, 2, LEAF);
    c.set(x, bottom - 5, light);
    c.set(x + 2, bottom - 6, light);
    c.set(x + 4, bottom - 5, LEAF);
    c.rect(x, bottom - 3, 5, 3, edge(color));
    c.rect(x + 1, bottom - 3, 3, 2, color);
}

pub fn mug(c: &mut Canvas, x: i32, bottom: i32, color: guild_gfx::Color) {
    c.rect(x, bottom - 5, 5, 5, edge(color));
    c.rect(x + 1, bottom - 4, 3, 3, color);
    c.vline(x + 1, bottom - 4, 3, tint(color, 90));
    c.rect(x + 5, bottom - 4, 1, 2, edge(color));
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    // Somebody plans: the note in the middle column is moved about.
    let busy = stage
        .actors
        .iter()
        .any(|a| a.place == Place::Board && a.act == Act::Work);
    if busy {
        let i = BOARD.inset(3);
        let k = (time * 0.8) as i32 % 4;
        let (dx, dy) = [(21, 17), (20, 21), (21, 25), (27, 21)][k as usize];
        note(c, i.x + dx, i.y + dy, NOTES[0]);
    }
}

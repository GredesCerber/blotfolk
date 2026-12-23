//! Ground floor left: the street door, the kitchen and the sofa.

use guild_core::layout::{DOOR_X, FLOORS};
use guild_core::stage::Stage;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell::{self, PARTITION, WALL_LEFT};
use crate::sky;

use super::pane;

const F: i32 = FLOORS[0];
const TOP: i32 = shell::ceiling(F);
const X0: i32 = 8;

pub const MOODS: [Mood; 1] = [Mood {
    area: Rect::new(X0 - 1, TOP, WALL_LEFT + 6 - X0 + 1, 90),
    ambient: shell::DARK,
    lamps: &[
        Lamp::cone((60, 230), (15, 30, 62), LIGHT_WARM, 95),
        Lamp::cone((112, 230), (12, 28, 62), LIGHT_WARM, 95),
        Lamp::oval(186, 246, 66, 54, LIGHT_GOLD, 100),
        Lamp::oval(20, 220, 30, 40, LIGHT_WARM, 75),
        Lamp::oval(20, 286, 22, 10, LIGHT_DUSK, 40),
    ],
}];

const DOOR: Rect = Rect::new(DOOR_X - 10, F - 43, 21, 39);
const FAN: Rect = Rect::new(DOOR_X - 8, F - 56, 17, 8);
const WINDOW: Rect = Rect::new(79, 209, 19, 26);
/// Left edge and width.
const SHELVES: [(i32, i32); 2] = [(46, 28), (103, 20)];
/// Top of the lamp over the door.
const PORCH: i32 = TOP + 9;
const COUNTER: Rect = Rect::new(46, F - 27, 76, 23);

pub fn wall(c: &mut Canvas) {
    let w = WALL_LEFT - X0;
    c.rect(X0, TOP, w, 82, LOUNGE_CREAM);
    c.rect(X0, TOP, w, 3, BEAM);
    c.hline(X0, TOP + 3, w, shade(LOUNGE_CREAM, 90));
    // Broad stripes of wallpaper.
    for x in (X0..WALL_LEFT).step_by(12) {
        c.rect(x, TOP + 4, 5, 78, tint(LOUNGE_CREAM, 14));
    }
    // Tiles behind the kitchen.
    let (kx, kw) = (42, 101);
    c.rect(kx, F - 50, kw, 44, LOUNGE_TILE);
    for y in (F - 50..F - 8).step_by(5) {
        c.hline(kx, y, kw, shade(LOUNGE_TILE, 40));
        c.hline(kx, y + 1, kw, tint(LOUNGE_TILE, 24));
    }
    for x in (kx..kx + kw).step_by(6) {
        c.vline(x, F - 50, 44, shade(LOUNGE_TILE, 40));
    }
    for (tx, ty) in [(2, 3), (7, 1), (9, 5), (13, 2), (15, 4)] {
        c.rect(
            kx + 1 + tx * 6,
            F - 49 + ty * 5,
            5,
            4,
            tint(LOUNGE_TILE, 40),
        );
    }
    c.rect(kx - 1, F - 52, kw + 2, 2, tint(LOUNGE_TILE, 90));
    skirting(c, X0, WALL_LEFT, F, WALNUT);
    tiles(
        c,
        X0,
        WALL_LEFT + PARTITION,
        F,
        rgb(0xC9B098),
        rgb(0x9A6A5C),
    );
}

pub fn glass(c: &mut Canvas, sky: &Canvas) {
    pane(c, sky, WINDOW);
    glint(c, WINDOW);
    pane(c, sky, FAN);
}

pub fn things(c: &mut Canvas) {
    entrance(c);
    kitchen(c);
    fridge(c, Rect::new(124, F - 54, 18, 51));
    sitting(c);
}

fn entrance(c: &mut Canvas) {
    // Frame around the fanlight and the door.
    let wood = WALNUT;
    let out = Rect::new(DOOR.x - 4, FAN.y - 4, DOOR.w + 8, F - 4 - FAN.y + 4);
    c.rect(out.x, out.y, out.w, 4, edge(wood));
    c.rect(out.x + 1, out.y + 1, out.w - 2, 2, tint(wood, 40));
    for x in [out.x, out.right() - 4] {
        c.rect(x, out.y + 3, 4, out.h - 3, edge(wood));
        c.rect(x + 1, out.y + 3, 2, out.h - 3, wood);
        c.vline(x + 1, out.y + 3, out.h - 3, tint(wood, 60));
    }
    c.rect(DOOR.x, FAN.bottom(), DOOR.w, 5, edge(wood));
    c.rect(DOOR.x, FAN.bottom() + 1, DOOR.w, 2, wood);
    for x in [FAN.x - 2, FAN.right()] {
        c.rect(x, FAN.y - 1, 2, FAN.h + 2, wood);
    }
    for k in 1..4 {
        c.vline(FAN.x + k * 4, FAN.y, FAN.h, wood);
    }
    door(c);
    sconce(c, DOOR_X, PORCH);
    // Mat.
    c.rect(DOOR.x - 2, F - 1, DOOR.w + 4, 4, edge(CLAY));
    c.rect(DOOR.x - 1, F - 1, DOOR.w + 2, 3, shade(CLAY, 40));
    c.hline(DOOR.x + 1, F, DOOR.w - 2, tint(CLAY, 50));
    // Coats and an umbrella.
    c.rect(35, F - 48, 11, 2, BRASS);
    coat(c, 35, F - 46, rgb(0x55699E), 24);
    coat(c, 41, F - 46, rgb(0xB0563F), 18);
}

fn coat(c: &mut Canvas, x: i32, y: i32, color: Color, h: i32) {
    c.rect(x, y, 6, h, edge(color));
    c.rect(x + 1, y + 1, 4, h - 2, color);
    c.vline(x + 1, y + 1, h - 2, tint(color, 50));
    c.vline(x + 3, y + 3, h - 5, shade(color, 80));
}

/// The closed door, bottle green with a small window.
fn door(c: &mut Canvas) {
    let r = DOOR;
    let color = rgb(0x4E8C72);
    c.fill(r, edge(color));
    plate(c, r.inset(1), color);
    let g = Rect::new(r.x + 5, r.y + 5, 11, 10);
    c.rect(g.x - 1, g.y - 1, 13, 12, edge(color));
    c.gradient(g, sky::sky_color(120), sky::sky_color(170), 3);
    c.vline(g.x + 5, g.y, g.h, color);
    for y in [r.y + 19, r.y + 28] {
        let p = Rect::new(r.x + 4, y, 13, 7);
        c.fill(p, shade(color, 30));
        c.hline(p.x, p.y, p.w, shade(color, 100));
        c.hline(p.x, p.bottom() - 1, p.w, tint(color, 50));
    }
    c.rect(r.x + 17, r.y + 21, 2, 3, BRASS);
    c.rect(r.x + 7, r.y + 16, 7, 1, BRASS);
}

fn kitchen(c: &mut Canvas) {
    window_frame(c, WINDOW, 2, 2, CERAMIC);
    // Checkered half curtain.
    for k in 0..WINDOW.w {
        let h = 5 + k % 3 / 2;
        for y in 0..h {
            let red = (k / 2 + y / 2) % 2 == 0;
            let color = if red { rgb(0xD8706A) } else { CERAMIC };
            c.set(WINDOW.x + k, WINDOW.y + y, color);
        }
    }
    // Shelves at both sides of the window, a light under each.
    for (x, w) in SHELVES {
        c.rect(x, F - 62, w, 4, edge(PALE_WOOD));
        c.rect(x, F - 62, w, 2, PALE_WOOD);
        c.hline(x, F - 62, w, tint(PALE_WOOD, 90));
        c.rect(x, F - 75, w, 3, edge(PALE_WOOD));
        c.rect(x, F - 75, w, 2, PALE_WOOD);
    }
    let cups = [rgb(0xD8605A), rgb(0xE3B04A), rgb(0x6FB0A8), rgb(0x8A70B8)];
    for (i, color) in cups.into_iter().enumerate() {
        super::lead::mug(c, 47 + 7 * i as i32, F - 62, color);
    }
    jars(c, 104, F - 62, 4);
    herb(c, 53, F - 75, CLAY, true);
    pile(c, 62, F - 75, 9, 3, 6);
    // The counter.
    cupboard(c, COUNTER, 5, rgb(0x7E9E94));
    let top = Rect::new(COUNTER.x - 1, COUNTER.y - 2, COUNTER.w + 2, 4);
    c.fill(top, edge(PALE_WOOD));
    c.rect(top.x, top.y, top.w, 3, PALE_WOOD);
    c.hline(top.x, top.y, top.w, tint(PALE_WOOD, 90));
    coffee_machine(c, MACHINE.0, top.y);
    // Tap and a drying rack.
    c.rect(88, top.y - 8, 2, 8, STEEL);
    c.rect(88, top.y - 9, 6, 2, tint(STEEL, 60));
    c.set(93, top.y - 7, tint(STEEL, 60));
    bowl(c, 116, top.y);
}

fn jars(c: &mut Canvas, x: i32, bottom: i32, count: i32) {
    for k in 0..count {
        let color = [rgb(0xB0713C), rgb(0xE3C07A), rgb(0x8AA05A), rgb(0xA8485A)][k as usize % 4];
        let (x, h) = (x + 5 * k, 6 + k % 2);
        c.rect(x, bottom - h, 4, h, edge(color));
        c.rect(x + 1, bottom - h + 2, 2, h - 3, color);
        c.rect(x, bottom - h, 4, 1, BRASS);
    }
}

fn bowl(c: &mut Canvas, x: i32, bottom: i32) {
    c.disc(x - 2, bottom - 5, 2, rgb(0xD8605A));
    c.disc(x + 2, bottom - 5, 2, rgb(0xE8A040));
    c.set(x - 3, bottom - 6, rgb(0xF6A090));
    c.rect(x - 5, bottom - 4, 11, 2, edge(CERAMIC));
    c.rect(x - 4, bottom - 4, 9, 1, CERAMIC);
    c.rect(x - 4, bottom - 2, 9, 1, CERAMIC);
    c.rect(x - 3, bottom - 1, 7, 1, edge(CERAMIC));
}

const MACHINE: (i32, i32) = (70, F - 29);

/// A big chrome espresso machine, the heart of the house.
fn coffee_machine(c: &mut Canvas, x: i32, bottom: i32) {
    let red = rgb(0xC24A3E);
    block(c, Rect::new(x - 8, bottom - 16, 17, 7), red);
    c.rect(x - 6, bottom - 14, 5, 3, CERAMIC);
    c.set(x - 4, bottom - 13, RED);
    c.rect(x + 1, bottom - 14, 2, 2, BRASS);
    c.rect(x + 4, bottom - 14, 2, 2, BRASS);
    c.rect(x - 7, bottom - 9, 15, 7, shade(IRON, 60));
    c.rect(x - 8, bottom - 10, 2, 8, STEEL);
    c.rect(x + 7, bottom - 10, 2, 8, shade(STEEL, 60));
    c.rect(x - 4, bottom - 9, 3, 2, STEEL);
    c.rect(x + 2, bottom - 9, 3, 2, STEEL);
    block(c, Rect::new(x - 8, bottom - 3, 17, 3), STEEL);
    c.rect(x - 4, bottom - 6, 4, 3, CERAMIC);
    c.rect(x + 2, bottom - 6, 4, 3, CERAMIC);
    // Beans.
    c.rect(x - 4, bottom - 21, 9, 5, edge(BRASS));
    c.rect(x - 3, bottom - 20, 7, 4, rgb(0x7A4A34));
    c.hline(x - 4, bottom - 21, 9, BRASS);
}

fn fridge(c: &mut Canvas, r: Rect) {
    ground(c, r.x, r.w, F - 2);
    c.rect(r.x + 2, r.bottom() - 1, 3, 2, edge(MINT));
    c.rect(r.right() - 5, r.bottom() - 1, 3, 2, edge(MINT));
    let r = Rect::new(r.x, r.y, r.w, r.h - 1);
    c.soft_rect(r, edge(MINT));
    let i = r.inset(1);
    c.soft_rect(i, MINT);
    c.vline(i.x, i.y + 1, i.h - 2, tint(MINT, 90));
    c.rect(i.right() - 2, i.y + 1, 2, i.h - 2, shade(MINT, 50));
    c.hline(i.x, i.y + 15, i.w, edge(MINT));
    c.hline(i.x, i.y + 16, i.w, tint(MINT, 70));
    c.rect(i.x + 2, i.y + 9, 2, 5, CERAMIC);
    c.rect(i.x + 2, i.y + 19, 2, 8, CERAMIC);
    // Notes and magnets.
    c.rect(i.x + 7, i.y + 3, 5, 5, NOTES[0]);
    c.set(i.x + 9, i.y + 3, RED);
    c.rect(i.x + 6, i.y + 19, 6, 7, PAPER);
    c.hline(i.x + 7, i.y + 21, 4, shade(PAPER, 100));
    c.hline(i.x + 7, i.y + 23, 3, shade(PAPER, 100));
    c.set(i.x + 8, i.y + 19, rgb(0x3F7BD9));
    // A plant lives on top.
    pot(c, r.x + 9, r.y, 11, 7, CLAY);
    ivy(c, r.x + 3, r.y - 8, &[14, 6, 4, 7, 19]);
}

fn sitting(c: &mut Canvas) {
    // Picture of the sea above the sofa.
    framed(c, Rect::new(148, 217, 28, 19), BRASS, |c, w, h| {
        c.rect(0, 0, w, h, rgb(0xE8B08A));
        c.rect(0, h - 7, w, 7, rgb(0x4E7A9C));
        c.disc(w - 7, h - 8, 3, rgb(0xFFE0A0));
        c.rect(0, h - 7, w, 7, rgb(0x4E7A9C));
        c.hline(w - 9, h - 5, 6, rgb(0xE8C0A0));
        c.hline(3, h - 3, 6, rgb(0x7AA0B8));
        c.vline(8, h - 12, 6, PAPER);
        c.rect(5, h - 10, 3, 4, PAPER);
        c.hline(4, h - 6, 9, WALNUT);
    });
    let color = rgb(0x4F7F8C);
    let floor = F - 1;
    ground(c, 145, 38, floor);
    c.soft_rect(Rect::new(146, floor - 25, 36, 23), edge(color));
    c.soft_rect(Rect::new(147, floor - 24, 34, 21), color);
    c.hline(149, floor - 24, 30, tint(color, 90));
    c.vline(164, floor - 22, 10, shade(color, 80));
    c.rect(148, floor - 12, 32, 5, tint(color, 26));
    c.hline(148, floor - 7, 32, shade(color, 100));
    for x in [143, 180] {
        c.soft_rect(Rect::new(x, floor - 17, 6, 16), edge(color));
        c.rect(x + 1, floor - 16, 4, 14, color);
        c.rect(x + 1, floor - 16, 4, 2, tint(color, 80));
    }
    block(c, Rect::new(158, floor - 20, 9, 9), rgb(0xD9A03C));
    c.rect(161, floor - 17, 3, 3, tint(rgb(0xD9A03C), 90));
    // Floor lamp.
    let x = 190;
    c.rect(x - 4, floor - 2, 9, 2, edge(BRASS));
    c.vline(x, floor - 46, 44, BRASS);
    for (i, half) in [3, 3, 4, 4, 5, 5, 6, 6].into_iter().enumerate() {
        let y = floor - 54 + i as i32;
        c.rect(x - half - 1, y, 2 * half + 3, 1, edge(CLAY));
    }
}

pub fn shine(c: &mut Canvas) {
    for (x, w) in SHELVES {
        c.hline(x + 2, F - 58, w - 4, BULB);
        c.glow(x + w / 2, F - 57, 14, rgb(0x5A4020), 90);
    }
    sconce_light(c, DOOR_X, PORCH);
    let floor = F - 1;
    for (i, half) in [3, 3, 4, 4, 5, 5, 6, 6].into_iter().enumerate() {
        let y = floor - 54 + i as i32;
        let color = if i < 2 { rgb(0xF0A858) } else { LAMP_WARM };
        c.rect(190 - half, y, 2 * half + 1, 1, color);
    }
    c.glow(190, floor - 50, 18, rgb(0x6A4A20), 110);
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    let open = stage
        .actors
        .iter()
        .any(|a| (a.x - DOOR_X as f32).abs() < 14.0 && (a.y - F as f32).abs() < 2.0);
    if open {
        open_door(c);
    }
    steam(c, time);
}

/// The door stands open to the street: dusk, a street lamp, the leaf at the side.
fn open_door(c: &mut Canvas) {
    let r = DOOR.inset(1);
    for y in 0..r.h {
        c.hline(r.x, r.y + y, r.w, sky::sky_color(110 + y * 2));
    }
    let far = rgb(0x35285A);
    c.rect(r.x + 6, r.y + 14, 6, r.h - 20, far);
    c.rect(r.x + 12, r.y + 19, 7, r.h - 25, shade(far, 60));
    c.rect(r.x + 8, r.y + 18, 2, 3, LAMP_WARM);
    c.rect(r.x + 14, r.y + 24, 2, 3, LAMP_WARM);
    c.rect(r.x, r.bottom() - 6, r.w, 6, rgb(0x5C5478));
    c.hline(r.x, r.bottom() - 6, r.w, rgb(0x7A7094));
    // The leaf, seen almost from its edge.
    let leaf = rgb(0x3A6A60);
    c.rect(r.x, r.y, 5, r.h, leaf);
    c.vline(r.x + 4, r.y, r.h, edge(leaf));
    c.rect(r.x + 1, r.y + 5, 2, 10, sky::sky_color(130));
    c.rect(r.x + 3, r.y + 21, 1, 3, BRASS);
}

/// Two wisps that wind up from the machine in steps.
fn steam(c: &mut Canvas, time: f32) {
    const WAVE: [i32; 8] = [0, 0, 1, 2, 2, 2, 1, 0];
    let (x, bottom) = MACHINE;
    let step = (time * 4.0) as i32;
    for (dx, high) in [(-8, 17), (6, 22)] {
        for k in 0..high {
            // Gaps travel up along the wisp.
            if (k - step + dx).rem_euclid(9) < 2 {
                continue;
            }
            let sway = WAVE[(k + step / 2).rem_euclid(8) as usize];
            let a = 210 - 170 * k / high;
            let wide = if k > high / 2 { 3 } else { 2 };
            c.rect(
                x + dx + sway,
                bottom - 17 - k,
                wide,
                1,
                alpha(rgb(0xFFF6EA), a as u8),
            );
        }
    }
}

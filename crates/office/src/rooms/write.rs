//! Middle right: the room where things are written. Six desks along one long window
//! with the evening city.

use guild_core::layout::{FLOORS, Place, spots};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell::{self, PARTITION, WALL_RIGHT};

use super::lead::{mug, succulent};
use super::pane;

const F: i32 = FLOORS[1];
const TOP: i32 = shell::ceiling(F);
const X0: i32 = WALL_RIGHT + PARTITION;
const X1: i32 = 472;

pub const MOODS: [Mood; 1] = [Mood {
    area: Rect::new(WALL_RIGHT, TOP, X1 + 1 - WALL_RIGHT, 90),
    ambient: shell::DARK,
    lamps: &[
        Lamp::oval(300, 112, 60, 30, LIGHT_WARM, 45),
        Lamp::oval(372, 112, 60, 30, LIGHT_WARM, 45),
        Lamp::oval(444, 112, 50, 30, LIGHT_WARM, 45),
        Lamp::oval(372, 196, 130, 26, LIGHT_GOLD, 60),
        Lamp::oval(341, 190, 30, 22, LIGHT_WARM, 40),
        Lamp::oval(431, 190, 30, 22, LIGHT_WARM, 40),
        Lamp::oval(372, 180, 110, 16, LIGHT_DUSK, 25),
    ],
}];

const WINDOW: Rect = Rect::new(286, 120, 178, 40);
const PANES: i32 = 6;

fn bay(i: i32) -> Rect {
    Rect::new(WINDOW.x + 30 * i, WINDOW.y, 28, WINDOW.h)
}

pub fn wall(c: &mut Canvas) {
    let w = X1 - X0;
    c.rect(X0, TOP, w, 82, WRITE_PLUM);
    c.rect(X0, TOP, w, 3, BEAM);
    c.hline(X0, TOP + 3, w, shade(WRITE_PLUM, 100));
    // Beams across the ceiling.
    for x in (X0 + 14..X1).step_by(60) {
        c.rect(x, TOP, 6, 6, BEAM);
        c.vline(x + 5, TOP, 6, shade(BEAM, 90));
        c.hline(x, TOP + 5, 6, shade(BEAM, 110));
    }
    c.rect(X0, F - 30, w, 24, shade(WRITE_PLUM, 30));
    c.hline(X0, F - 30, w, tint(WRITE_PLUM, 40));
    for x in (X0 + 6..X1).step_by(10) {
        c.vline(x, F - 28, 20, shade(WRITE_PLUM, 56));
    }
    skirting(c, X0, X1, F, WALNUT);
    planks(c, WALL_RIGHT, X1, F, OAK);
}

pub fn glass(c: &mut Canvas, sky: &Canvas) {
    for i in 0..PANES {
        pane(c, sky, bay(i));
        if i % 2 == 1 {
            glint(c, bay(i));
        }
    }
}

pub fn things(c: &mut Canvas) {
    let frame = PALE_WOOD;
    let r = Rect::new(WINDOW.x - 3, WINDOW.y - 3, WINDOW.w + 6, WINDOW.h + 6);
    c.frame(r, edge(frame));
    c.frame(r.inset(1), frame);
    c.hline(r.x + 1, r.y + 1, r.w - 2, tint(frame, 70));
    c.frame(r.inset(2), shade(frame, 110));
    for i in 0..PANES {
        let b = bay(i);
        if i > 0 {
            c.vline(b.x - 2, b.y, b.h, frame);
            c.vline(b.x - 1, b.y, b.h, shade(frame, 90));
        }
        c.hline(b.x, b.y + 11, b.w, frame);
        c.hline(b.x, b.y + 12, b.w, shade(frame, 110));
    }
    let sill = WINDOW.bottom() + 2;
    c.rect(WINDOW.x - 3, sill, WINDOW.w + 8, 4, edge(frame));
    c.rect(WINDOW.x - 3, sill, WINDOW.w + 8, 3, frame);
    c.hline(WINDOW.x - 3, sill, WINDOW.w + 8, tint(frame, 90));
    // Life on the sill, between the heads.
    herb(c, 313, sill, CLAY, true);
    pile(c, 339, sill, 9, 3, 3);
    herb(c, 372, sill, MINT, false);
    cactus(c, 403, sill);
    rocket(c, 433, sill);
    ivy(c, 285, TOP + 6, &[16, 25, 20, 11]);
    ivy(c, 460, TOP + 6, &[10, 19, 28, 15]);
    for (i, s) in spots(Place::Write).iter().enumerate() {
        chair(c, s.x, [VELVET, LEATHER, LEAF_DARK][i % 3]);
        monitor(c, s.x, i);
    }
    wire(c);
}

fn chair(c: &mut Canvas, x: i32, color: Color) {
    c.soft_rect(Rect::new(x - 11, F - 19, 9, 13), edge(color));
    c.soft_rect(Rect::new(x - 10, F - 18, 7, 11), color);
    c.vline(x - 10, F - 16, 8, tint(color, 80));
}

fn screen_of(x: i32) -> Rect {
    Rect::new(x + 10, F - 19, 9, 8)
}

fn monitor(c: &mut Canvas, x: i32, i: usize) {
    let s = screen_of(x);
    let color = if i.is_multiple_of(2) { IRON } else { STEEL };
    c.rect(s.x + 3, s.bottom(), 3, 5, edge(color));
    block(c, Rect::new(s.x - 2, s.y - 2, s.w + 4, s.h + 4), color);
    c.fill(s, SCREEN_OFF);
}

fn cactus(c: &mut Canvas, x: i32, bottom: i32) {
    let colors = [
        ('o', rgb(0x234A42)),
        ('g', LEAF),
        ('l', rgb(0x8CC86A)),
        ('p', rgb(0xF08FA8)),
    ];
    let art = [
        "...p...", "..ogo..", "o.olgo.", "googgo.", "oggggoo", ".oolggo", "..oggo.", "..oggo.",
    ];
    c.sprite(&art, &colors, x - 3, bottom - 11, false);
    c.rect(x - 3, bottom - 4, 7, 4, edge(CLAY));
    c.rect(x - 2, bottom - 4, 5, 3, CLAY);
    c.hline(x - 2, bottom - 4, 5, tint(CLAY, 70));
}

fn rocket(c: &mut Canvas, x: i32, bottom: i32) {
    let colors = [
        ('o', rgb(0x3A2A48)),
        ('w', CERAMIC),
        ('s', shade(CERAMIC, 60)),
        ('r', RED),
        ('b', CYAN),
    ];
    let art = [
        "...o...", "..oro..", ".orrro.", ".owwso.", ".obbso.", ".owwso.", "orwwsro", "oroooro",
        "oo.r.oo",
    ];
    c.sprite(&art, &colors, x - 3, bottom - 9, false);
}

/// Points of the string of lights under the ceiling.
fn bulbs() -> impl Iterator<Item = (i32, i32)> {
    (0..19).map(|i| {
        let x = X0 + 6 + i * 10;
        let k = (i * 10) % 60;
        // Three sagging pieces between the beams.
        let sag = 9 * (900 - (k - 30) * (k - 30)) / 900;
        (x, TOP + 5 + sag)
    })
}

fn wire(c: &mut Canvas) {
    let points: Vec<_> = bulbs().collect();
    for w in points.windows(2) {
        c.line(w[0].0, w[0].1 - 2, w[1].0, w[1].1 - 2, rgb(0x3A3048));
    }
}

const FAIRY: [Color; 4] = [rgb(0xFFD98A), rgb(0xFF9E8A), rgb(0x9AD8F0), rgb(0xF6B0D8)];

pub fn shine(c: &mut Canvas) {
    for (i, (x, y)) in bulbs().enumerate() {
        c.rect(x, y - 1, 2, 3, FAIRY[i % 4]);
        c.set(x, y - 1, BULB);
        c.glow(x + 1, y, 6, rgb(0x4A3020), 90);
    }
    for (i, s) in spots(Place::Write).iter().enumerate() {
        // Screens of empty desks sleep with a small light.
        let r = screen_of(s.x);
        c.fill(r, SCREEN_OFF);
        c.set(r.x + 1 + i as i32, r.y + 3, rgb(0x5A5E8C));
        c.set(r.right() - 1, r.bottom(), LED_AMBER);
    }
}

pub fn front(c: &mut Canvas) {
    for (i, s) in spots(Place::Write).iter().enumerate() {
        let r = Rect::new(s.x - 11, F - 6, 29, 10);
        let wood = if i % 2 == 0 { PALE_WOOD } else { OAK };
        block(c, r, wood);
        c.rect(r.x + 1, r.y + 1, r.w - 2, 2, tint(wood, 80));
        c.hline(r.x + 1, r.y + 3, r.w - 2, shade(wood, 110));
        c.rect(r.x + 2, r.y + 5, 17, 4, shade(wood, 34));
        c.rect(r.right() - 9, r.y + 4, 7, 2, shade(wood, 30));
        c.rect(r.right() - 9, r.y + 7, 7, 2, shade(wood, 30));
        c.rect(r.right() - 6, r.y + 4, 2, 1, BRASS);
        c.rect(r.right() - 6, r.y + 7, 2, 1, BRASS);
        // Keyboard.
        c.rect(s.x + 1, r.y + 1, 8, 2, CERAMIC);
        c.hline(s.x + 1, r.y + 2, 8, shade(CERAMIC, 90));
        let y = r.y;
        match i {
            // Only at the left end and low: the writer's face stays free.
            0 => mug(c, r.x - 1, y, rgb(0x5E9891)),
            2 => succulent(c, r.x, y, CLAY),
            3 => pile(c, r.x, y, 4, 2, 4),
            5 => mug(c, r.x - 1, y, rgb(0xD8605A)),
            _ => {}
        }
        // Notes stuck to the front.
        if i == 1 || i == 4 {
            c.rect(r.x + 5, r.y + 4, 4, 4, NOTES[i % 5]);
            c.rect(r.x + 11, r.y + 5, 4, 4, NOTES[(i + 1) % 5]);
        }
    }
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    let all = spots(Place::Write);
    for a in &stage.actors {
        if a.place != Place::Write || a.act != Act::Work || a.index >= all.len() {
            continue;
        }
        let r = screen_of(all[a.index].x);
        code(c, r, a.index as i32, (time * 3.0) as i32);
        // The glow of the screen on what stands around.
        c.glow(r.x + 4, r.y + 4, 12, rgb(0x1C3A54), 110);
    }
    // One of the coloured lights goes out for a moment.
    let step = (time * 1.5) as i32;
    let k = noise(step, 1, 2) as usize % 19;
    if let Some((x, y)) = bulbs().nth(k) {
        c.rect(x, y - 1, 2, 3, mix(FAIRY[k % 4], rgb(0x3A3048), 150));
    }
}

/// Lines of code that grow and scroll, eight letters a second.
fn code(c: &mut Canvas, r: Rect, seed: i32, step: i32) {
    c.fill(r, SCREEN);
    c.hline(r.x, r.y, r.w, SCREEN_EDGE);
    let rows = 3;
    let first = step / 6;
    for k in 0..rows {
        let n = noise(first + k, seed, 17) as i32;
        let indent = n % 3;
        let full = 2 + (n >> 3) % (r.w - 3 - indent);
        let len = if k == rows - 1 {
            full.min(step % 6 + 1)
        } else {
            full
        };
        let y = r.y + 2 + 2 * k;
        let color = CODE[(n >> 7) as usize % CODE.len()];
        c.hline(r.x + 1 + indent, y, len, color);
        if len > 3 {
            c.hline(r.x + 1 + indent, y, 2, CODE[(n >> 9) as usize % CODE.len()]);
        }
        if k == rows - 1 && step % 2 == 0 {
            c.set(r.x + 1 + indent + len, y, BULB);
        }
    }
}

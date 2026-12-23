//! The house itself: outer walls, slabs, partitions, the edge of the roof and the
//! pavement under the ground floor.

use guild_core::layout::{FLOORS, HEIGHT, WIDTH};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, rgb, shade, tint};

use crate::colors::*;
use crate::light::{DUSK, Mood};
use crate::props::{bricks, edge, noise, plate};

/// Partitions between the stairs and the rooms, left edge and width.
pub const WALL_LEFT: i32 = 198;
pub const WALL_RIGHT: i32 = 277;
pub const PARTITION: i32 = 6;

/// Top of the room above floor line `floor`.
pub const fn ceiling(floor: i32) -> i32 {
    floor - 86
}

/// The cut faces keep the same half-light everywhere: they are outside the rooms.
pub const MOODS: [Mood; 6] = [
    face(0, 0, WIDTH, 14),
    face(0, 104, WIDTH, 4),
    face(0, 198, WIDTH, 4),
    face(0, 292, WIDTH, 8),
    face(0, 0, 7, HEIGHT),
    face(473, 0, 7, HEIGHT),
];

const fn face(x: i32, y: i32, w: i32, h: i32) -> Mood {
    Mood {
        area: Rect::new(x, y, w, h),
        ambient: rgb(0x9A8CB4),
        lamps: &[],
    }
}

pub const DARK: Color = DUSK;

pub fn paint(c: &mut Canvas) {
    roof_edge(c);
    for (x, seed) in [(0, 3), (WIDTH - 7, 4)] {
        bricks(c, Rect::new(x, 14, 7, 278), OUTER_BRICK, seed);
    }
    c.vline(7, 14, 278, PLASTER);
    c.vline(WIDTH - 8, 14, 278, shade(PLASTER, 50));
    for floor in [FLOORS[1], FLOORS[2]] {
        slab(c, floor);
    }
    pavement(c, 0, WIDTH, 0, 0);
}

/// Cornice above the top rooms; the roof itself is painted around the scene.
fn roof_edge(c: &mut Canvas) {
    let stone = rgb(0xB59A94);
    c.rect(0, 0, WIDTH, 14, stone);
    c.hline(0, 0, WIDTH, tint(stone, 90));
    c.rect(0, 1, WIDTH, 3, tint(stone, 24));
    c.hline(0, 4, WIDTH, shade(stone, 100));
    for x in (3..WIDTH).step_by(12) {
        // Brackets under the cornice.
        plate(c, Rect::new(x, 5, 5, 5), stone);
        c.rect(x + 5, 5, 2, 5, shade(stone, 120));
    }
    c.hline(0, 10, WIDTH, tint(stone, 50));
    c.rect(0, 11, WIDTH, 3, BEAM);
    c.hline(0, 13, WIDTH, edge(BEAM));
}

fn slab(c: &mut Canvas, floor: i32) {
    let y = floor + 4;
    c.rect(0, y, WIDTH, 4, BEAM);
    c.hline(0, y, WIDTH, tint(BEAM, 50));
    c.hline(0, y + 3, WIDTH, edge(BEAM));
    for x in (4..WIDTH).step_by(20) {
        c.rect(x, y + 1, 5, 2, tint(BEAM, 44));
        c.vline(x + 5, y + 1, 2, shade(BEAM, 110));
    }
}

/// Paving stones from `x0` to `x1` of the scene, whose corner is at `(ox, oy)`.
/// The same rows run on outside the house.
pub fn pavement(c: &mut Canvas, x0: i32, x1: i32, ox: i32, oy: i32) {
    let y = oy + 292;
    c.rect(ox + x0, y, x1 - x0, 8, STONE);
    for (row, (dy, h)) in [(0, 3), (3, 5)].into_iter().enumerate() {
        let step = 22 + 6 * row as i32;
        for i in x0.div_euclid(step)..=(x1 - 1).div_euclid(step) {
            let n = noise(i, row as i32, 77);
            let tone = match n % 5 {
                0 => shade(STONE, 26),
                1 => tint(STONE, 26),
                _ => STONE,
            };
            let a = (i * step).max(x0);
            let b = ((i + 1) * step).min(x1);
            c.rect(ox + a, y + dy, b - a, h, tone);
            c.hline(ox + a, y + dy, b - a, tint(tone, 40));
            if i * step >= x0 {
                c.vline(ox + i * step, y + dy, h, shade(STONE, 90));
            }
        }
        c.hline(ox + x0, y + dy + h - 1, x1 - x0, shade(STONE, 90));
    }
}

/// A wall seen from its end: solid above a passage of a door's height.
pub fn partition(c: &mut Canvas, x: i32, w: i32, floor: i32, color: Color) {
    let top = ceiling(floor);
    let door = floor - 44;
    c.rect(x, top, w, door - top, color);
    c.vline(x, top, door - top, tint(color, 70));
    c.vline(x + w - 1, top, door - top, edge(color));
    // Far jamb of the passage.
    let jamb = shade(WALNUT, 60);
    c.rect(x, door, w, floor - 4 - door, edge(jamb));
    c.rect(x + 1, door, w - 2, floor - 4 - door, jamb);
    c.vline(x + 1, door, floor - 4 - door, tint(jamb, 40));
    c.vline(x + w - 2, door, floor - 4 - door, shade(jamb, 120));
    // Lintel.
    c.rect(x - 1, door - 3, w + 2, 4, edge(WALNUT));
    c.rect(x, door - 2, w, 2, WALNUT);
    c.hline(x, door - 2, w, tint(WALNUT, 80));
}

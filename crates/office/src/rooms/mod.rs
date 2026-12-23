//! One module per room. Each gives its walls, the glass of its windows, its things,
//! what shines in it, the furniture in front and what moves.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect};

pub mod lead;
pub mod library;
pub mod lounge;
pub mod server;
pub mod stairs;
pub mod study;
pub mod web;
pub mod write;

/// Clock hands that jump once a second and once in five.
pub fn hands(c: &mut Canvas, (x, y): (i32, i32), long: i32, short: i32, time: f32, color: Color) {
    const TURN: [(i32, i32); 12] = [
        (0, -4),
        (2, -4),
        (4, -2),
        (4, 0),
        (4, 2),
        (2, 4),
        (0, 4),
        (-2, 4),
        (-4, 2),
        (-4, 0),
        (-4, -2),
        (-2, -4),
    ];
    let mut hand = |step: usize, len: i32| {
        let (dx, dy) = TURN[step % 12];
        c.line(x, y, x + dx * len / 4, y + dy * len / 4, color);
    };
    hand((time.max(0.0) / 5.0) as usize + 8, short);
    hand(time.max(0.0) as usize, long);
}

/// A halo that does not leave its room.
pub fn halo(c: &mut Canvas, room: Rect, at: (i32, i32), radius: i32, color: Color, power: u8) {
    c.within(room, |c| {
        c.glow(at.0 - room.x, at.1 - room.y, radius, color, power);
    });
}

/// Copies a rectangular pane out of the picture of the sky.
pub fn pane(c: &mut Canvas, sky: &Canvas, r: Rect) {
    c.blit_part(sky, r, r.x, r.y, false);
}

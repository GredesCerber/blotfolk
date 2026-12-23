//! Top left: the library with armchairs and the archive with a card catalogue.

use guild_core::layout::{FLOORS, Place};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell::{self, PARTITION, WALL_LEFT};

use super::hands;

const F: i32 = FLOORS[2];
const TOP: i32 = shell::ceiling(F);
const X0: i32 = 8;

pub const MOODS: [Mood; 1] = [Mood {
    area: Rect::new(X0 - 1, TOP, WALL_LEFT + 6 - X0 + 1, 90),
    ambient: shell::DARK,
    lamps: &[
        Lamp::oval(34, 24, 38, 34, LIGHT_WARM, 55),
        Lamp::oval(112, 24, 30, 34, LIGHT_WARM, 50),
        Lamp::oval(72, 78, 58, 40, LIGHT_GOLD, 90),
        Lamp::cone((163, 32), (12, 52, 72), LIGHT_WARM, 100),
        Lamp::oval(78, 96, 30, 14, LIGHT_DUSK, 25),
        Lamp::oval(187, 31, 16, 16, LIGHT_WARM, 60),
    ],
}];

const WINDOW: Rect = Rect::new(65, 28, 27, 36);
const CATALOGUE: Rect = Rect::new(130, 54, 66, 42);
const CLOCK: (i32, i32) = (187, 31);

pub fn wall(c: &mut Canvas) {
    let w = WALL_LEFT - X0;
    c.rect(X0, TOP, w, 82, LIBRARY_GREEN);
    // A quiet leaf pattern.
    for row in 0..9 {
        for col in 0..w / 10 + 1 {
            let (x, y) = (X0 + col * 10 + (row % 2) * 5, TOP + 6 + row * 8);
            if x + 2 < WALL_LEFT {
                c.vline(x, y, 3, tint(LIBRARY_GREEN, 24));
                c.set(x - 1, y + 1, tint(LIBRARY_GREEN, 16));
                c.set(x + 1, y + 1, shade(LIBRARY_GREEN, 26));
            }
        }
    }
    c.rect(X0, TOP, w, 3, WALNUT);
    c.hline(X0, TOP + 3, w, shade(LIBRARY_GREEN, 100));
    panelling(c, Rect::new(X0, F - 34, w, 28), WALNUT, 27);
    skirting(c, X0, WALL_LEFT, F, WALNUT);
    planks(c, X0, WALL_LEFT + PARTITION, F, OAK);
}

pub fn glass(c: &mut Canvas, sky: &Canvas) {
    let r = WINDOW;
    // An arch: the upper rows get narrower.
    for y in 0..r.h {
        let cut = [9, 6, 5, 3, 2, 2, 1, 1]
            .get(y as usize)
            .copied()
            .unwrap_or(0);
        let row = Rect::new(r.x + cut, r.y + y, r.w - 2 * cut, 1);
        c.hline(row.x - 3, row.y, row.w + 6, edge(WALNUT));
        c.hline(row.x - 2, row.y, row.w + 4, rgb(0x9A6A52));
        c.hline(row.x - 1, row.y, row.w + 2, edge(WALNUT));
        c.blit_part(sky, row, row.x, row.y, false);
    }
    c.hline(r.x + 9, r.y - 1, r.w - 18, edge(WALNUT));
    c.hline(r.x + 8, r.y - 2, r.w - 16, rgb(0x9A6A52));
    let bar = rgb(0x9A6A52);
    c.vline(r.x + 9, r.y, r.h, bar);
    c.vline(r.x + 18, r.y, r.h, bar);
    c.hline(r.x, r.y + 13, r.w, bar);
    c.hline(r.x, r.y + 25, r.w, bar);
    glint(c, Rect::new(r.x + 2, r.y + 8, r.w - 4, r.h - 8));
}

pub fn things(c: &mut Canvas) {
    rug(c, 16, 122, F, rgb(0xA8485A));
    // Bookcases with cupboards below.
    for (x, w, doors, seed) in [(12, 48, 4, 7), (97, 30, 2, 31)] {
        bookcase(c, Rect::new(x, 22, w, 43), 3, WALNUT, seed);
        cupboard(c, Rect::new(x - 1, 65, w + 2, 31), doors, WALNUT);
        c.rect(x - 2, 64, w + 4, 3, edge(WALNUT));
        c.rect(x - 1, 64, w + 2, 2, tint(WALNUT, 40));
        c.rect(x - 1, 19, w + 2, 4, edge(WALNUT));
        c.rect(x, 20, w, 2, tint(WALNUT, 60));
        // Brass lamp over the books.
        let m = x + w / 2;
        c.vline(m, 16, 4, BRASS);
        c.rect(m - 7, 15, 15, 2, BRASS);
        c.hline(m - 7, 15, 15, tint(BRASS, 120));
    }
    ladder(c);
    window_seat(c);
    armchair(c, 30, VELVET);
    armchair(c, 113, LEATHER);
    reading_table(c, 72);
    archive(c);
}

fn ladder(c: &mut Canvas) {
    // Rolls along a brass rail in front of the books.
    c.hline(12, 26, 48, BRASS);
    c.hline(12, 27, 48, shade(BRASS, 120));
    let wood = PALE_WOOD;
    for k in 0..70 {
        let (x, y) = (45 + k / 12, 26 + k);
        for dx in [0, 7] {
            c.rect(x + dx - 1, y, 3, 1, edge(wood));
            c.set(x + dx, y, wood);
        }
        if k % 8 == 5 {
            c.rect(x + 1, y, 6, 1, tint(wood, 50));
            c.rect(x + 1, y + 1, 6, 1, edge(wood));
        }
    }
}

fn window_seat(c: &mut Canvas) {
    let r = Rect::new(62, 76, 34, 20);
    cupboard(c, r, 2, WALNUT);
    block(c, Rect::new(61, 73, 36, 6), rgb(0xA8687C));
    c.hline(63, 77, 32, shade(rgb(0xA8687C), 60));
    block(c, Rect::new(86, 65, 9, 9), rgb(0xC89A58));
    c.rect(89, 68, 3, 3, tint(rgb(0xC89A58), 90));
}

/// High back, round arms. The reader stands in front of it as if just got up.
fn armchair(c: &mut Canvas, x: i32, color: Color) {
    let floor = F - 1;
    ground(c, x - 12, 24, floor);
    c.rect(x - 10, floor - 3, 3, 3, edge(WALNUT));
    c.rect(x + 7, floor - 3, 3, 3, edge(WALNUT));
    // Back.
    c.soft_rect(Rect::new(x - 10, floor - 28, 20, 26), edge(color));
    c.soft_rect(Rect::new(x - 9, floor - 27, 18, 24), color);
    c.rect(x - 7, floor - 27, 14, 1, tint(color, 80));
    c.rect(x - 7, floor - 24, 14, 13, shade(color, 26));
    for (dx, dy) in [(-4, -21), (1, -21), (-4, -16), (1, -16), (6, -21), (6, -16)] {
        c.set(x + dx - 1, floor + dy, shade(color, 110));
    }
    // Seat and arms.
    c.rect(x - 9, floor - 11, 18, 5, tint(color, 26));
    c.rect(x - 9, floor - 6, 18, 3, shade(color, 40));
    for ax in [x - 13, x + 8] {
        c.soft_rect(Rect::new(ax, floor - 16, 6, 14), edge(color));
        c.rect(ax + 1, floor - 15, 4, 12, color);
        c.rect(ax + 1, floor - 15, 4, 2, tint(color, 70));
        c.vline(ax + 4, floor - 13, 10, shade(color, 60));
    }
}

/// A small table with a green banker's lamp and a pile of books.
fn reading_table(c: &mut Canvas, x: i32) {
    let floor = F - 1;
    ground(c, x - 6, 12, floor);
    let wood = MAHOGANY;
    c.rect(x - 1, floor - 13, 3, 12, edge(wood));
    c.vline(x, floor - 13, 11, wood);
    c.rect(x - 4, floor - 2, 9, 2, edge(wood));
    block(c, Rect::new(x - 8, floor - 16, 17, 4), wood);
    pile(c, x - 7, floor - 16, 6, 3, 9);
    // Lamp.
    c.rect(x + 2, floor - 18, 5, 2, BRASS);
    c.vline(x + 4, floor - 24, 6, BRASS);
    c.soft_rect(Rect::new(x - 1, floor - 29, 11, 6), edge(LAMP_GREEN));
    c.soft_rect(Rect::new(x, floor - 28, 9, 4), LAMP_GREEN);
    c.hline(x + 1, floor - 28, 6, tint(LAMP_GREEN, 110));
}

fn archive(c: &mut Canvas) {
    let r = CATALOGUE;
    // Shelf with archive boxes and rolls on the wall.
    c.rect(130, 41, 44, 3, edge(WALNUT));
    c.rect(130, 41, 44, 2, tint(WALNUT, 40));
    for x in [134, 168] {
        c.rect(x, 44, 2, 4, edge(WALNUT));
    }
    carton(c, Rect::new(131, 29, 14, 12));
    carton(c, Rect::new(145, 32, 11, 9));
    for (i, x) in [158, 162, 166, 170].into_iter().enumerate() {
        let h = 9 + (i as i32 * 5) % 4;
        c.rect(x, 41 - h, 4, h, edge(PAPER));
        c.rect(x + 1, 42 - h, 2, h - 1, shade(PAPER, 30 * (i as u8 % 3)));
        c.set(x + 1, 42 - h, shade(PAPER, 140));
    }
    // Card catalogue: a grid of drawers.
    block(c, r, OAK);
    c.rect(r.x - 1, r.y - 1, r.w + 2, 3, edge(OAK));
    c.rect(r.x, r.y - 1, r.w, 2, tint(OAK, 60));
    for row in 0..4 {
        for col in 0..5 {
            drawer(c, col, row, 0);
        }
    }
    // Clock.
    let (x, y) = CLOCK;
    c.disc(x, y, 7, edge(BRASS));
    c.disc(x, y, 6, BRASS);
    c.disc(x, y, 5, PAPER);
    for (dx, dy) in [(0, -4), (4, 0), (0, 4), (-4, 0)] {
        c.set(x + dx, y + dy, IRON);
    }
    pendant(c, 163, TOP, 32, 10, STEEL);
}

fn drawer(c: &mut Canvas, col: i32, row: i32, out: i32) {
    let r = CATALOGUE;
    let (x, y) = (r.x + 3 + col * 12, r.y + 4 + row * 9);
    let wood = shade(OAK, 16 + 10 * row as u8);
    c.rect(x, y, 12, 8, shade(wood, 90));
    plate(
        c,
        Rect::new(x, y + out, 11, 7),
        tint(wood, 10 + 10 * out as u8),
    );
    c.rect(x + 3, y + 1 + out, 5, 2, PAPER);
    c.rect(x + 4, y + 4 + out, 3, 1, BRASS);
}

pub fn shine(c: &mut Canvas) {
    bulb(c, 163, 33, 10);
    // Light under the brass lamps and the green shade.
    for m in [36, 112] {
        c.hline(m - 6, 17, 13, LAMP_WARM);
        c.glow(m, 18, 10, rgb(0x5A4020), 90);
    }
    c.hline(73, F - 24, 7, BULB);
    c.glow(76, F - 22, 15, rgb(0x6A4A20), 100);
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    hands(c, CLOCK, 4, 3, time, IRON);
    // Somebody searches: a drawer of cards is pulled out beside them.
    for a in stage.actors.iter().filter(|a| a.place == Place::Search) {
        if a.act == Act::Work && a.index < 3 {
            let step = (time * 0.7) as i32 + a.index as i32 * 2;
            let col = [1, 3, 3][a.index];
            let row = noise(step, a.index as i32, 4) as i32 % 2;
            let x = CATALOGUE.x + 3 + col * 12;
            let y = CATALOGUE.y + 4 + row * 9;
            c.rect(x + 1, y - 2, 9, 3, rgb(0xE8D8BC));
            c.rect(x + 3, y - 3, 2, 1, rgb(0xE8D8BC));
            c.rect(x + 7, y - 3, 2, 1, rgb(0xF08FA8));
            drawer(c, col, row, 1);
        }
    }
    cat(c, time);
}

/// The archivist: sleeps on the catalogue, only the tail and the back move.
fn cat(c: &mut Canvas, time: f32) {
    let fur = rgb(0xD08A4E);
    let colors = [
        ('o', rgb(0x4A2A38)),
        ('f', fur),
        ('s', shade(fur, 60)),
        ('l', tint(fur, 80)),
        ('p', rgb(0xF0B0A0)),
    ];
    let (x, y) = (176, CATALOGUE.y - 10);
    let breath = (time * 0.8) as i32 % 2;
    const BODY: [&str; 9] = [
        ".o..o...........",
        "ofoofo.oooooo...",
        "offfffolfffsfo..",
        "ofoofoffsffsffo.",
        "olpfffffsffsfffo",
        ".offfffffsffsfso",
        "..osffffffffffso",
        "..ollsooolllssso",
        "...oooooooooooo.",
    ];
    if breath == 1 {
        c.sprite(&["....oooo"], &colors, x + 5, y, false);
        c.sprite(&["olffsfo"], &colors, x + 6, y + 1, false);
    }
    c.sprite(&BODY, &colors, x, y, false);
    let tail: [&str; 6] = match (time * 1.3) as i32 % 6 {
        0 | 3 => ["oo.", "ofo", "ofo", "ofo", "oso", ".o."],
        1 | 2 => [".oo", "ofo", "ofo", "ofo", "oso", ".o."],
        _ => ["...", "oo.", "ofo", "ofo", "oso", ".o."],
    };
    c.sprite(&tail, &colors, x + 14, y + 8, false);
}

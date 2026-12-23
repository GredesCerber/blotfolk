//! Top right, first half: the web room with a map of the net and a big globe.

use std::f32::consts::{FRAC_PI_2, PI};

use guild_core::layout::{FLOORS, Place};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell::{self, PARTITION, WALL_RIGHT};

use super::halo;

const F: i32 = FLOORS[2];
const TOP: i32 = shell::ceiling(F);
const X0: i32 = WALL_RIGHT + PARTITION;
/// Left edge of the partition to the study.
pub const STUDY_WALL: i32 = 383;

pub const MOODS: [Mood; 1] = [Mood {
    area: Rect::new(WALL_RIGHT, TOP, STUDY_WALL + 5 - WALL_RIGHT, 90),
    ambient: shell::DARK,
    lamps: &[
        Lamp::oval(320, 40, 70, 50, LIGHT_CYAN, 45),
        Lamp::oval(320, 80, 48, 34, LIGHT_GOLD, 85),
        Lamp::oval(370, 40, 26, 40, LIGHT_CYAN, 30),
        Lamp::cone((366, 58), (6, 24, 44), LIGHT_WARM, 45),
    ],
}];

const MAP: Rect = Rect::new(286, 21, 70, 36);
const SMALL: [Rect; 2] = [Rect::new(360, 21, 19, 16), Rect::new(360, 41, 19, 16)];
const GLOBE: (i32, i32) = (320, 79);
const RADIUS: i32 = 14;

const WORLD: [&str; 13] = [
    "...xxx.xx........x..xxxxxxx....",
    ".xxxxxxx.x....xxxxxxxxxxxxxxx..",
    "..xxxxxx.....x.xxxxxxxxxxxxx...",
    "...xxxxx......xxx.xxxxxxxxx.x..",
    "...xxxx......xxx.xxxxxxxxx.x...",
    "....xx.......xxxxx.xxxxxx......",
    "....xxx......xxxxxx.xx.xx......",
    ".....xxxx.....xxxxx..x..xx.....",
    "......xxxx.....xxx.......xx....",
    "......xxx......xxx........xxx..",
    ".......xx......xx.........xxx..",
    ".......x........x..........x...",
    ".......x.......................",
];

fn is_land(row: i32, col: i32) -> bool {
    let row = row.clamp(0, 12) as usize;
    let col = col.rem_euclid(31) as usize;
    WORLD[row].as_bytes()[col] == b'x'
}

pub fn wall(c: &mut Canvas) {
    let w = STUDY_WALL + 2 - X0;
    c.rect(X0, TOP, w, 82, BROWSE_BLUE);
    // Wide felt panels.
    for (i, x) in (X0..STUDY_WALL).step_by(25).enumerate() {
        if i % 2 == 0 {
            c.rect(x, TOP, 25.min(STUDY_WALL - x), 78, tint(BROWSE_BLUE, 12));
        }
        c.vline(x, TOP, 78, shade(BROWSE_BLUE, 70));
        c.vline(x + 1, TOP, 78, tint(BROWSE_BLUE, 30));
    }
    c.rect(X0, TOP, w, 3, IRON);
    c.hline(X0, F - 26, w, shade(BROWSE_BLUE, 60));
    c.rect(X0, F - 25, w, 18, shade(BROWSE_BLUE, 34));
    skirting(c, X0, STUDY_WALL, F, IRON);
    planks(c, WALL_RIGHT, STUDY_WALL + 5, F, OAK);
}

pub fn things(c: &mut Canvas) {
    rug(c, 300, 341, F, rgb(0x3F6E8E));
    for r in [MAP].into_iter().chain(SMALL) {
        block(c, r, IRON);
        c.fill(r.inset(2), SCREEN);
    }
    // Shelf with routers and a small dish.
    c.rect(288, 63, 16, 3, edge(WALNUT));
    c.rect(288, 63, 16, 2, WALNUT);
    block(c, Rect::new(289, 59, 9, 4), IRON);
    c.vline(290, 55, 4, STEEL);
    c.vline(296, 55, 4, STEEL);
    globe_stand(c);
    kiosk(c, 355);
    snake_plant(c, 376, F - 2, CLAY);
}

fn globe_stand(c: &mut Canvas) {
    let (x, y) = GLOBE;
    let wood = MAHOGANY;
    let floor = F - 1;
    ground(c, x - 9, 18, floor);
    c.rect(x - 1, y + RADIUS, 3, floor - y - RADIUS, edge(wood));
    c.rect(x - 9, floor - 3, 19, 3, edge(wood));
    c.rect(x - 8, floor - 3, 17, 2, wood);
    c.hline(x - 8, floor - 3, 17, tint(wood, 80));
    // Brass ring.
    c.disc(x, y, RADIUS + 3, edge(BRASS));
    c.disc(x, y, RADIUS + 2, BRASS);
    c.disc(x, y, RADIUS + 1, edge(BRASS));
    c.rect(x - 1, y - RADIUS - 5, 3, 3, BRASS);
}

/// A stand with a tablet.
fn kiosk(c: &mut Canvas, x: i32) {
    let floor = F - 1;
    ground(c, x - 4, 8, floor);
    c.rect(x - 1, floor - 14, 3, 13, edge(STEEL));
    c.vline(x, floor - 14, 13, STEEL);
    c.rect(x - 4, floor - 2, 9, 2, edge(STEEL));
    block(c, Rect::new(x - 5, floor - 23, 11, 10), IRON);
    c.rect(x - 3, floor - 21, 7, 6, SCREEN);
}

pub fn shine(c: &mut Canvas) {
    let i = MAP.inset(2);
    c.fill(i, SCREEN);
    for x in (i.x..i.right()).step_by(11) {
        c.vline(x, i.y, i.h, mix(SCREEN, SCREEN_EDGE, 90));
    }
    for y in (i.y + 5..i.bottom()).step_by(8) {
        c.hline(i.x, y, i.w, mix(SCREEN, SCREEN_EDGE, 90));
    }
    let land = rgb(0x2F8E92);
    for row in 0..13 {
        for col in 0..31 {
            if is_land(row, col) {
                let (x, y) = (i.x + 2 + col * 2, i.y + 3 + row * 2);
                c.rect(x, y, 2, 2, land);
                if !is_land(row - 1, col) || row == 0 {
                    c.hline(x, y, 2, tint(land, 60));
                }
            }
        }
    }
    for (x, y) in NODES {
        c.rect(i.x + x, i.y + y, 2, 2, CYAN);
    }
    let room = Rect::new(X0, TOP + 3, STUDY_WALL - X0, 78);
    halo(c, room, (320, 39), 40, rgb(0x0C3A48), 120);
    cat_picture(c, SMALL[0].inset(2));
    chart(c, SMALL[1].inset(2), 0);
    screen(c, Rect::new(352, F - 22, 7, 6), 1);
    globe(c, 5);
}

const NODES: [(i32, i32); 7] = [
    (10, 7),
    (15, 11),
    (19, 21),
    (32, 8),
    (36, 17),
    (47, 12),
    (56, 23),
];

/// What the web is really about.
fn cat_picture(c: &mut Canvas, r: Rect) {
    c.fill(r, rgb(0x3E6C8E));
    let colors = [
        ('o', rgb(0x2A2038)),
        ('f', rgb(0xF0C08A)),
        ('p', rgb(0xF08FA8)),
        ('g', rgb(0x74E07A)),
    ];
    let art = [
        ".f.....f.",
        ".ff...ff.",
        ".fffffff.",
        ".fofffof.",
        ".ffpppff.",
        "..fffff..",
        "pppfffppp",
    ];
    c.sprite(&art, &colors, r.x + 3, r.y + 3, false);
    c.hline(r.x + 1, r.bottom() - 2, 8, rgb(0xF08FA8));
    c.hline(r.x + 9, r.bottom() - 2, 4, rgb(0x2A4A66));
}

fn chart(c: &mut Canvas, r: Rect, step: i32) {
    c.fill(r, SCREEN);
    for k in 0..r.w / 3 {
        let h = 2 + noise(k + step, 0, 6) as i32 % (r.h - 4);
        let color = if k % 3 == 0 { LED_AMBER } else { CYAN };
        c.rect(r.x + 1 + 3 * k, r.bottom() - 1 - h, 2, h, color);
    }
}

fn screen(c: &mut Canvas, r: Rect, step: i32) {
    c.fill(r, rgb(0x24506A));
    c.hline(r.x + 1, r.y + 1, r.w - 2, CYAN);
    for k in 0..2 {
        let w = 2 + noise(k, step, 9) as i32 % (r.w - 3);
        c.hline(r.x + 1, r.y + 3 + k, w, rgb(0xBFEFF0));
    }
}

/// The lit globe, `turn` of 32.
fn globe(c: &mut Canvas, turn: i32) {
    let (gx, gy) = GLOBE;
    let r = RADIUS as f32;
    let sea = rgb(0x3D86C6);
    let land = rgb(0x8CC46A);
    for y in -RADIUS..=RADIUS {
        for x in -RADIUS..=RADIUS {
            let (fx, fy) = (x as f32 / r, y as f32 / r);
            let d2 = fx * fx + fy * fy;
            if d2 > 1.03 {
                continue;
            }
            let lat = fy.clamp(-1.0, 1.0).asin();
            let across = (fx / lat.cos().max(0.05)).clamp(-1.0, 1.0).asin();
            let row = ((lat + FRAC_PI_2) / PI * 13.0) as i32;
            let col = (across / PI * 15.5 - turn as f32 / 32.0 * 31.0 + 31.0).floor() as i32;
            let ice = !(-0.86..0.86).contains(&fy);
            let base = if ice {
                rgb(0xE8F0EC)
            } else if is_land(row, col) {
                land
            } else {
                sea
            };
            // Lit from the upper left, in three steps.
            let light = fx * 0.6 + fy * 0.7;
            let color = if light < -0.45 {
                tint(base, 90)
            } else if light > 0.62 {
                shade(base, 110)
            } else if light > 0.28 {
                shade(base, 50)
            } else {
                base
            };
            c.set(gx + x, gy + y, color);
        }
    }
    c.rect(gx - 8, gy - 8, 3, 2, rgb(0xE8F6F0));
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    let here = |i| {
        stage
            .actors
            .iter()
            .any(|a| a.place == Place::Browse && a.act == Act::Work && a.index % 3 == i)
    };
    let busy = [here(0), here(1), here(2)];
    if busy.iter().any(|b| *b) {
        globe(c, 5 + (time * 5.0) as i32 % 32);
        packets(c, time);
        chart(c, SMALL[1].inset(2), (time * 2.0) as i32);
    }
    if busy[2] {
        screen(c, Rect::new(352, F - 22, 7, 6), (time * 3.0) as i32);
    }
    // One node always blinks.
    let i = MAP.inset(2);
    let k = (time * 0.8) as usize % NODES.len();
    let (x, y) = NODES[k];
    c.rect(i.x + x, i.y + y, 2, 2, BULB);
    c.soft_frame(Rect::new(i.x + x - 2, i.y + y - 2, 6, 6), CYAN);
}

/// Messages that fly between the nodes of the map.
fn packets(c: &mut Canvas, time: f32) {
    let i = MAP.inset(2);
    for (n, (a, b)) in [(0, 3), (3, 5), (4, 6), (1, 4)].into_iter().enumerate() {
        let (ax, ay) = NODES[a];
        let (bx, by) = NODES[b];
        let step = (time * 9.0) as i32 + 7 * n as i32;
        for k in 0..12 {
            let t = k as f32 / 12.0;
            let x = ax as f32 + (bx - ax) as f32 * t;
            let lift = (t * PI).sin() * 7.0;
            let y = ay as f32 + (by - ay) as f32 * t - lift;
            let near = (step - k).rem_euclid(14);
            let color: Color = match near {
                0 => BULB,
                1 => CYAN,
                _ => rgb(0x2B6C7C),
            };
            let at = (i.x + 1 + x as i32, i.y + 1 + (y as i32).max(0));
            c.set(at.0, at.1, color);
        }
    }
}

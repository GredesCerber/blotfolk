//! Ground floor right: racks and terminals, and the trap where bugs come out.

use guild_core::layout::{FLOORS, MONSTER_X, Place, spots};
use guild_core::stage::{Act, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade, tint};

use crate::colors::*;
use crate::light::{Lamp, Mood};
use crate::props::*;
use crate::shell::{self, PARTITION, WALL_RIGHT};

use super::halo;

const F: i32 = FLOORS[0];
const TOP: i32 = shell::ceiling(F);
const X0: i32 = WALL_RIGHT + PARTITION;
const X1: i32 = 472;

pub const MOODS: [Mood; 1] = [Mood {
    area: Rect::new(WALL_RIGHT, TOP, X1 + 1 - WALL_RIGHT, 90),
    ambient: shell::DARK,
    lamps: &[
        Lamp::cone((322, 212), (16, 40, 76), LIGHT_CYAN, 50),
        Lamp::cone((374, 212), (16, 40, 76), LIGHT_CYAN, 50),
        Lamp::cone((418, 220), (8, 30, 68), LIGHT_WARM, 90),
        Lamp::oval(450, 268, 30, 40, LIGHT_WARM, 45),
        Lamp::oval(335, 288, 70, 14, LIGHT_CYAN, 40),
    ],
}];

const RACK_W: i32 = 21;
const RACK_TOP: i32 = F - 70;
const TRAP: Rect = Rect::new(MONSTER_X - 19, F - 46, 40, 42);
const SIGN: Rect = Rect::new(394, 224, 29, 16);
const ALARM: (i32, i32) = (MONSTER_X, F - 66);

fn rack_x(i: usize) -> i32 {
    spots(Place::Run)[i].x - 10
}

fn terminal(i: usize) -> Rect {
    Rect::new(spots(Place::Run)[i].x + 9, F - 21, 8, 7)
}

pub fn wall(c: &mut Canvas) {
    let w = X1 - X0;
    c.rect(X0, TOP, w, 82, SERVER_SLATE);
    // Concrete blocks.
    for (row, y) in (TOP..F - 8).step_by(13).enumerate() {
        c.hline(X0, y, w, shade(SERVER_SLATE, 50));
        c.hline(X0, y + 1, w, tint(SERVER_SLATE, 18));
        for x in (X0 + (row as i32 % 2) * 13..X1).step_by(26) {
            c.vline(x, y, 13, shade(SERVER_SLATE, 50));
        }
    }
    c.rect(X0, TOP, w, 3, IRON);
    skirting(c, X0, X1, F, IRON);
    // Steel floor.
    let w = X1 - WALL_RIGHT;
    c.rect(WALL_RIGHT, F - 4, w, 8, shade(STEEL, 50));
    c.hline(WALL_RIGHT, F - 4, w, shade(STEEL, 130));
    for x in (X0..392).step_by(8) {
        c.rect(x + 2, F - 2, 3, 1, tint(STEEL, 20));
        c.rect(x + 6, F + 1, 3, 1, tint(STEEL, 20));
        if (x - X0) % 40 == 0 {
            c.vline(x, F - 3, 6, shade(STEEL, 100));
        }
    }
    // Hazard stripes in front of the trap.
    for x in 392..X1 {
        for y in F - 3..F + 3 {
            let yellow = (x + y).rem_euclid(12) < 6;
            c.set(x, y, if yellow { HAZARD } else { HAZARD_DARK });
        }
    }
    c.hline(WALL_RIGHT, F + 3, w, tint(STEEL, 50));
}

pub fn things(c: &mut Canvas) {
    pipes(c);
    for i in 0..4 {
        rack(c, rack_x(i), i as i32);
        pedestal(c, i);
    }
    repairs(c);
    washing(c);
    trap(c);
    extinguisher(c, 393);
    sign(c);
    pendant(c, 418, TOP, 220, 7, STEEL);
}

fn pipes(c: &mut Canvas) {
    // Cable tray and bundles that go down into the racks.
    c.rect(X0, TOP + 5, 112, 4, edge(STEEL));
    c.rect(X0, TOP + 5, 112, 3, STEEL);
    for x in (X0 + 2..X0 + 112).step_by(5) {
        c.rect(x, TOP + 6, 3, 1, shade(STEEL, 90));
    }
    let bundle = [rgb(0xC8704A), rgb(0x4E8CB0), rgb(0x8AA05A)];
    for i in 0..4 {
        let x = rack_x(i) + 5;
        for (k, color) in bundle.into_iter().enumerate() {
            let k = k as i32;
            c.vline(x + 3 * k, TOP + 9, RACK_TOP - TOP - 8 + (k + 1) % 2, color);
            c.vline(x + 3 * k + 1, TOP + 9, RACK_TOP - TOP - 8, shade(color, 90));
        }
    }
    // A thick pipe to the trap.
    let pipe = rgb(0x8C6A6E);
    c.rect(400, TOP + 5, 72, 5, edge(pipe));
    c.rect(400, TOP + 5, 72, 4, pipe);
    c.hline(400, TOP + 6, 72, tint(pipe, 90));
    for x in [404, 436, 464] {
        c.rect(x, TOP + 4, 4, 7, edge(pipe));
        c.rect(x + 1, TOP + 4, 2, 6, tint(pipe, 30));
    }
}

fn rack(c: &mut Canvas, x: i32, i: i32) {
    let color = rgb(0x555E80);
    let r = Rect::new(x, RACK_TOP, RACK_W, F - 3 - RACK_TOP);
    ground(c, x, RACK_W, F - 3);
    block(c, r, color);
    let dark = shade(color, 130);
    c.rect(x + 2, r.y + 3, RACK_W - 4, 44, dark);
    for k in 0..7 {
        let y = r.y + 4 + 6 * k;
        let unit = tint(shade(color, 60), if (k + i) % 3 == 0 { 20 } else { 0 });
        c.rect(x + 3, y, RACK_W - 6, 5, unit);
        c.hline(x + 3, y, RACK_W - 6, tint(unit, 36));
        if (k + i) % 4 == 1 {
            // A blank plate with vents.
            for vx in (x + 5..x + RACK_W - 5).step_by(2) {
                c.vline(vx, y + 1, 3, shade(unit, 90));
            }
        } else {
            c.rect(x + 11, y + 2, 5, 1, shade(unit, 120));
        }
    }
    // Calm lower doors: heads stand in front of them.
    for k in 0..2 {
        let p = Rect::new(x + 2 + 9 * k, r.y + 49, 8, 16);
        c.fill(p, shade(color, 30));
        c.hline(p.x, p.y, p.w, shade(color, 100));
        c.hline(p.x, p.bottom() - 1, p.w, tint(color, 24));
    }
}

/// Where the lights of a rack are: (x, y), and which of them blink.
fn lights(i: i32) -> impl Iterator<Item = (i32, i32, i32)> {
    let x = rack_x(i as usize);
    (0..7)
        .filter(move |k| (k + i) % 4 != 1)
        .flat_map(move |k| (0..3).map(move |n| (x + 4 + 2 * n, RACK_TOP + 6 + 6 * k, k * 3 + n)))
}

fn light_color(i: i32, n: i32, step: i32) -> Color {
    match noise(n, i, step as u32 + 90) % 8 {
        0 => LED_OFF,
        1 => LED_AMBER,
        2 => CYAN,
        _ => LED_GREEN,
    }
}

/// Repairs of the last week: a plaster and a note "do not touch".
fn repairs(c: &mut Canvas) {
    let skin = rgb(0xFFDDB8);
    let (x, y) = (rack_x(2) + 4, RACK_TOP + 54);
    for k in 0..9 {
        c.rect(x + k, y + k / 2 - 1, 1, 5, edge(skin));
    }
    for k in 1..8 {
        c.rect(x + k, y + k / 2, 1, 3, skin);
        if k > 2 && k < 6 {
            c.set(x + k, y + k / 2 + 1, shade(skin, 90));
        }
    }
    let (x, y) = (rack_x(1) + 12, RACK_TOP + 51);
    c.rect(x, y, 6, 7, NOTES[0]);
    c.hline(x, y, 6, shade(NOTES[0], 50));
    c.vline(x + 2, y + 2, 2, RED);
    c.set(x + 2, y + 5, RED);
}

fn pedestal(c: &mut Canvas, i: usize) {
    let s = terminal(i);
    let floor = F - 1;
    let color = STEEL;
    ground(c, s.x, s.w, floor);
    c.rect(s.x + 2, s.bottom(), 4, floor - s.bottom(), edge(color));
    c.rect(s.x + 3, s.bottom(), 2, floor - s.bottom(), shade(color, 40));
    c.rect(s.x - 1, floor - 2, 10, 2, edge(color));
    block(c, Rect::new(s.x - 2, s.y - 2, s.w + 4, s.h + 4), IRON);
    c.fill(s, SCREEN_OFF);
    // Keys.
    c.rect(s.x - 3, s.bottom() + 2, s.w + 4, 3, edge(color));
    c.rect(s.x - 2, s.bottom() + 2, s.w + 2, 1, tint(color, 60));
}

/// The warmest place in the house: somebody dries socks here.
fn washing(c: &mut Canvas) {
    let y = TOP + 14;
    c.line(384, y - 2, 396, y, rgb(0x3A3048));
    c.line(396, y, 410, y - 2, rgb(0x3A3048));
    for (x, color) in [
        (387, rgb(0xD8706A)),
        (393, rgb(0xD8706A)),
        (401, rgb(0x8FB8D8)),
    ] {
        c.rect(x, y, 4, 7, edge(color));
        c.rect(x + 1, y, 2, 6, color);
        c.rect(x + 1, y + 1, 2, 1, PAPER);
        c.rect(x + 2, y + 5, 4, 3, edge(color));
        c.rect(x + 2, y + 5, 3, 2, color);
    }
}

fn trap(c: &mut Canvas) {
    let r = TRAP;
    // Striped frame.
    c.rect(r.x - 5, r.y - 5, r.w + 10, r.h + 5, edge(HAZARD_DARK));
    for y in r.y - 4..r.bottom() {
        for x in r.x - 4..r.right() + 4 {
            if !r.contains(x, y) && x < X1 {
                let yellow = (x + y).rem_euclid(10) < 5;
                c.set(x, y, if yellow { HAZARD } else { HAZARD_DARK });
            }
        }
    }
    // Roller shutter.
    c.fill(r, edge(STEEL));
    for y in (r.y + 1..r.bottom()).step_by(4) {
        c.rect(r.x + 1, y, r.w - 2, 3, shade(STEEL, 30));
        c.hline(r.x + 1, y, r.w - 2, tint(STEEL, 20));
    }
    c.rect(r.x + 14, r.bottom() - 6, 12, 3, HAZARD_DARK);
    // Sign: a bug in a triangle.
    let (x, y) = (MONSTER_X, F - 56);
    for k in 0..11 {
        c.rect(x - 1 - k * 2 / 3, y - 8 + k, 3 + k * 4 / 3, 1, HAZARD_DARK);
    }
    // Alarm lamp.
    c.rect(ALARM.0 - 4, ALARM.1 + 4, 9, 3, edge(IRON));
    c.rect(ALARM.0 - 3, ALARM.1 + 4, 7, 2, IRON);
    c.soft_rect(Rect::new(ALARM.0 - 3, ALARM.1 - 2, 7, 6), rgb(0x5A2A38));
}

fn extinguisher(c: &mut Canvas, x: i32) {
    let y = F - 34;
    c.soft_rect(Rect::new(x, y, 7, 16), edge(RED));
    c.rect(x + 1, y + 2, 5, 13, RED);
    c.vline(x + 1, y + 2, 13, tint(RED, 90));
    c.rect(x + 2, y + 6, 3, 4, PAPER);
    c.rect(x + 2, y - 3, 3, 4, edge(IRON));
    c.rect(x + 4, y - 3, 4, 1, IRON);
}

/// The board beside the trap: "no bugs" with a tick, or a red bug with an "!".
fn sign(c: &mut Canvas) {
    block(c, SIGN, IRON);
}

fn bug_board(c: &mut Canvas, alarm: bool) {
    let r = SIGN.inset(2);
    let bug = [
        ".c..c..c.",
        "..ccccc..",
        "c.ccscc.c",
        ".cccsccc.",
        "..ccscc..",
        "ccccscccc",
        "..ccscc..",
        ".c.ccc.c.",
    ];
    let (paper, body, seam) = if alarm {
        (rgb(0x3E1226), LED_RED, rgb(0x3E1226))
    } else {
        (PAPER, rgb(0x7A6A80), rgb(0xB8A8B0))
    };
    c.fill(r, paper);
    let (x, y) = (r.x + 3, r.y + 2);
    c.sprite(&bug, &[('c', body), ('s', seam)], x, y, false);
    if alarm {
        c.rect(r.x + 18, r.y + 2, 3, 5, BULB);
        c.rect(r.x + 18, r.y + 9, 3, 2, BULB);
        return;
    }
    // Crossed out, and a tick.
    for k in 0..12 {
        c.rect(x - 2 + k, y - 2 + k, 3, 1, paper);
    }
    for k in 0..12 {
        c.rect(x - 1 + k, y - 2 + k, 2, 1, rgb(0xD23A3E));
    }
    let tick = [
        ".......gg",
        "......ggg",
        "gg...ggg.",
        "ggg.ggg..",
        ".ggggg...",
        "..ggg....",
    ];
    c.sprite(&tick, &[('g', rgb(0x2E9A50))], r.x + 14, r.y + 3, false);
}

pub fn shine(c: &mut Canvas) {
    for i in 0..4 {
        for (x, y, n) in lights(i) {
            c.set(x, y, light_color(i, n, 0));
        }
        let s = terminal(i as usize);
        c.fill(s, SCREEN_OFF);
        c.set(s.x + 1, s.y + 5, mix(SCREEN_OFF, TERMINAL, 130));
        // Strip light above the racks.
        let x = rack_x(i as usize);
        c.hline(x + 3, RACK_TOP + 1, RACK_W - 6, rgb(0x9FE6F4));
    }
    bulb(c, 418, 221, 7);
    let (x, y) = (MONSTER_X, F - 56);
    for k in 0..9 {
        c.rect(x - k * 2 / 3, y - 6 + k, 1 + k * 4 / 3, 1, HAZARD);
    }
    c.vline(x, y - 3, 3, HAZARD_DARK);
    c.set(x, y + 1, HAZARD_DARK);
    bug_board(c, false);
}

pub fn live(c: &mut Canvas, stage: &Stage, time: f32) {
    // One rack at a time changes its lights.
    let step = (time * 4.0) as i32;
    for i in 0..4 {
        let own = (step + 3 - i) / 4;
        for (x, y, n) in lights(i).filter(|l| l.2 % 2 == 0) {
            c.set(x, y, light_color(i, n, own));
        }
    }
    for a in &stage.actors {
        if a.place == Place::Run && a.act == Act::Work && a.index < 4 {
            let s = terminal(a.index);
            log(c, s, a.index as i32, (time * 4.0) as i32);
            c.glow(s.x + 4, s.y + 3, 11, rgb(0x14402C), 120);
        }
    }
    if let Some(m) = &stage.monster {
        if m.beaten.is_none() {
            bug_board(c, true);
        }
        lair(c, m.beaten.is_some(), time);
    }
}

fn log(c: &mut Canvas, r: Rect, seed: i32, step: i32) {
    c.fill(r, rgb(0x12241F));
    for k in 0..3 {
        let n = noise(step / 3 + k, seed, 23) as i32;
        let len = 2 + n % (r.w - 3);
        let color = if n % 7 == 0 { LED_AMBER } else { TERMINAL };
        let len = if k == 2 {
            len.min(1 + 3 * (step % 3))
        } else {
            len
        };
        c.hline(r.x + 1, r.y + 1 + 2 * k, len, color);
    }
}

/// The shutter is torn open, it glows red inside and the alarm turns.
fn lair(c: &mut Canvas, over: bool, time: f32) {
    let r = TRAP;
    let deep = rgb(0x12303E);
    // A ragged hole with a cold light far inside.
    for y in 0..r.h - 3 {
        let n = noise(y / 3, 0, 51) as i32 % 4;
        let from = (12 - y).max(0) / 2 + 2 + n;
        let to = (10 - y).max(0) / 2 + 2 + (n * 3) % 4;
        let w = r.w - from - to;
        c.rect(r.x + from - 1, r.y + 3 + y, w + 2, 1, tint(STEEL, 60));
        c.rect(r.x + from, r.y + 3 + y, w, 1, deep);
        for (ring, color) in [
            (21, rgb(0x1C4E56)),
            (18, rgb(0x2A7470)),
            (14, rgb(0x3E9A86)),
        ] {
            let d = 1.0 - ((y - 18) as f32 / (ring as f32 + 2.0)).powi(2);
            if d > 0.0 {
                let half = (d.sqrt() * ring as f32) as i32;
                c.rect(MONSTER_X - half, r.y + 3 + y, 2 * half + 1, 1, color);
            }
        }
    }
    // Scraps of code fall out of it.
    let step = (time * 4.0) as i32;
    for k in 0..7 {
        let n = noise(k, 0, 53) as i32;
        let y = (n + step * (1 + k % 2)) % 34;
        c.rect(r.x + 7 + (k * 11) % 27, r.y + 4 + y, 1 + n % 3, 1, TERMINAL);
    }
    let on = !over && (time * 3.0) as i32 % 2 == 0;
    let (x, y) = ALARM;
    let lamp = if on { rgb(0xFF6A5A) } else { rgb(0x9A3038) };
    c.soft_rect(Rect::new(x - 3, y - 2, 7, 6), lamp);
    if on {
        c.rect(x - 1, y - 1, 2, 3, BULB);
        let room = Rect::new(X0, TOP + 3, X1 - X0, 80);
        halo(c, room, (x, y + 1), 30, rgb(0x7A1818), 150);
        c.glow(x, y + 1, 12, rgb(0x5A1018), 120);
    }
}

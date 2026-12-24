//! Bubbles over the heads: the real current action, at once, whatever the legs do.

use guild_core::event::{Action, Outcome};
use guild_core::stage::{Act, Actor, ActorId};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, rgb};

use crate::palette::{BAD, OUTLINE, WARN, WHITE};

const PAPER: Color = rgb(0xFFF9EA);
const EDGE: Color = rgb(0x4A3F5C);

const COLORS: [(char, Color); 10] = [
    ('k', OUTLINE),
    ('w', WHITE),
    ('b', rgb(0x3F7BD9)),
    ('c', rgb(0x8EC5F0)),
    ('g', rgb(0x3FA65A)),
    ('y', rgb(0xE7B52C)),
    ('r', rgb(0xD8413F)),
    ('n', rgb(0x9A6A3C)),
    ('s', rgb(0x8C87A0)),
    ('p', rgb(0xF0C8A0)),
];

/// The 9x7 icon of an action. Thinking is drawn as moving dots instead.
pub fn icon(action: Action) -> [&'static str; 7] {
    match action {
        Action::Thinking => [
            ".........",
            ".........",
            ".........",
            ".kk.kk.kk",
            ".kk.kk.kk",
            ".........",
            ".........",
        ],
        Action::Reading => [
            ".bbb.bbb.",
            "bwwwbwwwb",
            "bwssbsswb",
            "bwwwbwwwb",
            "bwssbsswb",
            "bbbwbwbbb",
            "...bbb...",
        ],
        Action::Searching => [
            "..kkk....",
            ".kcwck...",
            ".kwcck...",
            ".kccck...",
            "..kkknn..",
            ".....nnn.",
            "......nn.",
        ],
        Action::Browsing => [
            "..bbbbb..",
            ".bcgcccb.",
            "bcggccgcb",
            "bggccgggb",
            "bcgcccggb",
            ".bccgccb.",
            "..bbbbb..",
        ],
        Action::Writing => [
            "......rr.",
            ".....yyrr",
            "....yyyy.",
            "...yyyy..",
            "..pyyy...",
            "..kpy....",
            ".kkkkkkk.",
        ],
        Action::Running => [
            "kkkkkkkkk",
            "kgkkkkkkk",
            "kkgkkkkkk",
            "kkkgkkkkk",
            "kkgkkkkkk",
            "kgkkgggkk",
            "kkkkkkkkk",
        ],
        Action::Delegating => [
            ".nrrrr...",
            ".nrrrrrr.",
            ".nrrrrr..",
            ".nrrrrrr.",
            ".n..rrr..",
            ".n.......",
            "nnn......",
        ],
        Action::Waiting => [
            ".kkkkkkk.",
            "..kyyyk..",
            "...kyk...",
            "....k....",
            "...k.k...",
            "..k.y.k..",
            ".kkkkkkk.",
        ],
        Action::Reporting => [
            "........g",
            ".......gg",
            "g.....gg.",
            "gg...gg..",
            ".gg.gg...",
            "..ggg....",
            "...g.....",
        ],
    }
}

/// Draws the icon alone, for panels.
pub fn draw_icon(c: &mut Canvas, action: Action, x: i32, y: i32) {
    c.sprite(&icon(action), &COLORS, x, y, false);
}

const LETTER: [&str; 7] = [
    "ggggggggg",
    "gwgwwwgwg",
    "gwwgwgwwg",
    "gwwwgwwwg",
    "gwwwwwwwg",
    "gwwwwwwwg",
    "ggggggggg",
];

/// Draws the letter alone, for panels.
pub fn draw_letter(c: &mut Canvas, x: i32, y: i32) {
    c.sprite(&LETTER, &COLORS, x, y, false);
}

/// The letter over a chat that has answered; `(x, y)` is the point just above its head.
pub fn letter(c: &mut Canvas, x: i32, y: i32) {
    sign(c, x, y, PAPER, &LETTER);
}

fn bubble(c: &mut Canvas, x: i32, y: i32, paper: Color) -> Rect {
    let r = Rect::new(x - 7, y - 14, 15, 11);
    c.soft_rect(Rect::new(r.x + 1, r.y + 1, r.w, r.h), alpha(OUTLINE, 70));
    c.soft_rect(r, EDGE);
    c.soft_rect(r.inset(1), paper);
    c.rect(x - 1, y - 4, 3, 1, paper);
    c.set(x - 2, y - 3, EDGE);
    c.rect(x - 1, y - 3, 2, 1, paper);
    c.set(x + 1, y - 3, EDGE);
    c.set(x - 1, y - 2, EDGE);
    c.set(x, y - 2, EDGE);
    r
}

fn sign(c: &mut Canvas, x: i32, y: i32, paper: Color, rows: &[&str]) {
    let r = bubble(c, x, y, paper);
    let w = rows.first().map_or(0, |r| r.len()) as i32;
    c.sprite(rows, &COLORS, r.x + (r.w - w) / 2, r.y + 2, false);
}

/// The actor has something to say.
pub fn is_shown(actor: &Actor) -> bool {
    let resting_lead =
        matches!(actor.id, ActorId::Lead(_)) && actor.action == Action::Waiting && !actor.asking;
    match actor.act {
        Act::HandOver(_) | Act::Poof(_) => false,
        Act::Grief(..) => true,
        _ => !(actor.outcome().is_some() || actor.parcel || resting_lead),
    }
}

/// The bubble of an actor; `(x, y)` is the point just above its head.
pub fn draw(c: &mut Canvas, actor: &Actor, x: i32, y: i32, time: f32) {
    if actor.asking {
        let hop = ((time * 4.0) as i32 % 2) * 2;
        sign(
            c,
            x,
            y - hop,
            WARN,
            &["kk", "kk", "kk", "kk", "..", "kk", "kk"],
        );
        return;
    }
    match actor.act {
        Act::HandOver(_) | Act::Poof(_) => {}
        Act::Grief(Outcome::Limit, _) => {
            // Asleep: three letters drift up.
            for i in 0..3 {
                let t = (time * 0.5 + i as f32 / 3.0).fract();
                let (dx, dy) = ((t * 9.0) as i32, (t * 16.0) as i32);
                if t < 0.9 {
                    let art = ["www", "..w", ".w.", "www"];
                    let small = ["ww", ".w", "ww"];
                    if i == 0 {
                        c.sprite(&art, &COLORS, x + 4 + dx, y + 4 - dy, false);
                    } else {
                        c.sprite(&small, &COLORS, x + 4 + dx, y + 4 - dy, false);
                    }
                }
            }
        }
        Act::Grief(..) => sign(
            c,
            x,
            y,
            BAD,
            &[
                "ww...ww", ".ww.ww.", "..www..", "..www..", ".ww.ww.", "ww...ww",
            ],
        ),
        _ if actor.outcome().is_some() || actor.parcel => {}
        _ if matches!(actor.id, ActorId::Lead(_)) && actor.action == Action::Waiting => {}
        _ if actor.action == Action::Thinking => {
            let r = bubble(c, x, y, PAPER);
            let step = (time * 3.0) as i32 % 4;
            for i in 0..3 {
                let color = if i < step { OUTLINE } else { rgb(0xC9C0B4) };
                c.rect(r.x + 3 + 4 * i, r.y + 4, 2, 2, color);
            }
        }
        _ => sign(c, x, y, PAPER, &icon(actor.action)),
    }
}

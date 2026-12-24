//! The legend: what the program shows, what the bubbles, marks and signs mean.

use guild_core::event::{Action, Outcome, Role};
use guild_core::stage::Figure;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::creature::portrait;
use guild_kit::emote::{draw_icon, draw_letter};
use guild_kit::palette::{WARN, banner_color};

use super::history::mark;
use super::{Command, Ui};
use crate::app::App;
use crate::text::{labels, wrap};

const WIDTH: i32 = 452;
const HEIGHT: i32 = 294;

pub fn draw(ui: &mut Ui, app: &App, scene: Rect) {
    let r = Rect::new(
        scene.x + (scene.w - WIDTH) / 2,
        scene.y + (scene.h - HEIGHT) / 2,
        WIDTH,
        HEIGHT,
    );
    ui.sheet(r);
    let ink = ui.ink;
    let world = app.theme();
    let words = world.words(app.lang);
    let label = labels(app.lang);
    ui.c.text(r.x + 9, r.y + 7, label.help, ink.accent);
    let close = Rect::new(r.right() - 21, r.y + 5, 16, 14);
    ui.button(close, "✗", false, Command::Help);

    let half = (r.w - 18) / 2;
    let (left, right) = (r.x + 9, r.x + 9 + half);
    // The world's own word, and the plain one when it says something else.
    let both = |ui: &mut Ui, x: i32, y: i32, word: &'static str, plain: &'static str| {
        let end = ui.c.text(x + 20, y, word, ink.text);
        if !says_the_same(word, plain) {
            let room = x + half - end - 6;
            let plain = font::fit(&format!("({plain})"), room);
            ui.c.text(end + 4, y, &plain, ink.dim);
        }
    };

    let mut y = r.y + 21;
    let crown = world.outfit(Figure::Lead);
    portrait(ui.c, &crown, left - 2, y + 1, banner_color(0));
    let scout = world.outfit(Figure::Worker(Role::Scout));
    portrait(ui.c, &scout, left + 18, y + 1, banner_color(1));
    for line in wrap(label.about, r.w - 18 - 42, 3) {
        ui.c.text(left + 42, y, &line, ink.text);
        y += 11;
    }
    y += 5;

    ui.heading(left, y, label.bubbles);
    y += 13;
    for (i, action) in Action::ALL.iter().enumerate() {
        let i = i as i32;
        let x = if i % 2 == 0 { left } else { right };
        let top = y + 13 * (i / 2);
        ui.c.soft_rect(Rect::new(x, top, 15, 11), ink.text);
        draw_icon(ui.c, *action, x + 3, top + 2);
        let plain = label.actions[action.index()];
        both(ui, x, top, words.action(*action), plain);
    }
    y += 13 * 5;

    // Two signs that ask for the person.
    let sign = Rect::new(left, y, 15, 11);
    ui.c.soft_rect(sign, WARN);
    ui.c.rect(sign.x + 7, sign.y + 2, 2, 4, ink.border);
    ui.c.rect(sign.x + 7, sign.y + 7, 2, 2, ink.border);
    ui.c.text(left + 20, y, label.hand_is, ink.text);
    y += 13;
    ui.c.soft_rect(Rect::new(left, y, 15, 11), ink.text);
    draw_letter(ui.c, left + 3, y + 2);
    ui.c.text(left + 20, y, label.letter_is, ink.text);
    y += 16;

    ui.heading(left, y, label.marks);
    y += 13;
    let outcomes = [
        None,
        Some(Outcome::Done),
        Some(Outcome::Failed),
        Some(Outcome::Limit),
        Some(Outcome::Stopped),
        Some(Outcome::Vanished),
    ];
    for (i, outcome) in outcomes.into_iter().enumerate() {
        let x = if i % 2 == 0 { left } else { right };
        let top = y + 12 * (i as i32 / 2);
        let (sign, good) = mark(outcome);
        let color = match good {
            None => ink.warn,
            Some(true) => ink.good,
            Some(false) => ink.bad,
        };
        ui.c.text(x + 4, top, sign, color);
        match outcome {
            None => drop(ui.c.text(x + 20, top, label.is_working, ink.text)),
            Some(Outcome::Done) => drop(ui.c.text(x + 20, top, words.done, ink.text)),
            Some(o) => both(ui, x, top, words.outcome(o), label.outcomes[i - 1]),
        }
    }
    y += 12 * 3 + 5;

    ui.c.rect(left + 4, y + 2, 6, 8, banner_color(1));
    ui.c.text(left + 20, y, label.flag_is, ink.text);
    y += 14;
    for text in [label.fight_is, label.level_is] {
        for line in wrap(text, r.w - 18, 2) {
            ui.c.text(left, y, &line, ink.dim);
            y += 11;
        }
    }
    y += 3;
    for line in [label.keys_1, label.keys_2] {
        ui.c.text(left, y, line, ink.accent);
        y += 11;
    }
    debug_assert!(y <= r.bottom() - 2, "the legend is higher than its sheet");
}

/// Two texts share a word, whatever its ending.
fn says_the_same(one: &str, other: &str) -> bool {
    let stems = |text: &str| -> Vec<String> {
        let words = text.split(' ').map(str::to_lowercase);
        let stem = |w: String| w.chars().take(5).collect::<String>();
        words.map(stem).filter(|s| s.chars().count() > 3).collect()
    };
    let known = stems(one);
    stems(other).iter().any(|s| known.contains(s))
}

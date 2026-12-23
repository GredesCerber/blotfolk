//! The legend: what the bubbles, marks, crowns and colours mean.

use guild_core::event::{Action, Outcome, Role};
use guild_core::stage::Figure;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::creature::portrait;
use guild_kit::emote::draw_icon;
use guild_kit::palette::{WARN, banner_color};

use super::history::mark;
use super::{Command, Ui};
use crate::app::App;
use crate::text::{labels, wrap};

const WIDTH: i32 = 330;
const HEIGHT: i32 = 288;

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
    ui.c.text(r.x + 9, r.y + 7, label.help, ink.text);
    let close = Rect::new(r.right() - 21, r.y + 5, 16, 14);
    ui.button(close, "✗", false, Command::Help);

    let (left, right) = (r.x + 9, r.x + 9 + (r.w - 18) / 2);
    let mut y = r.y + 25;
    ui.heading(left, y, label.bubbles);
    y += 14;
    for (i, action) in Action::ALL.iter().enumerate() {
        let i = i as i32;
        let x = if i % 2 == 0 { left } else { right };
        let top = y + 14 * (i / 2);
        ui.c.soft_rect(Rect::new(x, top, 15, 11), ink.text);
        draw_icon(ui.c, *action, x + 3, top + 2);
        let word = words.action(*action);
        let end = ui.c.text(x + 20, top, word, ink.text);
        // A playful word gets its plain meaning next to it.
        let plain = label.actions[action.index()];
        let first = |text: &'static str| text.split(' ').next();
        if app.world != 0 && first(word) != first(plain) {
            let room = x + (r.w - 18) / 2 - end - 6;
            ui.c.text(end + 4, top, &font::fit(plain, room), ink.dim);
        }
    }
    y += 14 * 5 + 5;

    ui.heading(left, y, label.marks);
    y += 14;
    let outcomes = [
        None,
        Some(Outcome::Done),
        Some(Outcome::Failed),
        Some(Outcome::Limit),
        Some(Outcome::Stopped),
        Some(Outcome::Vanished),
    ];
    for (i, outcome) in outcomes.into_iter().enumerate() {
        let i = i as i32;
        let x = if i % 2 == 0 { left } else { right };
        let top = y + 12 * (i / 2);
        let (sign, good) = mark(outcome);
        let color = match good {
            None => ink.warn,
            Some(true) => ink.good,
            Some(false) => ink.bad,
        };
        ui.c.text(x + 4, top, sign, color);
        let text = outcome.map_or(label.is_working, |o| words.outcome(o));
        ui.c.text(x + 20, top, text, ink.text);
    }
    y += 12 * 3 + 5;

    ui.heading(left, y, label.people);
    y += 16;
    let lead = world.outfit(Figure::Lead);
    portrait(ui.c, &lead, left - 2, y - 4, banner_color(0));
    ui.c.text(left + 20, y - 3, label.lead_is, ink.text);
    let sign = Rect::new(left + 20, y + 10, 9, 9);
    ui.c.soft_rect(sign, WARN);
    ui.c.rect(sign.x + 4, sign.y + 1, 2, 4, ink.border);
    ui.c.rect(sign.x + 4, sign.y + 6, 2, 2, ink.border);
    ui.c.text(sign.right() + 5, y + 9, label.lead_asks, ink.text);
    y += 23;
    let scout = world.outfit(Figure::Worker(Role::Scout));
    portrait(ui.c, &scout, left - 2, y - 2, banner_color(1));
    ui.c.rect(left + 21, y + 4, 6, 8, banner_color(1));
    ui.c.text(left + 32, y + 3, label.flag_is, ink.text);
    y += 21;
    for text in [label.fight_is, label.level_is] {
        for line in wrap(text, r.w - 18, 2) {
            ui.c.text(left, y, &line, ink.dim);
            y += 11;
        }
    }
    ui.c.text(left, r.bottom() - 15, label.key_list, ink.accent);
}

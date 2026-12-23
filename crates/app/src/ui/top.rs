//! Top bar: the world switch, counters, buttons.

use guild_core::model::Counters;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::Lang;

use super::{Command, Ui};
use crate::app::{App, Mode};
use crate::args::Panel;
use crate::text::{labels, short, span};

pub fn draw(ui: &mut Ui, app: &App, r: Rect) {
    ui.panel(r);
    let words = app.theme().words(app.lang);
    let label = labels(app.lang);
    let y = r.y + 4;

    let mut x = r.x + 5;
    for (i, theme) in app.themes().iter().enumerate() {
        let name = theme.words(app.lang).world;
        let w = font::width(name) + 14;
        ui.button(
            Rect::new(x, y, w, 16),
            name,
            i == app.world,
            Command::World(i),
        );
        x += w + 2;
    }

    // Buttons on the right.
    let mut right = r.right() - 5 - 16;
    ui.button(
        Rect::new(right, y, 16, 16),
        "?",
        app.panel == Panel::Help,
        Command::Help,
    );
    right -= 3;
    let lang = match app.lang {
        Lang::Ru => "RU",
        Lang::En => "EN",
    };
    right -= 22;
    ui.button(Rect::new(right, y, 22, 16), lang, false, Command::Language);
    let w = font::width(label.history) + 14;
    right -= w + 3;
    ui.button(
        Rect::new(right, y, w, 16),
        label.history,
        app.panel == Panel::History,
        Command::History,
    );
    let board = match app.lang {
        Lang::Ru => "Доска",
        Lang::En => "Board",
    };
    let w = font::width(board) + 12;
    right -= w + 3;
    ui.button(
        Rect::new(right, y, w, 16),
        board,
        app.panel == Panel::Board,
        Command::Board,
    );
    right -= 6;

    let (guild, _) = app.view();
    let counters = if app.replay.is_some() {
        guild.counters(&Default::default(), 0, app.view_now())
    } else {
        guild.counters(&app.filter, app.since(), app.now)
    };
    let (badge, color) = if app.replay.is_some() {
        (label.replay, ui.ink.accent)
    } else if app.mode == Mode::Demo {
        (label.demo, ui.ink.warn)
    } else {
        (label.live, ui.ink.good)
    };
    let w = font::width(badge) + 9;
    right -= w;
    ui.c.rect(right, y + 6, 4, 4, color);
    ui.c.text(right + 7, y + 2, badge, ui.ink.dim);
    right -= 6;

    let list = numbers(&counters, app.lang);
    let names = [
        words.working,
        words.finished,
        words.losses,
        words.time,
        words.tokens,
    ];
    let colors = [
        ui.ink.warn,
        ui.ink.good,
        if counters.failed > 0 {
            ui.ink.bad
        } else {
            ui.ink.dim
        },
        ui.ink.text,
        ui.ink.text,
    ];
    // All five with even gaps between the switch and the buttons.
    let widths: Vec<i32> = names
        .iter()
        .zip(&list)
        .map(|(name, value)| font::width(name) + 5 + font::width(value))
        .collect();
    let free = right - x - widths.iter().sum::<i32>();
    let gap = (free / 6).clamp(4, 22);
    let mut pen = x + gap.max((free - 4 * gap) / 2);
    for ((name, value), (color, w)) in names.iter().zip(&list).zip(colors.iter().zip(&widths)) {
        if pen + w > right {
            break;
        }
        let end = ui.c.text(pen, y + 2, name, ui.ink.dim);
        ui.c.text(end + 4, y + 2, value, *color);
        pen += w + gap;
    }
}

fn numbers(c: &Counters, lang: Lang) -> [String; 5] {
    [
        c.working.to_string(),
        c.done.to_string(),
        c.failed.to_string(),
        span(c.time, lang),
        short(c.tokens.headline(), lang),
    ]
}

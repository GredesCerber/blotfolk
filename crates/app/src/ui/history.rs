//! Runs of the day, newest first.

use guild_core::event::Outcome;
use guild_core::model::Agent;
use guild_core::stage::ActorId;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::palette::{banner_color, role_color};

use super::{Command, Ui};
use crate::app::App;
use crate::text::{clock, hour, labels, short};

const ROW: i32 = 25;

/// Mark of an outcome and whether it is good news.
pub fn mark(outcome: Option<Outcome>) -> (&'static str, Option<bool>) {
    match outcome {
        None => ("●", None),
        Some(Outcome::Done) => ("✓", Some(true)),
        Some(Outcome::Failed) => ("✗", Some(false)),
        Some(Outcome::Limit) => ("⏱", Some(false)),
        Some(Outcome::Stopped) => ("⏹", Some(false)),
        Some(Outcome::Vanished) => ("○", Some(false)),
    }
}

pub fn draw(ui: &mut Ui, app: &App, scene: Rect) {
    let w = 236;
    let r = Rect::new(scene.right() - w - 6, scene.y + 6, w, scene.h - 12);
    ui.sheet(r);
    let words = app.theme().words(app.lang);
    ui.c.text(r.x + 8, r.y + 6, words.history, ui.ink.text);
    ui.button(
        Rect::new(r.right() - 21, r.y + 4, 16, 14),
        "✗",
        false,
        Command::History,
    );

    let since = app.since();
    let mut runs: Vec<&Agent> = app.guild.visible(&app.filter, since).collect();
    runs.sort_by_key(|a| (-a.started, a.id));
    let total = runs.len().to_string();
    ui.c.text_right(r.right() - 28, r.y + 6, &total, ui.ink.dim);

    let list = Rect::new(r.x + 4, r.y + 22, r.w - 8, r.h - 26);
    if runs.is_empty() {
        let text = labels(app.lang).nothing_today;
        ui.c.text_center(list.x + list.w / 2, list.y + 30, text, ui.ink.dim);
        return;
    }
    let height = ROW * runs.len() as i32;
    let scroll = app.history_scroll.min((height - list.h).max(0));
    ui.history_scroll = scroll;
    for (i, a) in runs.iter().enumerate() {
        let area = Rect::new(
            list.x,
            list.y + ROW * i as i32 - scroll,
            list.w - 5,
            ROW - 1,
        );
        let seen = area.intersect(&list);
        if seen.is_empty() {
            continue;
        }
        let hot = ui.hot(seen);
        let ink = ui.ink;
        ui.c.within(seen, |c| {
            let r = Rect::new(0, area.y - seen.y, area.w, area.h);
            c.soft_rect(r, if hot { ink.active } else { ink.raised });
            c.rect(r.x + 3, r.y + 3, 3, r.h - 6, role_color(a.intro.role));
            let banner = banner_color(app.guild.banner(&app.guild.project_of(a.intro.chat)));
            c.rect(r.x + 6, r.y + 3, 2, r.h - 6, banner);
            let (sign, good) = mark(a.outcome());
            let color = match good {
                None => ink.warn,
                Some(true) => ink.good,
                Some(false) => ink.bad,
            };
            c.text_right(r.right() - 4, r.y + 2, sign, color);
            c.text(
                r.x + 12,
                r.y + 2,
                &font::fit(&a.intro.task, r.w - 30),
                ink.text,
            );
            let time = hour(a.started, app.offset);
            let mut x = c.text(r.x + 12, r.y + 13, &time, ink.dim) + 6;
            // How it ended says more than who it was, when it did not end well.
            let (word, tone) = match a.outcome() {
                Some(o) if !o.is_good() => (words.outcome(o), ink.bad),
                _ => (words.role(a.intro.role), ink.dim),
            };
            x = c.text(x, r.y + 13, &font::fit(word, 92), tone);
            let end = format!(
                "{}  {}",
                clock(a.duration(app.now)),
                short(a.tokens.headline(), app.lang)
            );
            if x + font::width(&end) + 8 < r.right() {
                c.text_right(r.right() - 4, r.y + 13, &end, ink.dim);
            }
        });
        ui.hit(seen, Command::Select(ActorId::Worker(a.id)));
    }
    // Scroll mark.
    if height > list.h {
        let len = (list.h * list.h / height).max(12);
        let y = list.y + scroll * (list.h - len) / (height - list.h).max(1);
        ui.c.rect(list.right() - 3, list.y, 3, list.h, ui.ink.border);
        ui.c.rect(list.right() - 3, y, 3, len, ui.ink.shine);
    }
}

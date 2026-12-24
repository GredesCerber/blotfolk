//! Runs of the day, newest first.

use guild_core::event::Outcome;
use guild_core::model::{Agent, Filter};
use guild_core::stage::ActorId;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::palette::banner_color;

use super::{Command, Ui, chat_title};
use crate::app::{App, Only};
use crate::text::{hour, labels, lasted, short};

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
    let label = labels(app.lang);
    let only = match app.only {
        Only::All => None,
        Only::Working => Some(words.working),
        Only::Done => Some(words.finished),
        Only::Failed => Some(words.losses),
        Only::Longest => Some(words.time),
        Only::Costly => Some(words.tokens),
    };
    let of = match &app.filter {
        Filter::All => None,
        Filter::Project(name) => Some(name.to_string()),
        Filter::Chat(id) => app.guild.chats.get(id).map(|c| chat_title(c, app.lang)),
    };
    // What is shown: everything, or only one kind of runs, or of one project.
    let mut title = only.unwrap_or(words.history).to_string();
    if let Some(of) = of {
        title = format!("{title}: {of}");
    }
    let mut room = r.w - 60;
    if only.is_some() {
        let w = font::width(label.all) + 12;
        room -= w + 4;
        let all = Rect::new(r.right() - 48 - w, r.y + 4, w, 14);
        ui.button(all, label.all, false, Command::Show(Only::All));
    }
    ui.c.text(r.x + 8, r.y + 6, &font::fit(&title, room), ui.ink.text);
    ui.button(
        Rect::new(r.right() - 21, r.y + 4, 16, 14),
        "✗",
        false,
        Command::History,
    );

    let since = app.since();
    let kind = |a: &&Agent| match app.only {
        Only::All | Only::Longest | Only::Costly => true,
        Only::Working => a.is_working(),
        Only::Done => a.outcome().is_some_and(Outcome::is_good),
        Only::Failed => a.outcome().is_some_and(|o| !o.is_good()),
    };
    let mut runs: Vec<&Agent> = app.guild.visible(&app.filter, since).filter(kind).collect();
    runs.sort_by_key(|a| {
        let first = match app.only {
            Only::Longest => a.duration(app.now),
            Only::Costly => i64::try_from(a.tokens.headline()).unwrap_or(i64::MAX),
            _ => a.started,
        };
        (std::cmp::Reverse(first), a.id)
    });
    let total = runs.len().to_string();
    ui.c.text_right(r.right() - 28, r.y + 6, &total, ui.ink.dim);

    let list = Rect::new(r.x + 4, r.y + 22, r.w - 8, r.h - 26);
    if runs.is_empty() {
        ui.c.text_center(
            list.x + list.w / 2,
            list.y + 30,
            label.nothing_today,
            ui.ink.dim,
        );
        return;
    }
    let height = ROW * runs.len() as i32;
    let scroll = app.history_scroll.min((height - list.h).max(0));
    ui.scroll.history = scroll;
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
            let banner = banner_color(app.guild.banner(&app.guild.project_of(a.intro.chat)));
            c.rect(r.x + 4, r.y + 3, 3, r.h - 6, banner);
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
            x = c.text(x, r.y + 13, words.role(a.intro.role), ink.dim);
            let took = lasted(a.duration(app.now), app.lang);
            let tokens = short(a.tokens.headline(), app.lang);
            // Where it matters most who spent it, the project is named; the mark tells the rest.
            let by_size = matches!(app.only, Only::Longest | Only::Costly);
            if by_size {
                let project = app.guild.project_of(a.intro.chat);
                x = c.text(x + 6, r.y + 13, &font::fit(&project, 70), ink.dim);
            }
            let end = match a.outcome() {
                Some(o) if !o.is_good() && !by_size => {
                    let word = font::fit(words.outcome(o), r.right() - x - 14);
                    x = c.text(x + 6, r.y + 13, &word, ink.bad);
                    took
                }
                _ => format!("{took}  {tokens}"),
            };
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

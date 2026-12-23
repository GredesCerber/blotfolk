//! Left column: projects as floors or lands, with their chats.

use guild_core::event::{ChatState, Millis};
use guild_core::model::{Agent, Filter, ProjectRow};
use guild_core::stage::ActorId;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::palette::banner_color;

use super::history::mark;
use super::{Command, Ui, chat_title};
use crate::app::App;
use crate::text::{labels, wrap};

const ROW: i32 = 15;
const CHAT_ROW: i32 = 13;
const NEWS_ROW: i32 = 12;
const WAITING_ROW: i32 = 25;
const MAX_WAITING: usize = 3;
const MAX_NEWS: i32 = 40;

pub fn draw(ui: &mut Ui, app: &App, r: Rect) {
    ui.panel(r);
    ui.hit(r, Command::Nothing);
    let words = app.theme().words(app.lang);
    let r = waiting(ui, app, r);
    ui.heading(r.x + 7, r.y + 4, words.projects);
    let projects = app.guild.projects(app.since());
    let open = app.open_project();
    let working: u32 = projects.iter().map(|p| p.working).sum();

    let height: i32 = ROW
        + projects
            .iter()
            .map(|p| {
                let is_open = open.as_ref() == Some(&p.name);
                ROW + if is_open {
                    CHAT_ROW * p.chats.len() as i32
                } else {
                    0
                }
            })
            .sum::<i32>();
    let note = if app.lost {
        labels(app.lang).lost
    } else if app.backlog > 0 {
        labels(app.lang).reading
    } else if app.no_home {
        labels(app.lang).no_claude
    } else if working == 0 {
        words.quiet
    } else {
        ""
    };
    let lines = wrap(note, r.w - 14, 2);
    let foot = 6 + 11 * lines.len() as i32;
    // The list takes what it needs, the news get the rest.
    let whole = Rect::new(r.x + 3, r.y + 18, r.w - 6, r.h - 18 - foot);
    let least = 18 + 4 * NEWS_ROW;
    let list = Rect {
        h: height.min(whole.h - least),
        ..whole
    };
    let scroll = app.projects_scroll.min((height - list.h).max(0));
    ui.projects_scroll = scroll;

    let mut y = list.y - scroll;
    let all = Rect::new(list.x, y, list.w, ROW - 1);
    row(
        ui,
        list,
        all,
        app.filter == Filter::All,
        Filter::All,
        |ui, r| {
            ui.c.text(r.x + 5, r.y + 2, words.everything, ui.ink.text);
            count(ui, r, working);
        },
    );
    y += ROW;
    for p in &projects {
        project(ui, app, list, p, y);
        y += ROW;
        if open.as_ref() != Some(&p.name) {
            continue;
        }
        for id in &p.chats {
            let Some(chat) = app.guild.chats.get(id) else {
                continue;
            };
            let area = Rect::new(list.x + 8, y, list.w - 8, CHAT_ROW - 1);
            let on = app.is_chat_selected(*id);
            row(ui, list, area, on, Filter::Chat(*id), |ui, r| {
                let color = match chat.state {
                    ChatState::Busy => ui.ink.good,
                    ChatState::Asking => ui.ink.warn,
                    ChatState::Idle => ui.ink.dim,
                    ChatState::Closed => ui.ink.border,
                };
                ui.c.rect(r.x + 4, r.y + 5, 3, 3, color);
                let title = font::fit(&chat_title(chat, app.lang), r.w - 14);
                ui.c.text(r.x + 11, r.y + 1, &title, ui.ink.text);
            });
            y += CHAT_ROW;
        }
    }

    let top = list.bottom() + 5;
    news(
        ui,
        app,
        Rect::new(whole.x, top, whole.w, whole.bottom() - top),
    );

    let top = r.bottom() - 3 - 11 * lines.len() as i32;
    for (i, line) in lines.iter().enumerate() {
        ui.c.text(r.x + 7, top + 11 * i as i32, line, ui.ink.dim);
    }
}

/// Chats that wait for their person, on top of everything: a click opens the chat.
/// Returns the part of the column that is left.
fn waiting(ui: &mut Ui, app: &App, r: Rect) -> Rect {
    let chats = app.guild.waiting();
    if chats.is_empty() || app.replay.is_some() {
        return r;
    }
    let label = labels(app.lang);
    let ink = ui.ink;
    let shown = chats.len().min(MAX_WAITING);
    let h = 19 + WAITING_ROW * shown as i32;
    ui.c.rect(r.x + 3, r.y + 3, r.w - 6, h - 2, ink.raised);
    ui.c.rect(r.x + 3, r.y + 3, 2, h - 2, ink.warn);
    let title = format!("{}: {}", label.waits, chats.len());
    ui.c.text(r.x + 9, r.y + 5, &title, ink.warn);
    if shown < chats.len() {
        // The board has room for all of them.
        let more = Rect::new(r.right() - 34, r.y + 4, 28, 13);
        let text = format!("+{}", chats.len() - shown);
        ui.button(more, &text, false, Command::Board);
    }
    for (i, chat) in chats.iter().take(shown).enumerate() {
        let row = Rect::new(
            r.x + 5,
            r.y + 18 + WAITING_ROW * i as i32,
            r.w - 8,
            WAITING_ROW - 1,
        );
        if ui.hot(row) {
            ui.c.soft_rect(row, ink.active);
        }
        let banner = banner_color(app.guild.banner(&chat.project));
        ui.c.rect(row.x + 3, row.y + 3, 2, row.h - 6, banner);
        let title = font::fit(&chat_title(chat, app.lang), row.w - 22);
        ui.c.text(row.x + 9, row.y + 1, &title, ink.text);
        ui.c.text_right(row.right() - 3, row.y + 1, "→", ink.warn);
        let why = if chat.at.needs_permission {
            label.wants_permission
        } else {
            label.wants_answer
        };
        ui.c.text(row.x + 9, row.y + 12, why, ink.dim);
        ui.hit(row, Command::OpenChat(chat.id));
    }
    Rect::new(r.x, r.y + h + 1, r.w, r.h - h - 1)
}

/// The last arrivals and ends, newest first.
fn news(ui: &mut Ui, app: &App, r: Rect) {
    ui.c.hline(r.x + 3, r.y, r.w - 6, ui.ink.border);
    ui.c.hline(r.x + 3, r.y + 1, r.w - 6, ui.ink.raised);
    ui.heading(r.x + 4, r.y + 5, app.theme().words(app.lang).tasks);
    let when = |a: &Agent| -> Millis { a.ended.map_or(a.started, |(at, _)| at) };
    let mut last: Vec<&Agent> = app.guild.visible(&app.filter, app.since()).collect();
    last.sort_by_key(|a| (-when(a), a.id));
    let rows = ((r.h - 18) / NEWS_ROW).clamp(0, MAX_NEWS);
    for (i, a) in last.iter().take(rows as usize).enumerate() {
        let row = Rect::new(r.x, r.y + 18 + NEWS_ROW * i as i32, r.w, NEWS_ROW);
        if ui.hot(row) {
            ui.c.soft_rect(row, ui.ink.raised);
        }
        let banner = app.guild.banner(&app.guild.project_of(a.intro.chat));
        ui.c.rect(row.x + 4, row.y + 3, 2, 6, banner_color(banner));
        let (sign, good) = mark(a.outcome());
        let color = match good {
            None => ui.ink.warn,
            Some(true) => ui.ink.good,
            Some(false) => ui.ink.bad,
        };
        let task = font::fit(&a.intro.task, row.w - 26);
        let tone = if a.is_working() {
            ui.ink.text
        } else {
            ui.ink.dim
        };
        ui.c.text(row.x + 9, row.y, &task, tone);
        ui.c.text_right(row.right() - 4, row.y, sign, color);
        ui.hit(row, Command::Select(ActorId::Worker(a.id)));
    }
}

fn project(ui: &mut Ui, app: &App, list: Rect, p: &ProjectRow, y: i32) {
    let area = Rect::new(list.x, y, list.w, ROW - 1);
    let filter = Filter::Project(p.name.clone());
    let on = app.filter == filter;
    let banner = banner_color(app.guild.banner(&p.name));
    row(ui, list, area, on, filter, |ui, r| {
        // A pennant in the project's colour.
        ui.c.rect(r.x + 4, r.y + 3, 6, 8, banner);
        ui.c.set(r.x + 6, r.y + 10, ui.ink.panel);
        ui.c.set(r.x + 7, r.y + 10, ui.ink.panel);
        let name = font::fit(&p.name, r.w - 40);
        let color = if p.working > 0 || p.busy || p.asking {
            ui.ink.text
        } else {
            ui.ink.dim
        };
        ui.c.text(r.x + 14, r.y + 2, &name, color);
        if p.asking {
            ui.c.text(r.right() - 22, r.y + 2, "!", ui.ink.warn);
        }
        count(ui, r, p.working);
    });
}

fn count(ui: &mut Ui, r: Rect, n: u32) {
    if n > 0 {
        let text = n.to_string();
        let w = font::width(&text) + 6;
        let badge = Rect::new(r.right() - w - 3, r.y + 2, w, 10);
        ui.c.soft_rect(badge, ui.ink.accent);
        ui.c.text(badge.x + 3, badge.y, &text, ui.ink.border);
    }
}

/// One line of the list, cut by the edges of the list.
fn row(
    ui: &mut Ui,
    list: Rect,
    area: Rect,
    on: bool,
    filter: Filter,
    draw: impl FnOnce(&mut Ui, Rect),
) {
    let seen = area.intersect(&list);
    if seen.is_empty() {
        return;
    }
    let face = if on {
        Some(ui.ink.active)
    } else if ui.hot(seen) {
        Some(ui.ink.raised)
    } else {
        None
    };
    let hits = std::mem::take(&mut ui.hits);
    let (ink, mouse) = (ui.ink, ui.mouse);
    // Drawing happens in the coordinates of the visible part.
    let hits = ui.c.within(seen, |c| {
        let mut inner = Ui {
            c,
            ink,
            mouse,
            hits,
            projects_scroll: 0,
            history_scroll: 0,
            reading_scroll: 0,
            board_scroll: 0,
        };
        let local = Rect::new(area.x - seen.x, area.y - seen.y, area.w, area.h);
        if let Some(face) = face {
            inner.c.soft_rect(local, face);
        }
        draw(&mut inner, local);
        inner.hits
    });
    ui.hits = hits;
    ui.hit(seen, Command::Filter(filter));
}

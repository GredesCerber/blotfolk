//! The board: chats by what they need. Its columns are the chats themselves, nothing is
//! moved by hand.

use guild_claude::Who;
use guild_core::event::ChatState;
use guild_core::model::{Chat, Filter};
use guild_gfx::canvas::{Color, Rect};
use guild_gfx::font;
use guild_kit::palette::banner_color;

use super::{Command, Ui, chat_title};
use crate::app::App;
use crate::text::{helpers, hour, labels, wrap};

const CARD: i32 = 50;

pub fn draw(ui: &mut Ui, app: &App, scene: Rect) {
    let r = Rect::new(
        scene.x + (scene.w - 474) / 2,
        scene.y + 6,
        474,
        scene.h - 12,
    );
    ui.sheet(r);
    let words = app.theme().words(app.lang);
    let label = labels(app.lang);
    ui.c.text(r.x + 9, r.y + 7, words.board, ui.ink.text);
    let close = Rect::new(r.right() - 21, r.y + 5, 16, 14);
    ui.button(close, "✗", false, Command::Board);
    let w = font::width(words.new_task) + 24;
    let new = Rect::new(close.x - w - 6, r.y + 4, w, 16);
    ui.button(
        new,
        &format!("+ {}", words.new_task),
        true,
        Command::NewTask,
    );

    let mut busy: Vec<&Chat> = app.guild.chats.values().collect();
    busy.retain(|c| c.state == ChatState::Busy);
    busy.sort_by_key(|c| (-c.since, c.id));
    let answered = app.guild.answered(app.since());
    let ink = ui.ink;
    let columns = [
        (label.waits, app.guild.waiting(), ink.warn, label.waits_hint),
        (label.in_work, busy, ink.dim, label.work_hint),
        (label.answered, answered, ink.good, label.answered_hint),
    ];
    let cw = (r.w - 14) / 3;
    for (i, (title, list, color, hint)) in columns.iter().enumerate() {
        let area = Rect::new(r.x + 7 + cw * i as i32, r.y + 25, cw - 4, r.h - 32);
        column(ui, app, area, (title, hint), list, *color);
    }
}

fn column(
    ui: &mut Ui,
    app: &App,
    r: Rect,
    (title, hint): (&str, &str),
    list: &[&Chat],
    color: Color,
) {
    let ink = ui.ink;
    ui.c.fill(r, ink.back);
    ui.c.rect(r.x, r.y, r.w, 2, color);
    let end = ui.c.text(r.x + 5, r.y + 5, title, ink.text);
    ui.c.text(end + 5, r.y + 5, &list.len().to_string(), color);
    let mut y = r.y + 19;
    ui.c.text(r.x + 5, y - 2, &font::fit(hint, r.w - 8), ink.dim);
    y += 11;
    if list.is_empty() {
        let empty = labels(app.lang).empty;
        ui.c.text_center(r.x + r.w / 2, y + 14, empty, ink.dim);
        return;
    }
    // Long columns are scrolled together; each stops at its own end.
    let page = Rect::new(r.x + 3, y, r.w - 6, r.bottom() - y - 2);
    let height = (CARD + 3) * list.len() as i32;
    let scroll = app.board_scroll.min((height - page.h).max(0));
    ui.scroll.board = ui.scroll.board.max(scroll);
    for (n, chat) in list.iter().enumerate() {
        let area = Rect::new(page.x, y + (CARD + 3) * n as i32 - scroll, page.w, CARD);
        if area.y >= page.y && area.bottom() <= page.bottom() {
            card(ui, app, area, chat);
        } else {
            // A part of a card is shown, but cannot be clicked.
            let part = area.intersect(&page);
            ui.c.fill(part, ink.raised);
        }
    }
}

fn card(ui: &mut Ui, app: &App, r: Rect, chat: &Chat) {
    let ink = ui.ink;
    let label = labels(app.lang);
    let hot = ui.hot(r);
    ui.c.soft_rect(r, if hot { ink.active } else { ink.raised });
    let banner = banner_color(app.guild.banner(&chat.project));
    ui.c.rect(r.x + 2, r.y + 3, 2, r.h - 6, banner);
    ui.hit(r, Command::OpenChat(chat.id));
    let mut y = r.y + 2;
    for line in wrap(&chat_title(chat, app.lang), r.w - 12, 2) {
        ui.c.text(r.x + 8, y, &line, ink.text);
        y += 11;
    }
    let team = Filter::Chat(chat.id);
    let working = app
        .guild
        .visible(&team, app.now)
        .filter(|a| a.is_working())
        .count();
    let words = app.theme().words(app.lang);
    let status = match chat.state {
        ChatState::Asking if chat.at.needs_permission => label.wants_permission.to_string(),
        ChatState::Asking => label.wants_answer.to_string(),
        ChatState::Busy if working > 0 => helpers(working, app.lang),
        ChatState::Busy => words.action(chat.action).to_string(),
        _ => chat.project.to_string(),
    };
    ui.c.text(r.x + 8, y, &font::fit(&status, r.w - 12), ink.dim);
    // Since when it works or waits, and when it answered.
    let time = hour(chat.since, app.offset);
    let time = match chat.state {
        ChatState::Idle | ChatState::Closed => time,
        _ => format!("{} {time}", label.since),
    };
    let end = ui.c.text(r.x + 8, r.y + 37, &time, ink.dim);
    if chat.state == ChatState::Idle && app.is_news(chat.id) {
        let w = font::width(label.new_mark) + 6;
        let badge = Rect::new(end + 4, r.y + 38, w, 10);
        ui.c.soft_rect(badge, ink.good);
        ui.c.text(badge.x + 3, badge.y - 1, label.new_mark, ink.border);
    }
    if chat.state == ChatState::Busy {
        let project = font::fit(&chat.project, r.right() - end - 12);
        ui.c.text_right(r.right() - 4, r.y + 37, &project, ink.dim);
    }
    if chat.state != ChatState::Busy {
        let w = font::width(label.read) + 10;
        let read = Rect::new(r.right() - w - 3, r.y + 35, w, 13);
        ui.button(read, label.read, false, Command::Read(Who::Chat(chat.id)));
    }
}

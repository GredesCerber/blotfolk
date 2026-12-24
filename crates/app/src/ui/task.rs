//! The form of a new task: where, for whom, what. It ends in Claude's own window.

use std::sync::Arc;

use guild_core::event::Role;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::palette::{banner_color, role_color};

use super::{Command, Ui};
use crate::app::App;
use crate::edit::TextField;
use crate::text::{clock, labels, short, wrap};

const WIDTH: i32 = 380;
/// Width of the text inside the field.
pub const FIELD_WIDTH: i32 = WIDTH - 30;
pub const FIELD_LINE: i32 = 11;
const FIELD_LINES: usize = 7;
/// More projects and agent types than this do not help to choose.
const MOST: usize = 12;

/// The first line shown: the caret is always in view.
pub fn first_line(field: &TextField) -> usize {
    let lines = field.lines(FIELD_WIDTH);
    let (caret, _) = field.caret_in(&lines);
    caret.saturating_sub(FIELD_LINES - 1)
}

pub fn draw(ui: &mut Ui, app: &App, scene: Rect) {
    let r = Rect::new(
        scene.x + (scene.w - WIDTH) / 2,
        scene.y + 6,
        WIDTH,
        scene.h - 12,
    );
    ui.sheet(r);
    let ink = ui.ink;
    let label = labels(app.lang);
    let words = app.theme().words(app.lang);
    ui.c.text(r.x + 10, r.y + 7, words.new_task, ink.text);
    let close = Rect::new(r.right() - 21, r.y + 5, 16, 14);
    ui.button(close, "✗", false, Command::Close);

    let mut y = r.y + 25;
    ui.heading(r.x + 10, y, label.where_);
    let folders = app.guild.folders();
    let projects = folders.iter().take(MOST).map(|(name, folder)| Chip {
        text: project_name(name, folder, &folders),
        color: banner_color(app.guild.banner(name)),
        on: app.task.project.as_ref() == Some(folder),
        command: Command::Project(folder.clone()),
    });
    y = chips(ui, r, y + 12, projects.collect(), 2);
    let folder = app.task.project.as_deref().unwrap_or_default();
    ui.c.text(r.x + 10, y, &font::fit(folder, r.w - 20), ink.dim);
    y += 14;

    ui.heading(r.x + 10, y, label.who_does);
    let itself = Chip {
        text: label.the_chat.to_string(),
        color: ink.accent,
        on: app.task.kind.is_none(),
        command: Command::Kind(None),
    };
    let kinds = app.guild.kinds();
    let kinds = kinds.iter().take(MOST).map(|(name, _)| Chip {
        text: name.to_string(),
        color: role_color(Role::from_type(name, None)),
        on: app.task.kind.as_ref() == Some(name),
        command: Command::Kind(Some(name.clone())),
    });
    y = chips(
        ui,
        r,
        y + 12,
        [itself].into_iter().chain(kinds).collect(),
        2,
    ) + 4;

    ui.heading(r.x + 10, y, label.what);
    if let Some((time, tokens)) = app.task.kind.as_ref().and_then(|k| app.guild.usual(k)) {
        let text = format!(
            "{}: {}, {} {}",
            label.usual,
            clock(time),
            short(tokens, app.lang),
            label.of_tokens
        );
        ui.c.text_right(r.right() - 10, y, &text, ink.dim);
    }
    y += 13;
    let field = Rect::new(r.x + 9, y, r.w - 18, FIELD_LINE * FIELD_LINES as i32 + 8);
    ui.c.fill(field, ink.border);
    ui.c.frame(field, ink.accent);
    text(
        ui,
        app,
        Rect::new(field.x + 5, field.y + 4, FIELD_WIDTH + 3, field.h - 8),
    );
    y = field.bottom() + 5;

    for line in wrap(label.task_note, r.w - 20, 3) {
        ui.c.text(r.x + 10, y, &line, ink.dim);
        y += 11;
    }
    if field_is_empty(app) && app.sent.is_some() {
        let back = Rect::new(field.right() - 154, field.bottom() - 20, 150, 16);
        ui.button(back, label.restore, false, Command::Restore);
    }
    let send = Rect::new(r.x + 10, r.bottom() - 24, r.w - 20, 18);
    let ready = app.is_task_ready();
    let command = if ready {
        Command::SendTask
    } else {
        Command::Nothing
    };
    ui.button(send, label.send_task, ready, command);
}

/// The name of a project; one that is not the only one has its parent folder with it.
fn project_name(name: &Arc<str>, folder: &str, all: &[(Arc<str>, Arc<str>)]) -> String {
    if all.iter().filter(|(other, _)| other == name).count() < 2 {
        return name.to_string();
    }
    let mut parts = folder.rsplit(['/', '\\']).skip(1);
    match parts.next().filter(|p| !p.is_empty()) {
        Some(parent) => format!("{parent}/{name}"),
        None => name.to_string(),
    }
}

fn field_is_empty(app: &App) -> bool {
    app.task.field.text().is_empty()
}

fn text(ui: &mut Ui, app: &App, page: Rect) {
    let field = &app.task.field;
    let lines = field.lines(FIELD_WIDTH);
    let (caret_line, head) = field.caret_in(&lines);
    let first = first_line(field);
    let ink = ui.ink;
    let caret_x = font::width(head) + i32::from(!head.is_empty());
    // Blinks twice a second.
    let lit = app.now.rem_euclid(1000) < 600;
    ui.c.within(page, |c| {
        for (n, (start, end)) in lines.iter().enumerate().skip(first).take(FIELD_LINES) {
            let y = FIELD_LINE * (n - first) as i32;
            c.text(0, y, &field.text()[*start..*end], ink.text);
            if n == caret_line && lit {
                c.rect(caret_x, y, 1, 10, ink.accent);
            }
        }
    });
    ui.hit(page, Command::Field(page));
}

struct Chip {
    text: String,
    color: u32,
    on: bool,
    command: Command,
}

/// Small buttons in at most `rows` rows; returns the y below them.
fn chips(ui: &mut Ui, r: Rect, top: i32, list: Vec<Chip>, rows: i32) -> i32 {
    let (mut x, mut y, mut row) = (r.x + 9, top, 1);
    for chip in list {
        let text = font::fit(&chip.text, 120);
        let w = font::width(&text) + 17;
        if x + w > r.right() - 9 {
            if row == rows {
                break;
            }
            row += 1;
            x = r.x + 9;
            y += 17;
        }
        let area = Rect::new(x, y, w, 15);
        let ink = ui.ink;
        let face = match (chip.on, ui.hot(area)) {
            (true, _) => ink.active,
            (false, true) => ink.raised,
            (false, false) => ink.panel,
        };
        ui.c.soft_rect(area, face);
        let edge = if chip.on { ink.accent } else { ink.shine };
        ui.c.soft_frame(area, edge);
        ui.c.rect(area.x + 4, area.y + 5, 5, 5, chip.color);
        let tone = if chip.on { ink.text } else { ink.dim };
        ui.c.text(area.x + 12, area.y + 2, &text, tone);
        ui.hit(area, chip.command);
        x += w + 4;
    }
    y + 17
}

//! Left column: projects as floors or lands, with their chats.

use guild_claude::Who;
use guild_core::event::ChatState;
use guild_core::model::{Agent, Chat, Filter, ProjectRow};
use guild_core::stage::ActorId;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::palette::banner_color;

use super::history::mark;
use super::{Command, MOST_NEWS, Ui, chat_title, way_in};
use crate::app::App;
use crate::text::{hour, labels, lasted, wrap};

const ROW: i32 = 15;
const CHAT_ROW: i32 = 13;
const NEWS_ROW: i32 = 12;
const WAITING_ROW: i32 = 25;
/// Height of the block about the chats. It never changes: what lies below must not move
/// under the mouse when somebody begins to wait.
const TURNS: i32 = 19 + WAITING_ROW + 27;

pub fn draw(ui: &mut Ui, app: &App, r: Rect) {
    ui.panel(r);
    ui.hit(r, Command::Nothing);
    // Whoever needs the person is there also while an old run is shown.
    turns(ui, app, r);
    if app.replay.is_some() {
        return replay(ui, app, Rect::new(r.x, r.y + TURNS, r.w, r.h - TURNS));
    }
    let words = app.theme().words(app.lang);
    let new = Rect::new(r.x + 5, r.bottom() - 20, r.w - 10, 16);
    let text = format!("+ {}", words.new_task);
    ui.button(new, &text, false, Command::NewTask);
    let r = Rect::new(r.x, r.y + TURNS, r.w, r.h - TURNS - 19);
    ui.heading(r.x + 7, r.y + 4, words.projects);
    let projects = app.projects();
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
    } else if working == 0 && app.busy_chats() > 0 {
        labels(app.lang).chats_alone
    } else if working == 0 {
        words.quiet
    } else {
        ""
    };
    let lines = wrap(note, r.w - 14, 3);
    let foot = 6 + 11 * lines.len() as i32;
    // The list takes what it needs, the news get the rest.
    let whole = Rect::new(r.x + 3, r.y + 18, r.w - 6, r.h - 18 - foot);
    let least = 18 + 4 * NEWS_ROW;
    let list = Rect {
        h: height.min(whole.h - least),
        ..whole
    };
    let scroll = app.projects_scroll.min((height - list.h).max(0));
    ui.scroll.projects = scroll;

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
            let seen = area.intersect(&list);
            if !on && !seen.is_empty() {
                ui.tip(seen, || {
                    let only = labels(app.lang).tip_only;
                    vec![chat_title(chat, app.lang), only.to_string()]
                });
            }
            y += CHAT_ROW;
        }
    }

    if height > list.h {
        // There is more: the wheel moves the list.
        let len = (list.h * list.h / height).max(8);
        let y = list.y + scroll * (list.h - len) / (height - list.h).max(1);
        ui.c.rect(r.right() - 4, list.y, 2, list.h, ui.ink.border);
        ui.c.rect(r.right() - 4, y, 2, len, ui.ink.shine);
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

/// Whose turn it is: the chat that waits for its person and the one that answered last.
/// The board has all of them.
fn turns(ui: &mut Ui, app: &App, r: Rect) {
    let label = labels(app.lang);
    let ink = ui.ink;
    let waiting = app.guild.waiting();
    let calls = !waiting.is_empty();
    let area = Rect::new(r.x + 3, r.y + 3, r.w - 6, TURNS - 4);
    ui.c.fill(area, ink.raised);
    let edge = if calls { ink.warn } else { ink.shine };
    ui.c.rect(area.x, area.y, 2, area.h, edge);

    let title = format!("{}: {}", label.waits, waiting.len());
    let tone = if calls { ink.warn } else { ink.dim };
    ui.c.text(r.x + 9, r.y + 5, &title, tone);
    let head = Rect::new(r.x + 5, r.y + 4, r.w - 8, 13);
    ui.tip(head, || vec![label.tip_waits.to_string()]);
    if waiting.len() > 1 {
        let more = Rect::new(r.right() - 34, r.y + 4, 28, 13);
        let text = format!("+{}", waiting.len() - 1);
        ui.button(more, &text, false, Command::Board);
    }
    let row = Rect::new(r.x + 5, r.y + 18, r.w - 8, WAITING_ROW - 1);
    match app.first_waiting() {
        None => {
            ui.c.text(row.x + 4, row.y + 1, label.nobody_waits, ink.dim);
        }
        Some(chat) => {
            line_of(ui, app, chat, row);
            ui.c.text_right(row.right() - 3, row.y + 1, "→", ink.warn);
            let why = if chat.at.needs_permission {
                label.wants_permission
            } else {
                label.wants_answer
            };
            ui.c.text(row.x + 9, row.y + 12, why, ink.dim);
        }
    }

    let answered = app.guild.answered(app.since());
    let y = row.bottom() + 2;
    let head = Rect::new(r.x + 5, y, r.w - 8, 12);
    if ui.hot(head) {
        ui.c.soft_rect(head, ink.active);
    }
    let title = format!("{}: {}", label.answered, answered.len());
    let end = ui.c.text(r.x + 9, y, &title, ink.good);
    ui.hit(head, Command::Board);
    ui.tip(head, || {
        vec![label.tip_answered.to_string(), label.tip_click.to_string()]
    });
    let fresh = answered.iter().filter(|c| app.is_news(c.id)).count();
    if fresh > 0 {
        let text = format!("+{fresh}");
        let w = font::width(&text) + 6;
        let badge = Rect::new(end + 5, y + 1, w, 10);
        ui.c.soft_rect(badge, ink.good);
        ui.c.text(badge.x + 3, badge.y, &text, ink.border);
    }
    let row = Rect::new(r.x + 5, y + 12, r.w - 8, 13);
    // One that nobody has looked at comes before the latest.
    let unread = answered.iter().find(|c| app.is_news(c.id));
    match unread.or(answered.first()) {
        None => {
            ui.c.text(row.x + 4, row.y + 1, label.nobody_answered, ink.dim);
        }
        Some(chat) => {
            line_of(ui, app, chat, row);
            let time = hour(chat.since, app.offset);
            ui.c.text_right(row.right() - 3, row.y + 1, &time, ink.dim);
        }
    }
}

/// A row that opens a chat.
fn line_of(ui: &mut Ui, app: &App, chat: &Chat, row: Rect) {
    let label = labels(app.lang);
    if ui.hot(row) {
        ui.c.soft_rect(row, ui.ink.active);
    }
    let banner = banner_color(app.guild.banner(&chat.project));
    ui.c.rect(row.x + 3, row.y + 3, 2, row.h - 5, banner);
    // Room for the arrow or the time on the right.
    let aside = if chat.state == ChatState::Asking {
        22
    } else {
        46
    };
    let title = font::fit(&chat_title(chat, app.lang), row.w - aside);
    ui.c.text(row.x + 9, row.y + 1, &title, ui.ink.text);
    ui.hit(row, Command::OpenChat(chat.id));
    ui.tip(row, || {
        let time = hour(chat.since, app.offset);
        let state = match chat.state {
            ChatState::Asking => format!("{} {} {time}", label.wants_answer, label.since),
            _ => format!("{} {time}", label.answered_at),
        };
        let place = format!("{}: {}", label.project, chat.project);
        vec![
            chat_title(chat, app.lang),
            place,
            state,
            way_in(app, chat).to_string(),
        ]
    });
}

/// Instead of the present: whose run is shown again.
fn replay(ui: &mut Ui, app: &App, r: Rect) {
    let label = labels(app.lang);
    let words = app.theme().words(app.lang);
    let ink = ui.ink;
    let Some(replay) = &app.replay else { return };
    let mut y = r.y + 6;
    ui.c.text(r.x + 7, y, label.replay, ink.accent);
    y += 16;
    if let Some(a) = replay.guild.agents.get(&replay.agent) {
        for line in wrap(&a.intro.task, r.w - 14, 3) {
            ui.c.text(r.x + 7, y, &line, ink.text);
            y += 11;
        }
        y += 4;
        let project = replay.guild.project_of(a.intro.chat);
        let took = lasted(replay.to - replay.from, app.lang);
        let began = hour(replay.from, app.offset);
        let facts = [
            words.role(a.intro.role).to_string(),
            project.to_string(),
            format!("{began}, {took}"),
        ];
        for fact in facts {
            ui.c.text(r.x + 7, y, &font::fit(&fact, r.w - 14), ink.dim);
            y += 11;
        }
        y += 6;
    }
    let back = Rect::new(r.x + 5, y, r.w - 10, 17);
    ui.button(back, label.back_to_now, true, Command::StopReplay);
    y += 24;
    let end = app.guild.agents.get(&replay.agent).and_then(Agent::outcome);
    if let Some(outcome) = end.filter(|_| replay.is_at_end()) {
        let (sign, _) = mark(end);
        let color = if outcome.is_good() { ink.good } else { ink.bad };
        let text = format!("{sign} {}", words.outcome(outcome));
        ui.c.text(r.x + 7, y, &font::fit(&text, r.w - 14), color);
        y += 14;
        let read = Rect::new(r.x + 5, y, r.w - 10, 17);
        let who = Who::Agent(replay.agent);
        ui.button(read, label.read_result, false, Command::Read(who));
        return;
    }
    for line in wrap(label.replay_note, r.w - 14, 4) {
        ui.c.text(r.x + 7, y, &line, ink.dim);
        y += 11;
    }
}

/// The last arrivals and ends, newest first.
fn news(ui: &mut Ui, app: &App, r: Rect) {
    ui.c.hline(r.x + 3, r.y, r.w - 6, ui.ink.border);
    ui.c.hline(r.x + 3, r.y + 1, r.w - 6, ui.ink.raised);
    ui.heading(r.x + 4, r.y + 5, app.theme().words(app.lang).tasks);
    let rows = ((r.h - 18) / NEWS_ROW).clamp(0, MOST_NEWS as i32) as usize;
    if app.latest().next().is_none() && rows > 0 {
        let empty = labels(app.lang).empty;
        ui.c.text(r.x + 9, r.y + 18, empty, ui.ink.dim);
    }
    for (i, a) in app.latest().take(rows).enumerate() {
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
        // Its card says all that, and the tip could cover it.
        if app.selected == Some(ActorId::Worker(a.id)) {
            continue;
        }
        ui.tip(row, || {
            let words = app.theme().words(app.lang);
            let label = labels(app.lang);
            let state = match a.outcome() {
                None => label.is_working,
                Some(o) => words.outcome(o),
            };
            let role = words.role(a.intro.role);
            vec![a.intro.task.to_string(), format!("{role}: {state}")]
        });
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
    let (ink, mouse) = (ui.ink, ui.mouse);
    // Drawing happens in the coordinates of the visible part.
    ui.c.within(seen, |c| {
        let mut inner = Ui::new(c, ink, mouse);
        let local = Rect::new(area.x - seen.x, area.y - seen.y, area.w, area.h);
        if let Some(face) = face {
            inner.c.soft_rect(local, face);
        }
        draw(&mut inner, local);
    });
    ui.hit(seen, Command::Filter(filter));
}

//! The card of whoever was clicked.

use guild_claude::Who;
use guild_core::event::{Action, AgentId, ChatId, ChatState, Door, Outcome};
use guild_core::model::{Agent, Chat, Counters, Deed, Filter};
use guild_core::stage::{ActorId, Figure};
use guild_gfx::canvas::{Color, Rect};
use guild_gfx::{Canvas, font};
use guild_kit::Words;
use guild_kit::creature::portrait;
use guild_kit::emote::draw_icon;
use guild_kit::palette::banner_color;

use super::history::mark;
use super::{Command, Ui, chat_title};
use crate::app::App;
use crate::text::{Labels, hour, labels, lasted, short, wrap};

const WIDTH: i32 = 190;

pub fn draw(ui: &mut Ui, app: &App, scene: Rect) {
    let x = if app.card_left {
        scene.x + 6
    } else {
        scene.right() - WIDTH - 6
    };
    let most = Rect::new(x, scene.y + 6, WIDTH, scene.h - 12);
    let (guild, _) = app.view();
    match app.selected {
        Some(ActorId::Worker(id)) => {
            if let Some(a) = guild.agents.get(&id) {
                sheet(ui, most, |ui, r| worker(ui, app, a, r));
            }
        }
        Some(ActorId::Lead(id)) => {
            if let Some(chat) = guild.chats.get(&id) {
                sheet(ui, most, |ui, r| lead(ui, app, chat, r));
            }
        }
        None => {}
    }
}

/// Draws a card as high as its content: once for nothing to learn the height, and then
/// for real. `draw` returns the y below the last line.
fn sheet(ui: &mut Ui, most: Rect, draw: impl Fn(&mut Ui, Rect) -> i32) {
    let mut nowhere = Canvas::new(1, 1);
    let mut blind = Ui::new(&mut nowhere, ui.ink, None);
    let bottom = draw(&mut blind, most);
    let r = Rect {
        h: (bottom + 6 - most.y).clamp(80, most.h),
        ..most
    };
    ui.sheet(r);
    draw(ui, r);
    close(ui, r);
}

fn close(ui: &mut Ui, r: Rect) {
    let b = Rect::new(r.right() - 21, r.y + 5, 16, 14);
    ui.button(b, "✗", false, Command::Close);
}

/// Portrait, name, and a second line; returns the y below them.
fn head(
    ui: &mut Ui,
    app: &App,
    r: Rect,
    figure: Figure,
    banner: usize,
    name: &str,
    second: &str,
) -> i32 {
    let frame = Rect::new(r.x + 7, r.y + 7, 26, 26);
    ui.c.soft_rect(frame, ui.ink.border);
    ui.c.soft_rect(frame.inset(1), ui.ink.active);
    let outfit = app.theme().outfit(figure);
    portrait(
        ui.c,
        &outfit,
        frame.x + 3,
        frame.y + 4,
        banner_color(banner),
    );
    let w = r.w - 64;
    ui.c.text(r.x + 39, r.y + 8, &font::fit(name, w), ui.ink.text);
    ui.c.text(r.x + 39, r.y + 20, &font::fit(second, w + 18), ui.ink.dim);
    r.y + 38
}

fn line(ui: &mut Ui, r: Rect, y: i32, name: &str, value: &str, color: Color) -> i32 {
    let end = ui.c.text(r.x + 8, y, name, ui.ink.dim);
    let value = font::fit(value, r.right() - 8 - end - 6);
    ui.c.text_right(r.right() - 8, y, &value, color);
    y + 12
}

fn rule(ui: &mut Ui, r: Rect, y: i32) -> i32 {
    ui.c.hline(r.x + 7, y + 2, r.w - 14, ui.ink.border);
    ui.c.hline(r.x + 7, y + 3, r.w - 14, ui.ink.raised);
    y + 7
}

fn worker(ui: &mut Ui, app: &App, a: &Agent, r: Rect) -> i32 {
    let words = app.theme().words(app.lang);
    let label = labels(app.lang);
    let ink = ui.ink;
    let (guild, _) = app.view();
    let project = guild.project_of(a.intro.chat);
    let role = a.intro.role;
    let mut y = head(
        ui,
        app,
        r,
        Figure::Worker(role),
        guild.banner(&project),
        words.role(role),
        &a.intro.type_name,
    );
    for text in wrap(&a.intro.task, r.w - 16, 2) {
        ui.c.text(r.x + 8, y, &text, ink.text);
        y += 12;
    }
    y = rule(ui, r, y);
    y = state(ui, words, label, a, r, y);
    let or_unknown = |s: &str| {
        if s.is_empty() {
            label.unknown.to_string()
        } else {
            s.to_string()
        }
    };
    y = line(ui, r, y, label.model, &or_unknown(&a.intro.model), ink.text);
    let time = lasted(a.duration(app.view_now()), app.lang);
    y = line(ui, r, y, label.time, &time, ink.text);
    let tokens = short(a.tokens.headline(), app.lang);
    y = line(ui, r, y, words.tokens, &tokens, ink.text);
    let cache = short(a.tokens.cache_read, app.lang);
    let row = Rect::new(r.x + 4, y, r.w - 8, 12);
    ui.tip(row, || vec![label.tip_cached.to_string()]);
    y = line(ui, r, y, label.cache, &cache, ink.dim);
    y = line(ui, r, y, label.project, &project, ink.text);
    if let Some(chat) = guild.chats.get(&a.intro.chat) {
        // Leads to the card of the chat.
        let row = Rect::new(r.x + 4, y, r.w - 8, 12);
        if app.replay.is_none() {
            if ui.hot(row) {
                ui.c.soft_rect(row, ink.raised);
            }
            ui.hit(row, Command::Select(ActorId::Lead(chat.id)));
        }
        let title = format!("{} →", chat_title(chat, app.lang));
        y = line(ui, r, y, label.chat, &title, ink.text);
    }
    if let Some(parent) = a.intro.parent.and_then(|p| guild.agents.get(&p)) {
        y = line(ui, r, y, label.parent, &parent.intro.task, ink.text);
    }
    if let Some(phase) = &a.intro.phase {
        y = line(ui, r, y, label.phase, phase, ink.text);
    }
    if a.checks_failed + a.checks_passed > 0 {
        let failed = format!("✗ {}", a.checks_failed);
        let bad = if a.checks_failed > 0 {
            ink.bad
        } else {
            ink.dim
        };
        let passed = format!("✓ {}", a.checks_passed);
        let good = if a.checks_passed > 0 {
            ink.good
        } else {
            ink.dim
        };
        let right = r.right() - 8 - font::width(&failed) - 10;
        ui.c.text_right(right, y, &passed, good);
        y = line(ui, r, y, label.checks, &failed, bad);
    }
    y = rule(ui, r, y);
    y = tally(ui, a, r, y);

    let buttons = !a.is_working() && app.replay.is_none();
    let bottom = r.bottom() - if buttons { 45 } else { 6 };
    y = log(ui, app, a, Rect::new(r.x, y, r.w, bottom - y), label);
    if buttons {
        let b = Rect::new(r.x + 8, y + 3, r.w - 16, 17);
        let text = match a.outcome() {
            Some(o) if !o.is_good() => label.read_unfinished,
            _ => label.read_result,
        };
        ui.button(b, text, true, Command::Read(Who::Agent(a.id)));
        let b = Rect { y: b.y + 19, ..b };
        if app.loading == Some(a.id) {
            ui.button(b, label.loading, false, Command::Nothing);
        } else if app.no_replay == Some(a.id) {
            ui.button(b, label.no_replay, false, Command::Nothing);
        } else {
            ui.button(b, label.watch_again, false, Command::Replay(a.id));
        }
        y += 39;
    }
    y
}

/// The button that leads to a chat; `None` when there is no way.
pub fn open_label(label: &Labels, chat: &Chat) -> Option<&'static str> {
    match chat.at.door {
        _ if chat.state == ChatState::Closed => None,
        Door::Terminal => None,
        Door::Background(_) => Some(label.answer_in_terminal),
        Door::App(_) | Door::Closed => Some(label.open_chat),
    }
}

/// Why it ended like this, in a plain sentence.
pub fn reason(label: &Labels, outcome: Outcome) -> &'static str {
    label.reasons[match outcome {
        Outcome::Done => 0,
        Outcome::Failed => 1,
        Outcome::Limit => 2,
        Outcome::Stopped => 3,
        Outcome::Vanished => 4,
    }]
}

fn state(ui: &mut Ui, words: &Words, label: &Labels, a: &Agent, r: Rect, y: i32) -> i32 {
    let ink = ui.ink;
    match a.outcome() {
        None => {
            let mut y = line(ui, r, y, label.now, words.action(a.action), ink.warn);
            if a.in_trouble {
                for text in wrap(label.in_trouble, r.w - 16, 2) {
                    ui.c.text(r.x + 8, y, &text, ink.bad);
                    y += 11;
                }
                y += 2;
            }
            y
        }
        Some(o) => {
            let (sign, _) = mark(Some(o));
            let color = if o.is_good() { ink.good } else { ink.bad };
            let end = ui.c.text(r.x + 8, y, sign, color);
            let text = font::fit(words.outcome(o), r.w - 30);
            ui.c.text(end + 4, y, &text, color);
            let mut y = y + 12;
            if !o.is_good() {
                for text in wrap(reason(label, o), r.w - 16, 2) {
                    ui.c.text(r.x + 8, y, &text, ink.text);
                    y += 11;
                }
                y += 2;
            }
            y
        }
    }
}

/// How many times each kind of action was done.
fn tally(ui: &mut Ui, a: &Agent, r: Rect, y: i32) -> i32 {
    let mut x = r.x + 8;
    for action in Action::ALL {
        let n = a.counts[action.index()];
        if n == 0 || action == Action::Thinking {
            continue;
        }
        let text = n.to_string();
        let w = 12 + font::width(&text) + 7;
        if x + w > r.right() - 4 {
            break;
        }
        ui.c.soft_rect(Rect::new(x - 2, y, 13, 11), ui.ink.text);
        draw_icon(ui.c, action, x, y + 2);
        ui.c.text(x + 13, y, &text, ui.ink.text);
        x += w + 3;
    }
    if x > r.x + 8 { y + 15 } else { y }
}

/// The last actions; returns the y below them.
fn log(ui: &mut Ui, app: &App, a: &Agent, r: Rect, label: &Labels) -> i32 {
    if r.h < 24 || a.log.is_empty() {
        return r.y;
    }
    let words = app.theme().words(app.lang);
    ui.heading(r.x + 8, r.y, label.recent);
    let rows = ((r.h - 13) / 11) as usize;
    // The same thing done again and again is one line with a number.
    let mut groups: Vec<(&Deed, u32)> = Vec::new();
    for deed in a.log.iter().rev() {
        match groups.last_mut() {
            Some((d, n)) if d.action == deed.action && d.tool == deed.tool => *n += 1,
            _ => groups.push((deed, 1)),
        }
    }
    for (i, (deed, times)) in groups.iter().take(rows).enumerate() {
        let y = r.y + 13 + 11 * i as i32;
        let color = if i == 0 { ui.ink.text } else { ui.ink.dim };
        let x =
            ui.c.text(r.x + 8, y, &hour(deed.at, app.offset), ui.ink.dim) + 5;
        let mut end = ui.c.text(x, y, words.action(deed.action), color);
        if *times > 1 {
            end = ui.c.text(end + 3, y, &format!("×{times}"), ui.ink.accent);
        }
        let room = r.right() - 8 - end - 4;
        if room > 20 && deed.action != Action::Reporting {
            let tool = font::fit(&deed.tool, room);
            ui.c.text_right(r.right() - 8, y, &tool, ui.ink.dim);
        }
    }
    r.y + 13 + 11 * groups.len().min(rows) as i32
}

fn lead(ui: &mut Ui, app: &App, chat: &Chat, r: Rect) -> i32 {
    let words = app.theme().words(app.lang);
    let label = labels(app.lang);
    let ink = ui.ink;
    let (guild, _) = app.view();
    let banner = guild.banner(&chat.project);
    let mut y = head(ui, app, r, Figure::Lead, banner, words.lead, &chat.project);
    for text in wrap(&chat_title(chat, app.lang), r.w - 16, 2) {
        ui.c.text(r.x + 8, y, &text, ink.text);
        y += 12;
    }
    y = rule(ui, r, y);
    let answered = format!("{} {}", label.answered_at, hour(chat.since, app.offset));
    let (text, color) = match chat.state {
        ChatState::Busy => (label.busy, ink.good),
        ChatState::Asking if chat.at.needs_permission => (label.wants_permission, ink.warn),
        ChatState::Asking => (label.wants_answer, ink.warn),
        ChatState::Idle if chat.is_known && chat.since >= app.since() => {
            (answered.as_str(), ink.good)
        }
        ChatState::Idle => (label.free, ink.dim),
        ChatState::Closed => (label.closed, ink.dim),
    };
    y = line(ui, r, y, label.now, text, color);
    if chat.state == ChatState::Busy {
        let doing = words.action(chat.action);
        ui.c.text_right(r.right() - 8, y, doing, ink.text);
        y += 12;
    }
    if app.replay.is_none() {
        let b = Rect::new(r.x + 8, y + 3, r.w - 16, 17);
        if let Some(text) = open_label(label, chat) {
            ui.button(b, text, true, Command::OpenChat(chat.id));
            y += 20;
        } else if chat.state != ChatState::Closed {
            ui.c.text(b.x, y + 1, label.tip_foreign, ink.dim);
            y += 12;
        }
        let b = Rect { y: y + 3, ..b };
        ui.button(b, label.read_last, false, Command::Read(Who::Chat(chat.id)));
        y += 23;
    }
    let team = Filter::Chat(chat.id);
    let c: Counters = guild.counters(&team, app.since(), app.view_now());
    if c.working + c.done + c.failed == 0 {
        return y;
    }
    y = rule(ui, r, y);
    ui.heading(r.x + 8, y, label.team);
    y += 13;
    y = line(ui, r, y, words.working, &c.working.to_string(), ink.warn);
    y = line(ui, r, y, words.finished, &c.done.to_string(), ink.good);
    y = line(ui, r, y, words.losses, &c.failed.to_string(), ink.bad);
    y = line(ui, r, y, words.time, &lasted(c.time, app.lang), ink.text);
    let tokens = short(c.tokens.headline(), app.lang);
    y = line(ui, r, y, words.tokens, &tokens, ink.text);
    y = rule(ui, r, y);
    let left = Rect::new(r.x, y, r.w, r.bottom() - 6 - y);
    y + members(ui, app, chat.id, left)
}

/// Agents of a chat; returns the height of the list.
fn members(ui: &mut Ui, app: &App, chat: ChatId, r: Rect) -> i32 {
    let (guild, _) = app.view();
    let filter = Filter::Chat(chat);
    let mut team: Vec<&Agent> = guild.visible(&filter, app.since()).collect();
    team.sort_by_key(|a| (!a.is_working(), -a.started, a.id));
    let rows = (r.h / 13).max(0) as usize;
    let more = (team.len() > rows).then(|| team.len() - rows.saturating_sub(1));
    team.truncate(if more.is_some() {
        rows.saturating_sub(1)
    } else {
        rows
    });
    for (i, a) in team.iter().enumerate() {
        let id: AgentId = a.id;
        let row = Rect::new(r.x + 5, r.y + 13 * i as i32, r.w - 10, 12);
        if ui.hot(row) {
            ui.c.soft_rect(row, ui.ink.raised);
        }
        let task = font::fit(&a.intro.task, row.w - 22);
        ui.c.text(row.x + 4, row.y, &task, ui.ink.text);
        let (sign, good) = mark(a.outcome());
        let color = match good {
            None => ui.ink.warn,
            Some(true) => ui.ink.good,
            Some(false) => ui.ink.bad,
        };
        ui.c.text_right(row.right() - 3, row.y, sign, color);
        ui.hit(row, Command::Select(ActorId::Worker(id)));
    }
    let shown = 13 * team.len() as i32;
    let Some(more) = more.filter(|_| rows > 0) else {
        return shown;
    };
    // The history shows all of them.
    let row = Rect::new(r.x + 5, r.y + shown, r.w - 10, 12);
    if ui.hot(row) {
        ui.c.soft_rect(row, ui.ink.raised);
    }
    let text = format!("{} {more} →", labels(app.lang).more);
    ui.c.text(row.x + 4, row.y, &text, ui.ink.dim);
    ui.hit(row, Command::Team(chat));
    shown + 13
}

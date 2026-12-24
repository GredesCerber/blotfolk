//! Panels around and over the scene. They are drawn from the state every time and tell
//! which places can be clicked; there are no widgets with a life of their own.

mod board;
mod card;
mod help;
mod history;
mod reading;
mod replay;
mod roster;
mod side;
mod task;
mod top;

use std::sync::Arc;

use guild_claude::Who;
use guild_core::event::{AgentId, ChatId, ChatState, Door};
use guild_core::layout::{self, Place};
use guild_core::model::{Chat, Filter};
use guild_core::stage::ActorId;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb};
use guild_gfx::{Canvas, font};
use guild_kit::{Ink, Lang, PANELS};

use crate::app::{App, Mode, Only};
use crate::args::Panel;
use crate::text::labels;

pub const SIDE_WIDTH: i32 = PANELS.0;
pub const TOP_HEIGHT: i32 = PANELS.1;
pub const BOTTOM_HEIGHT: i32 = PANELS.2;
/// Runs kept for the list on the left.
pub const MOST_NEWS: usize = 40;
/// Projects and agent types offered in the form: two rows of each.
pub const MOST_CHOICES: usize = 12;
pub const MOST_KINDS: usize = 7;
/// Width of the text on the reading sheet.
pub const READING_WIDTH: i32 = 380;

pub use task::{FIELD_LINE, FIELD_WIDTH, first_line};

/// What a click does.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Only keeps the click from going through a panel.
    Nothing,
    World(usize),
    Language,
    Help,
    Board,
    NewTask,
    /// The project of the new task by its folder: names can be the same.
    Project(Arc<str>),
    /// The agent type of the new task.
    Kind(Option<Arc<str>>),
    /// A click into the text field with this area.
    Field(Rect),
    SendTask,
    /// Take the task handed over last back into the form.
    Restore,
    History,
    /// The history with only these runs.
    Show(Only),
    /// The history of one chat.
    Team(ChatId),
    Filter(Filter),
    Select(ActorId),
    /// Go to the chat where it is open.
    OpenChat(ChatId),
    /// The same for the chat that has waited longest.
    NextWaiting,
    /// Show the last message on a sheet.
    Read(Who),
    /// Open a link of the sheet.
    Link(usize),
    Close,
    Replay(AgentId),
    StopReplay,
    Pause,
    Restart,
    Speed,
    /// Jump to the clicked part of this bar.
    Seek(Rect),
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub area: Rect,
    pub command: Command,
}

/// The part of the window that belongs to the scene.
pub fn scene_area(w: i32, h: i32) -> Rect {
    Rect::new(
        SIDE_WIDTH,
        TOP_HEIGHT,
        w - SIDE_WIDTH,
        h - TOP_HEIGHT - BOTTOM_HEIGHT,
    )
}

pub fn chat_title(chat: &Chat, lang: Lang) -> String {
    if chat.title.is_empty() {
        labels(lang).untitled.to_string()
    } else {
        chat.title.to_string()
    }
}

/// How far the lists are scrolled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scrolls {
    pub projects: i32,
    pub history: i32,
    pub reading: i32,
    pub board: i32,
}

/// A few lines about the thing under the mouse.
struct Tip {
    area: Rect,
    lines: Vec<(String, Color)>,
}

/// Drawing tools shared by the panels.
pub(crate) struct Ui<'a> {
    pub c: &'a mut Canvas,
    pub ink: &'static Ink,
    pub mouse: Option<(i32, i32)>,
    pub hits: Vec<Hit>,
    pub scroll: Scrolls,
    tip: Option<Tip>,
}

/// What the panels give back: places to click and scroll positions within bounds.
pub struct Drawn {
    pub hits: Vec<Hit>,
    pub scroll: Scrolls,
}

impl<'a> Ui<'a> {
    pub fn new(c: &'a mut Canvas, ink: &'static Ink, mouse: Option<(i32, i32)>) -> Self {
        Self {
            c,
            ink,
            mouse,
            hits: Vec::new(),
            scroll: Scrolls::default(),
            tip: None,
        }
    }

    /// Explains this area while the mouse is over it: the first line is the main one.
    pub fn tip(&mut self, area: Rect, lines: impl FnOnce() -> Vec<String>) {
        if self.hot(area) {
            let ink = self.ink;
            let tone = |n| if n == 0 { ink.text } else { ink.dim };
            let lines = lines().into_iter().enumerate();
            let lines = lines.map(|(n, line)| (line, tone(n))).collect();
            self.tip = Some(Tip { area, lines });
        }
    }

    pub fn hot(&self, r: Rect) -> bool {
        self.mouse.is_some_and(|(x, y)| r.contains(x, y))
    }

    pub fn hit(&mut self, area: Rect, command: Command) {
        self.hits.push(Hit { area, command });
    }

    /// A panel with a light upper edge and a dark frame.
    pub fn panel(&mut self, r: Rect) {
        let ink = self.ink;
        self.c.fill(r, ink.panel);
        self.c.frame(r, ink.border);
        self.c.hline(r.x + 1, r.y + 1, r.w - 2, ink.raised);
    }

    /// A panel that lies over the scene: with a shadow, and clicks do not go through.
    pub fn sheet(&mut self, r: Rect) {
        self.c.rect(r.x + 2, r.y + 3, r.w, r.h, alpha(rgb(0), 90));
        self.panel(r);
        self.c.frame(r.inset(1), self.ink.raised);
        self.hit(r, Command::Nothing);
    }

    pub fn button(&mut self, r: Rect, label: &str, on: bool, command: Command) {
        let ink = self.ink;
        let hot = self.hot(r);
        let face = match (on, hot) {
            (true, _) => ink.accent,
            (false, true) => ink.active,
            (false, false) => ink.raised,
        };
        self.c.soft_rect(r, ink.border);
        self.c.soft_rect(Rect::new(r.x, r.y, r.w, r.h - 1), face);
        let shine = if on {
            mix(face, rgb(0xFFFFFF), 90)
        } else {
            ink.shine
        };
        self.c.hline(r.x + 1, r.y, r.w - 2, shine);
        let color = if on { ink.border } else { ink.text };
        let label = font::fit(label, r.w - 6);
        self.c
            .text_center(r.x + r.w / 2, r.y + (r.h - 11) / 2, &label, color);
        self.hit(r, command);
    }

    /// Small dim heading.
    pub fn heading(&mut self, x: i32, y: i32, text: &str) {
        self.c.text(x, y, text, self.ink.dim);
    }

    /// A horizontal bar filled to `part` (0-1).
    pub fn bar(&mut self, r: Rect, part: f32, color: Color) {
        self.c.fill(r, self.ink.border);
        let w = ((r.w - 2) as f32 * part.clamp(0.0, 1.0)).round() as i32;
        self.c.rect(r.x + 1, r.y + 1, w, r.h - 2, color);
        if r.h > 3 {
            self.c
                .rect(r.x + 1, r.y + 1, w, 1, mix(color, rgb(0xFFFFFF), 80));
        }
    }
}

/// Draws all panels.
pub fn draw(c: &mut Canvas, app: &App) -> Drawn {
    let (w, h) = (c.width(), c.height());
    let mut ui = Ui::new(c, app.theme().ink(), app.mouse);
    ui.scroll.history = app.history_scroll;
    let scene = scene_area(w, h);
    top::draw(&mut ui, app, Rect::new(0, 0, w, TOP_HEIGHT));
    side::draw(
        &mut ui,
        app,
        Rect::new(0, TOP_HEIGHT, SIDE_WIDTH, h - TOP_HEIGHT - BOTTOM_HEIGHT),
    );
    let bottom = Rect::new(0, h - BOTTOM_HEIGHT, w, BOTTOM_HEIGHT);
    if app.replay.is_some() {
        replay::draw(&mut ui, app, bottom);
    } else {
        roster::draw(&mut ui, app, bottom);
    }
    match app.panel {
        // The sheet takes the place of the panel it was opened from.
        _ if app.reading.is_some() => {}
        Panel::None | Panel::Result => {}
        Panel::Board => board::draw(&mut ui, app, scene),
        Panel::Task => task::draw(&mut ui, app, scene),
        Panel::Help => help::draw(&mut ui, app, scene),
        Panel::History => history::draw(&mut ui, app, scene),
        Panel::Card => card::draw(&mut ui, app, scene),
    }
    if let Some(sheet) = &app.reading {
        reading::draw(&mut ui, app, sheet, scene);
    }
    around_the_mouse(&mut ui, app, scene);
    let label = labels(app.lang);
    if app.replay.is_some() && app.panel == Panel::None {
        note(&mut ui, label.replay, scene, scene.y + 4);
    }
    if app.is_new_here && app.panel == Panel::None && app.replay.is_none() {
        let text = match app.mode {
            Mode::Live => label.welcome,
            Mode::Demo => label.welcome_demo,
        };
        note(&mut ui, text, scene, scene.y + 4);
    }
    if let Some(tip) = ui.tip.take() {
        explain(&mut ui, &tip, (w, h));
    }
    if let Some((text, _)) = &app.notice {
        // Near what was clicked, but not over it.
        let y = match app.panel {
            _ if app.reading.is_some() => scene.y + 4,
            Panel::Task => scene.bottom() - 51,
            _ => scene.bottom() - 21,
        };
        note(&mut ui, text, scene, y);
    }
    Drawn {
        hits: ui.hits,
        scroll: ui.scroll,
    }
}

/// A line of text on its own small panel over the scene.
fn note(ui: &mut Ui, text: &str, scene: Rect, y: i32) {
    let text = font::fit(text, scene.w - 24);
    let w = font::width(&text) + 18;
    let r = Rect::new(scene.x + (scene.w - w) / 2, y, w, 18);
    ui.c.rect(r.x + 2, r.y + 2, r.w, r.h, alpha(rgb(0), 90));
    ui.panel(r);
    ui.c.frame(r.inset(1), ui.ink.accent);
    ui.c.text(r.x + 9, r.y + 3, &text, ui.ink.text);
}

/// Draws a tip next to the thing it explains, without covering it.
fn explain(ui: &mut Ui, tip: &Tip, (w, h): (i32, i32)) {
    let fitted = |line: &String| font::fit(line, w / 2);
    let lines = tip.lines.iter().map(|(line, color)| (fitted(line), *color));
    let lines: Vec<(String, Color)> = lines.collect();
    let width = lines.iter().map(|(line, _)| font::width(line)).max();
    let (tw, th) = (width.unwrap_or(0) + 12, 11 * lines.len() as i32 + 6);
    let a = tip.area;
    let in_side = a.x < SIDE_WIDTH && a.y >= TOP_HEIGHT && a.bottom() <= h - BOTTOM_HEIGHT;
    let (x, y) = if in_side {
        (SIDE_WIDTH + 2, a.y)
    } else if a.y < TOP_HEIGHT {
        // Not over the left column: it is needed all the time.
        (a.x.max(SIDE_WIDTH + 2), a.bottom() + 3)
    } else if a.y < h / 2 {
        (a.x, a.bottom() + 3)
    } else {
        (a.x, a.y - th - 3)
    };
    let x = x.min(w - tw - 3).max(2);
    let y = y.min(h - th - 3).max(2);
    let r = Rect::new(x, y, tw, th);
    ui.c.rect(r.x + 2, r.y + 2, r.w, r.h, alpha(rgb(0), 90));
    ui.c.fill(r, ui.ink.border);
    ui.c.frame(r, ui.ink.shine);
    for (n, (line, color)) in lines.iter().enumerate() {
        ui.c.text(x + 6, y + 3 + 11 * n as i32, line, *color);
    }
}

/// Names the room under the mouse, the sign over a head and the trouble behind the
/// monster. The caption lies on the floor of the room, over nobody.
fn around_the_mouse(ui: &mut Ui, app: &App, scene: Rect) {
    let house = app.scene();
    let Some((x, y)) = app.mouse.filter(|(x, y)| scene.contains(*x, *y)) else {
        return;
    };
    let label = labels(app.lang);
    let words = app.theme().words(app.lang);
    let covered = ui.hits.iter().any(|h| h.area.contains(x, y));
    let sign = app.sign_under(x, y).and_then(|id| app.guild.chats.get(&id));
    if covered || (sign.is_none() && app.actor_under(x, y).is_some()) {
        return;
    }
    let (left, top) = (x - house.x, y - house.y);
    let place = layout::place_at(left, top);
    let text = match (sign, place) {
        (Some(chat), _) => {
            let what = match chat.state {
                ChatState::Asking => label.sign_waits,
                _ => label.sign_letter,
            };
            let title = chat_title(chat, app.lang);
            format!("{what}: {title}. {}", way_in(app, chat))
        }
        (None, Some(Place::Fight)) if app.fighter().is_some() => {
            let Some(a) = app.fighter() else { return };
            let project = app.view().0.project_of(a.intro.chat);
            let role = words.role(a.intro.role);
            let is_on_it = label.tip_fighter;
            format!("{}: {project}. {role} {is_on_it}", label.tip_fight)
        }
        (None, Some(place)) => {
            let n = Place::ALL.iter().position(|p| *p == place);
            let does = label.places_do[n.unwrap_or(0)];
            format!("{}: {does}", words.place(place))
        }
        (None, None) => return,
    };
    let text = font::fit(&text, house.w - 20);
    let w = font::width(&text) + 12;
    let floor = layout::FLOORS.iter().rev().find(|feet| top <= **feet);
    let floor = floor.copied().unwrap_or(layout::HEIGHT);
    let r = Rect::new(
        (x - w / 2).clamp(house.x + 2, (house.right() - w - 2).max(house.x + 2)),
        house.y + (floor + 1).min(layout::HEIGHT - 13),
        w,
        13,
    );
    ui.c.fill(r, ui.ink.border);
    ui.c.frame(r, ui.ink.shine);
    ui.c.text(r.x + 6, r.y + 1, &text, ui.ink.text);
}

/// What a click on this chat does: not every chat can be opened from here.
pub fn way_in(app: &App, chat: &Chat) -> &'static str {
    let label = labels(app.lang);
    match chat.at.door {
        Door::Background(_) => label.tip_terminal,
        Door::Terminal => label.tip_foreign,
        Door::App(_) | Door::Closed => label.tip_answer,
    }
}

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
use guild_core::event::{AgentId, ChatId};
use guild_core::model::{Chat, Filter};
use guild_core::stage::ActorId;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb};
use guild_gfx::{Canvas, font};
use guild_kit::{Ink, Lang, PANELS};

use crate::app::App;
use crate::args::Panel;
use crate::text::labels;

pub const SIDE_WIDTH: i32 = PANELS.0;
pub const TOP_HEIGHT: i32 = PANELS.1;
pub const BOTTOM_HEIGHT: i32 = PANELS.2;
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

/// Drawing tools shared by the panels.
pub(crate) struct Ui<'a> {
    pub c: &'a mut Canvas,
    pub ink: &'static Ink,
    pub mouse: Option<(i32, i32)>,
    pub hits: Vec<Hit>,
    pub projects_scroll: i32,
    pub history_scroll: i32,
    pub reading_scroll: i32,
    pub board_scroll: i32,
}

/// What the panels give back: places to click and scroll positions within bounds.
pub struct Drawn {
    pub hits: Vec<Hit>,
    pub board_scroll: i32,
    pub projects_scroll: i32,
    pub history_scroll: i32,
    pub reading_scroll: i32,
}

impl Ui<'_> {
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
    let mut ui = Ui {
        c,
        ink: app.theme().ink(),
        mouse: app.mouse,
        hits: Vec::new(),
        projects_scroll: 0,
        history_scroll: app.history_scroll,
        reading_scroll: 0,
        board_scroll: 0,
    };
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
    if let Some((text, _)) = &app.notice {
        notice(&mut ui, text, scene);
    }
    Drawn {
        hits: ui.hits,
        projects_scroll: ui.projects_scroll,
        history_scroll: ui.history_scroll,
        reading_scroll: ui.reading_scroll,
        board_scroll: ui.board_scroll,
    }
}

/// A short message over the scene.
fn notice(ui: &mut Ui, text: &str, scene: Rect) {
    let text = font::fit(text, scene.w - 40);
    let w = font::width(&text) + 18;
    let r = Rect::new(scene.x + (scene.w - w) / 2, scene.bottom() - 26, w, 18);
    ui.c.rect(r.x + 2, r.y + 2, r.w, r.h, alpha(rgb(0), 90));
    ui.panel(r);
    ui.c.frame(r.inset(1), ui.ink.accent);
    ui.c.text(r.x + 9, r.y + 3, &text, ui.ink.text);
}

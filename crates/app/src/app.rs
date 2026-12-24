//! State of the application, its input, and one `render`. No window, no threads.

use std::collections::BTreeSet;
use std::sync::Arc;

use guild_claude::Who;
use guild_core::event::{AgentId, ChatId, ChatState, Door, Event, EventKind, Millis, Role};
use guild_core::layout;
use guild_core::model::{Agent, Chat, Filter, Guild, ProjectRow};
use guild_core::stage::{ActorId, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, alpha, rgb};
use guild_kit::scene::{Marks, Painter, actor_at, sign_at};
use guild_kit::{Lang, World};

use crate::args::Panel;
use crate::edit::{Move, TextField};
use crate::feed::Order;
use crate::memory::Trouble;
use crate::open::{Problem, Target};
use crate::report::{Link, Report, Tone};
use crate::text::labels;
use crate::ui::{self, Command, Hit};

/// The smallest canvas the panels fit on.
pub const MIN_SIZE: (i32, i32) = (640, 360);

const HOUR: Millis = 3_600_000;
/// "The day" is always the last 24 hours: the work of the night is there in the morning.
const DAY: Millis = 24 * HOUR;
/// Runs older than this are let go of.
const MEMORY: Millis = 36 * HOUR;
const DEMO_MEMORY: Millis = 9 * HOUR;
/// How often old runs are looked for.
const TIDY: Millis = HOUR / 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Live,
    Demo,
}

/// Which runs the history shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Only {
    #[default]
    All,
    Working,
    Done,
    /// Everything that did not end well.
    Failed,
    /// All, those that took the most time first.
    Longest,
    /// All, those that took the most tokens first.
    Costly,
}

/// How often the picture has to change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// One world turns into the other.
    Smooth,
    /// Somebody walks or something happens.
    Lively,
    /// People work at their places.
    Calm,
    /// Nobody is here.
    Quiet,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    Move(i32, i32),
    Leave,
    Click(i32, i32),
    /// Lines, positive is up.
    Wheel(f32),
    Key(Key),
    /// Typed or pasted into the open form.
    Text(String),
    Edit(Edit),
}

/// Keys of the text field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Go(Move),
    Backspace,
    Delete,
    DeleteWord,
    /// Ctrl+Enter.
    Send,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    World,
    Help,
    Board,
    NewTask,
    History,
    Language,
    Escape,
    Waiting,
    Pause,
    Up,
    Down,
}

/// What the host has to do after an input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// Fetch this; the answer comes to [`App::play`] or [`App::read`].
    Order(Order),
    /// Open this outside of the window.
    Open(Target),
}

/// Names and folders of projects, and agent types with the number of their runs.
type TaskLists = (Vec<(Arc<str>, Arc<str>)>, Vec<Arc<str>>);

/// The task that is being written. It stays while the app runs, also when the form is closed.
#[derive(Default)]
pub struct TaskForm {
    pub field: TextField,
    /// Folder of the project.
    pub project: Option<Arc<str>>,
    /// Agent type; `None` leaves the choice to the chat.
    pub kind: Option<Arc<str>>,
}

/// The sheet with somebody's last message.
pub struct Reading {
    pub who: Who,
    /// `None` while it is being fetched.
    pub report: Option<Report>,
    pub lines: Vec<(Tone, String)>,
    pub scroll: i32,
}

/// A finished run shown again from its events.
pub struct Replay {
    pub agent: AgentId,
    events: Vec<Event>,
    next: usize,
    pub guild: Guild,
    pub stage: Stage,
    /// Moment of the run on screen.
    pub clock: f64,
    pub from: Millis,
    pub to: Millis,
    pub speed: f32,
    pub paused: bool,
    /// Extra seconds after the last event, for the hand-over and the way out.
    tail: f32,
}

/// How long one world wipes away the other.
const WIPE: f32 = 0.7;

/// How long a short message stays.
const NOTICE: f32 = 5.0;
/// The same for one that comes by itself: nobody waits for it.
const UNASKED: f32 = 15.0;

/// The list of projects keeps its order while the mouse moves over it, and for so long after.
const HELD: Millis = 5_000;

const REPLAY_TAIL: f32 = 16.0;
pub const SPEEDS: [f32; 7] = [1.0, 2.0, 5.0, 10.0, 20.0, 60.0, 180.0];

impl Replay {
    fn new(agent: AgentId, events: Vec<Event>) -> Option<Self> {
        let is_run = |e: &&Event| !matches!(e.kind, EventKind::Chat { .. });
        let from = events.iter().filter(is_run).map(|e| e.at).min()?;
        let to = events.iter().map(|e| e.at).max()?;
        // About 40 seconds for the whole run, whatever its length.
        let wanted = (to - from) as f32 / 40_000.0;
        let speed = SPEEDS
            .into_iter()
            .find(|s| *s >= wanted)
            .unwrap_or(SPEEDS[SPEEDS.len() - 1]);
        let mut replay = Self {
            agent,
            events,
            next: 0,
            guild: Guild::new(),
            stage: Stage::new(),
            clock: from as f64,
            from,
            to,
            speed,
            paused: false,
            tail: 0.0,
        };
        replay.jump(from);
        Some(replay)
    }

    /// Rebuilds everything for another moment of the run.
    pub fn jump(&mut self, at: Millis) {
        self.guild = Guild::new();
        self.stage = Stage::new();
        self.next = 0;
        self.clock = at.clamp(self.from, self.to) as f64;
        self.tail = 0.0;
        self.feed();
        if at > self.from {
            self.stage.snap(&self.guild, &Filter::All);
        } else {
            self.stage.sync(&self.guild, &Filter::All);
        }
    }

    fn feed(&mut self) -> bool {
        let before = self.next;
        while let Some(e) = self.events.get(self.next) {
            if e.at as f64 > self.clock {
                break;
            }
            self.guild.apply(e);
            self.next += 1;
        }
        self.next != before
    }

    pub fn is_over(&self) -> bool {
        self.clock >= self.to as f64 && self.tail >= REPLAY_TAIL
    }

    /// The run has ended; people still walk home.
    pub fn is_at_end(&self) -> bool {
        self.clock >= self.to as f64
    }

    fn update(&mut self, dt: f32) {
        // After sleep or a hidden window it goes on from where it was.
        let dt = dt.min(0.25);
        if self.paused || self.is_over() {
            return;
        }
        if self.clock >= self.to as f64 {
            self.tail += dt;
        }
        self.clock = (self.clock + f64::from(dt * self.speed) * 1000.0).min(self.to as f64);
        if self.feed() {
            self.stage.sync(&self.guild, &Filter::All);
        }
        // People walk faster in a fast replay, but still walk.
        self.stage.tick(dt * self.speed.clamp(1.0, 2.5));
        self.stage.sync(&self.guild, &Filter::All);
    }

    /// 0 at the beginning, 1 at the end.
    pub fn progress(&self) -> f32 {
        let whole = (self.to - self.from).max(1) as f64;
        ((self.clock - self.from as f64) / whole) as f32
    }
}

pub struct App {
    pub mode: Mode,
    pub guild: Guild,
    pub stage: Stage,
    pub replay: Option<Replay>,
    pub filter: Filter,
    pub lang: Lang,
    pub world: usize,
    pub panel: Panel,
    pub selected: Option<ActorId>,
    /// The card is on the left side of the scene.
    pub card_left: bool,
    pub history_scroll: i32,
    pub projects_scroll: i32,
    pub board_scroll: i32,
    /// Which runs the history shows.
    pub only: Only,
    /// Where a card or a form was opened from: Esc leads back there.
    back: Panel,
    /// The filter to return to after the history of one chat.
    before_team: Option<Filter>,
    /// Nothing was clicked yet: a line says what this is.
    pub is_new_here: bool,
    /// Chats that answered while the app was open and were not opened from here.
    news: BTreeSet<ChatId>,
    /// When the app was started.
    started: Millis,
    /// Names of the projects in the order of the list.
    order: Vec<Arc<str>>,
    /// The latest runs in the order of the list, and the filter they passed.
    latest: Vec<AgentId>,
    listed: Filter,
    /// When the mouse moved last.
    moved: Millis,
    /// The project in view when the form was opened last.
    form_view: Option<Arc<str>>,
    /// Projects and agent types of the form, as they were when it was opened.
    pub task_lists: TaskLists,
    pub now: Millis,
    /// Local time zone.
    pub offset: Millis,
    /// Bytes of old records still to be read.
    pub backlog: u64,
    /// No transcripts on this computer.
    pub no_home: bool,
    /// The reading thread is gone.
    pub lost: bool,
    /// The run whose replay is being loaded.
    pub loading: Option<AgentId>,
    /// The run whose replay could not be loaded.
    pub no_replay: Option<AgentId>,
    pub mouse: Option<(i32, i32)>,
    pub reading: Option<Reading>,
    pub task: TaskForm,
    /// The task handed over last: it can be taken back into the form.
    pub sent: Option<TaskForm>,
    /// The chat the key for waiting chats opened last.
    visited: Option<ChatId>,
    /// A short message at the bottom and the seconds it has left.
    pub notice: Option<(String, f32)>,
    worlds: [&'static dyn World; 2],
    painters: [Option<Painter>; 2],
    /// Everything around the scene, kept until the size or the world changes.
    base: Option<(usize, Canvas)>,
    hits: Vec<Hit>,
    scene: Rect,
    /// Size of the last picture.
    size: (i32, i32),
    /// The old world's picture and the time since it began to go.
    wipe: Option<(Canvas, f32)>,
}

impl App {
    pub fn new(mode: Mode, world: usize, lang: Lang, now: Millis, offset: Millis) -> Self {
        static OFFICE: guild_office::Office = guild_office::Office;
        static DND: guild_dnd::Dnd = guild_dnd::Dnd;
        Self {
            mode,
            guild: Guild::new(),
            stage: Stage::new(),
            replay: None,
            filter: Filter::All,
            lang,
            world: world.min(1),
            panel: Panel::None,
            selected: None,
            card_left: false,
            history_scroll: 0,
            projects_scroll: 0,
            board_scroll: 0,
            only: Only::All,
            back: Panel::None,
            before_team: None,
            is_new_here: false,
            news: BTreeSet::new(),
            started: now,
            order: Vec::new(),
            latest: Vec::new(),
            listed: Filter::All,
            moved: 0,
            form_view: None,
            task_lists: TaskLists::default(),
            now,
            offset,
            backlog: 0,
            no_home: false,
            lost: false,
            loading: None,
            no_replay: None,
            mouse: None,
            reading: None,
            task: TaskForm::default(),
            sent: None,
            visited: None,
            notice: None,
            worlds: [&OFFICE, &DND],
            painters: [None, None],
            base: None,
            hits: Vec::new(),
            scene: Rect::default(),
            size: MIN_SIZE,
            wipe: None,
        }
    }

    pub fn theme(&self) -> &'static dyn World {
        self.worlds[self.world]
    }

    pub fn themes(&self) -> [&'static dyn World; 2] {
        self.worlds
    }

    /// Beginning of the time that counters and lists cover.
    pub fn since(&self) -> Millis {
        self.now - DAY
    }

    /// State and stage on screen: the replay's or the live ones.
    pub fn view(&self) -> (&Guild, &Stage) {
        match &self.replay {
            Some(r) => (&r.guild, &r.stage),
            None => (&self.guild, &self.stage),
        }
    }

    /// Time on screen: the replay's or the real one.
    pub fn view_now(&self) -> Millis {
        self.replay.as_ref().map_or(self.now, |r| r.clock as Millis)
    }

    /// Takes the first events and puts everybody to their places at once.
    pub fn begin(&mut self, events: &[Event]) {
        for e in events {
            self.guild.apply(e);
        }
        self.stage.snap(&self.guild, &self.filter);
    }

    /// Moves time by `dt` seconds of stage time and takes new events.
    pub fn update(&mut self, now: Millis, dt: f32, events: &[Event]) {
        let before = self.now;
        self.now = now;
        // The demo starts hundreds of agents an hour.
        let memory = match self.mode {
            Mode::Live => MEMORY,
            Mode::Demo => DEMO_MEMORY,
        };
        if now / TIDY != before / TIDY {
            self.guild.forget(now - memory);
        }
        for e in events {
            self.watch_answers(e);
            self.guild.apply(e);
        }
        if let Some(replay) = &mut self.replay {
            replay.update(dt);
        }
        if let Some((_, age)) = &mut self.wipe {
            *age += dt;
        }
        if let Some((_, left)) = &mut self.notice {
            *left -= dt;
        }
        self.notice.take_if(|(_, left)| *left <= 0.0);
        self.wipe.take_if(|(_, age)| *age >= WIPE);
        self.stage.sync(&self.guild, &self.filter);
        self.stage.tick(dt);
        if self.replay.is_none()
            && let Some(id) = self.selected
            && !knows(&self.guild, id)
        {
            self.selected = None;
        }
    }

    /// Remembers who finished while the app was open. Called before the event is applied.
    fn watch_answers(&mut self, event: &Event) {
        let EventKind::ChatState { chat, state } = &event.kind else {
            return;
        };
        let was_busy = |c: &Chat| matches!(c.state, ChatState::Busy | ChatState::Asking);
        if *state != ChatState::Idle {
            self.news.remove(chat);
        } else if event.at >= self.started && self.guild.chats.get(chat).is_some_and(was_busy) {
            self.news.insert(*chat);
        }
    }

    /// The chat answered while the app was open, and nobody has looked yet.
    pub fn is_news(&self, chat: ChatId) -> bool {
        self.news.contains(&chat)
    }

    /// The chat that waits longest; one that can be opened from here comes first.
    pub fn first_waiting(&self) -> Option<&Chat> {
        let shut = |c: &&Chat| matches!(c.at.door, Door::Terminal | Door::Closed);
        let waiting = self.guild.waiting();
        waiting.into_iter().min_by_key(|c| (shut(c), c.since))
    }

    /// Main chats at work.
    pub fn busy_chats(&self) -> usize {
        let chats = self.guild.chats.values();
        chats.filter(|c| c.state == ChatState::Busy).count()
    }

    /// Whoever repairs the failed check that let the monster out.
    pub fn fighter(&self) -> Option<&Agent> {
        let (guild, stage) = self.view();
        let mut troubled = guild
            .agents
            .values()
            .filter(|a| a.in_trouble && a.is_working());
        troubled.find(|a| stage.actor(ActorId::Worker(a.id)).is_some())
    }

    /// Projects of the list on the left, in an order that does not change under the mouse.
    pub fn projects(&self) -> Vec<ProjectRow> {
        let mut rows = self.guild.projects(self.since());
        let place = |name: &Arc<str>| self.order.iter().position(|n| n == name);
        rows.sort_by_key(|p| place(&p.name).unwrap_or(usize::MAX));
        rows
    }

    /// The latest arrivals and ends, newest first, just as steady.
    pub fn latest(&self) -> impl Iterator<Item = &Agent> {
        self.latest
            .iter()
            .filter_map(|id| self.guild.agents.get(id))
    }

    fn settle_lists(&mut self) {
        // What was touched in the last hour comes first: that seldom changes.
        let lately = self.now - HOUR;
        let chats = self.guild.chats.values();
        let touched = chats.filter(|c| c.seen >= lately || c.state == ChatState::Busy);
        let fresh: BTreeSet<Arc<str>> = touched.map(|c| c.project.clone()).collect();
        let over = self.mouse.is_some_and(|(x, _)| x < ui::SIDE_WIDTH);
        let is_free = !over || self.now - self.moved > HELD;
        if is_free {
            let mut rows = self.guild.projects(self.since());
            rows.sort_by_key(|p| (!fresh.contains(&p.name), p.name.clone()));
            self.order = rows.into_iter().map(|p| p.name).collect();
        }
        if is_free || self.listed != self.filter {
            let when = |a: &Agent| a.ended.map_or(a.started, |(at, _)| at);
            let mut last: Vec<&Agent> = self.guild.visible(&self.filter, self.since()).collect();
            last.sort_by_key(|a| (std::cmp::Reverse(when(a)), a.id));
            self.latest = last.iter().take(ui::MOST_NEWS).map(|a| a.id).collect();
            self.listed = self.filter.clone();
        }
    }

    /// Starts a replay; without events tells that it cannot be shown.
    pub fn play(&mut self, agent: AgentId, events: Vec<Event>) {
        if self.loading != Some(agent) {
            // Asked for something else in the meantime.
            return;
        }
        self.loading = None;
        self.replay = Replay::new(agent, events);
        self.no_replay = self.replay.is_none().then_some(agent);
        if self.replay.is_some() {
            self.selected = Some(ActorId::Worker(agent));
            self.panel = Panel::None;
            self.back = Panel::None;
        }
    }

    pub fn pace(&self) -> Pace {
        if self.wipe.is_some() {
            return Pace::Smooth;
        }
        let (_, stage) = self.view();
        if self
            .replay
            .as_ref()
            .is_some_and(|r| r.paused || r.is_over())
        {
            Pace::Quiet
        } else if stage.is_lively() || self.replay.is_some() {
            Pace::Lively
        } else if self.is_typing()
            || stage
                .actors
                .iter()
                .any(|a| a.place != layout::Place::Rest || a.asking)
        {
            Pace::Calm
        } else {
            Pace::Quiet
        }
    }

    pub fn input(&mut self, input: Input) -> Option<Request> {
        match input {
            Input::Move(x, y) => {
                self.mouse = Some((x, y));
                self.moved = self.now;
            }
            Input::Leave => self.mouse = None,
            Input::Click(x, y) => {
                self.mouse = Some((x, y));
                self.is_new_here = false;
                let hit = self.hits.iter().rev().find(|h| h.area.contains(x, y));
                if let Some(command) = hit.map(|h| h.command.clone()) {
                    return self.command(command, x);
                }
                if let Some(id) = self.sign_under(x, y) {
                    return self.command(Command::OpenChat(id), x);
                }
                let picked = self.actor_under(x, y);
                if picked.is_none() && self.is_wall_board(x, y) {
                    return self.command(Command::Board, x);
                }
                self.back = Panel::None;
                self.select(picked.or_else(|| self.trouble_under(x, y)));
            }
            Input::Wheel(lines) => {
                let step = (-lines * 26.0) as i32;
                if let Some(reading) = &mut self.reading {
                    reading.scroll = (reading.scroll + step).max(0);
                    return None;
                }
                if self.panel == Panel::Board {
                    self.board_scroll = (self.board_scroll + step).max(0);
                } else if self.panel == Panel::History
                    && self.mouse.is_some_and(|(x, _)| x >= ui::SIDE_WIDTH)
                {
                    self.history_scroll = (self.history_scroll + step).max(0);
                } else {
                    self.projects_scroll = (self.projects_scroll + step).max(0);
                }
            }
            Input::Text(text) => {
                if self.is_typing() && !self.task.field.insert(&text) {
                    self.say(labels(self.lang).too_long);
                }
            }
            Input::Edit(edit) if self.is_typing() => {
                let field = &mut self.task.field;
                match edit {
                    Edit::Go(step) => field.go(step, ui::FIELD_WIDTH),
                    Edit::Backspace => field.backspace(),
                    Edit::Delete => field.delete(),
                    Edit::DeleteWord => field.delete_word(),
                    Edit::Send => return self.command(Command::SendTask, 0),
                }
            }
            Input::Edit(_) => {}
            Input::Key(key) => {
                self.is_new_here = false;
                let command = match key {
                    Key::World => Command::World(1 - self.world),
                    Key::Help => Command::Help,
                    Key::Board => Command::Board,
                    Key::NewTask => Command::NewTask,
                    Key::History => Command::History,
                    Key::Language => Command::Language,
                    Key::Escape => Command::Close,
                    Key::Waiting => Command::NextWaiting,
                    Key::Pause => Command::Pause,
                    Key::Up => return self.input(Input::Wheel(1.0)),
                    Key::Down => return self.input(Input::Wheel(-1.0)),
                };
                return self.command(command, 0);
            }
        }
        None
    }

    /// Does what a click on something would do.
    pub fn act(&mut self, command: Command) -> Option<Request> {
        self.command(command, 0)
    }

    fn command(&mut self, command: Command, x: i32) -> Option<Request> {
        match command {
            Command::Nothing => {}
            Command::World(n) => {
                if self.world != n.min(1) {
                    self.wipe = None;
                    let mut old = Canvas::new(self.size.0, self.size.1);
                    self.render(&mut old);
                    self.wipe = Some((old, 0.0));
                    self.world = n.min(1);
                }
            }
            Command::Language => {
                self.lang = match self.lang {
                    Lang::Ru => Lang::En,
                    Lang::En => Lang::Ru,
                }
            }
            Command::Help => {
                self.leave_lists();
                self.panel = match self.panel {
                    Panel::Help => Panel::None,
                    _ => Panel::Help,
                };
            }
            Command::Board => {
                self.leave_lists();
                self.panel = match self.panel {
                    Panel::Board => Panel::None,
                    _ => Panel::Board,
                };
            }
            Command::NewTask => {
                self.reading = None;
                self.loading = None;
                self.back = match self.panel {
                    Panel::Board => Panel::Board,
                    _ => Panel::None,
                };
                self.panel = Panel::Task;
                self.list_choices();
                // The project in view; else the one of the draft, or the one used last.
                let folders = &self.task_lists.0;
                let open = self.open_project();
                let mine = folders.iter().find(|(name, _)| Some(name) == open.as_ref());
                let latest = self.guild.folders();
                // Another project was chosen on the left since the form was open last.
                let is_other = open.is_some() && open != self.form_view;
                let folder = match &self.task.project {
                    Some(_) if !is_other => None,
                    _ => mine.or(latest.first()),
                };
                if let Some((_, folder)) = folder {
                    self.task.project = Some(folder.clone());
                }
                self.form_view = open;
            }
            Command::Project(folder) => self.task.project = Some(folder),
            Command::Kind(kind) => self.task.kind = kind,
            Command::Field(area) => {
                let y = self.mouse.map_or(0, |(_, y)| y);
                let line = ((y - area.y) / ui::FIELD_LINE).max(0) as usize;
                let first = ui::first_line(&self.task.field);
                self.task
                    .field
                    .click(first + line, x - area.x, ui::FIELD_WIDTH);
            }
            Command::Restore => {
                if let Some(sent) = self.sent.take() {
                    self.task = sent;
                }
            }
            Command::SendTask => return self.send_task(),
            Command::History => {
                self.leave_lists();
                self.only = Only::All;
                self.panel = match self.panel {
                    Panel::History => Panel::None,
                    _ => Panel::History,
                };
                self.history_scroll = 0;
            }
            Command::Show(only) => {
                self.back = Panel::None;
                self.only = only;
                self.reading = None;
                self.panel = Panel::History;
                self.history_scroll = 0;
            }
            Command::Team(chat) => {
                self.before_team.get_or_insert(self.filter.clone());
                self.set_filter(Filter::Chat(chat));
                return self.command(Command::Show(Only::All), x);
            }
            Command::Filter(filter) => {
                self.replay = None;
                self.before_team = None;
                let chat = match filter {
                    Filter::Chat(id) => Some(ActorId::Lead(id)),
                    _ => None,
                };
                self.set_filter(filter);
                // The card of the chat has the way to it.
                if chat.is_some() {
                    self.panel = Panel::None;
                    self.back = Panel::None;
                    self.select(chat);
                }
            }
            Command::Select(id) => self.select(Some(id)),
            Command::OpenChat(id) => {
                self.news.remove(&id);
                let door = self.guild.chats.get(&id).map(|c| c.at.door.clone());
                return self.leave(Target::Chat(door.unwrap_or_default()));
            }
            Command::NextWaiting => {
                // One after another; those in foreign terminals cannot be opened.
                let ids: Vec<ChatId> = self
                    .guild
                    .waiting()
                    .iter()
                    .filter(|c| !matches!(c.at.door, Door::Terminal | Door::Closed))
                    .map(|c| c.id)
                    .collect();
                let last = ids.iter().position(|id| Some(*id) == self.visited);
                let next = last.map_or(0, |n| (n + 1) % ids.len());
                match ids.get(next) {
                    Some(id) => {
                        self.visited = Some(*id);
                        return self.command(Command::OpenChat(*id), x);
                    }
                    None if self.guild.waiting().is_empty() => {}
                    None => self.say(labels(self.lang).in_terminal),
                }
            }
            Command::Read(who) => {
                if let Who::Chat(id) = who {
                    self.news.remove(&id);
                }
                self.reading = Some(Reading {
                    who,
                    report: None,
                    lines: Vec::new(),
                    scroll: 0,
                });
                let chat = match who {
                    Who::Agent(id) => self.guild.agents.get(&id).map(|a| a.intro.chat),
                    Who::Chat(id) => Some(id),
                };
                let folder = chat
                    .and_then(|c| self.guild.chats.get(&c))
                    .map(|c| c.at.folder.clone());
                let order = Order::Said(who, folder.unwrap_or_default());
                return Some(Request::Order(order));
            }
            Command::Link(n) => {
                let links = self.reading.as_ref().and_then(|r| r.report.as_ref());
                let target = match links.and_then(|r| r.links.get(n)) {
                    Some(Link::Web { url, .. }) => Target::Web(url.clone()),
                    Some(Link::File { path, .. }) => Target::File(path.clone()),
                    None => return None,
                };
                return self.leave(target);
            }
            Command::Close if self.reading.is_some() => self.reading = None,
            Command::Close => {
                if self.panel != Panel::None {
                    self.loading = None;
                    self.panel = std::mem::take(&mut self.back);
                    self.selected = None;
                    if self.panel == Panel::None {
                        self.leave_lists();
                    }
                } else if self.replay.is_some() {
                    self.replay = None;
                    self.selected = None;
                }
            }
            Command::StopReplay => {
                self.replay = None;
                self.selected = None;
                self.panel = Panel::None;
                self.back = Panel::None;
            }
            Command::Replay(agent) => {
                self.loading = Some(agent);
                return Some(Request::Order(Order::Replay(agent)));
            }
            Command::Pause => {
                if let Some(r) = &mut self.replay {
                    if r.is_at_end() {
                        r.jump(r.from);
                    } else {
                        r.paused = !r.paused;
                    }
                }
            }
            Command::Restart => {
                if let Some(r) = &mut self.replay {
                    r.paused = false;
                    r.jump(r.from);
                }
            }
            Command::Speed => {
                if let Some(r) = &mut self.replay {
                    let next = SPEEDS.iter().position(|s| *s > r.speed).unwrap_or(0);
                    r.speed = SPEEDS[next];
                }
            }
            Command::Seek(bar) => {
                if let Some(r) = &mut self.replay {
                    let part = f64::from(x - bar.x) / f64::from(bar.w.max(1));
                    r.jump(r.from + ((r.to - r.from) as f64 * part) as Millis);
                }
            }
        }
        None
    }

    /// Before another panel opens: nothing stays over it, and Esc closes it.
    fn leave_lists(&mut self) {
        self.reading = None;
        self.back = Panel::None;
        if let Some(filter) = self.before_team.take() {
            self.set_filter(filter);
        }
    }

    /// Projects and agent types for the form, in an order that is the same next time.
    fn list_choices(&mut self) {
        let mut folders = self.guild.folders();
        folders.truncate(ui::MOST_CHOICES);
        folders.sort();
        let kinds = self.guild.kinds().into_iter().map(|(name, _)| name);
        let mut kinds: Vec<Arc<str>> = kinds.take(ui::MOST_KINDS).collect();
        // The usual one first, the others by role.
        if let Some(rest) = kinds.get_mut(1..) {
            rest.sort_by_key(|name| (Role::from_type(name, None).index(), name.clone()));
        }
        self.task_lists = (folders, kinds);
    }

    /// Keys go into the text field now.
    pub fn is_typing(&self) -> bool {
        self.panel == Panel::Task && self.reading.is_none()
    }

    /// The form can be sent: there is a text and a project.
    pub fn is_task_ready(&self) -> bool {
        !self.task.field.is_blank() && self.task.project.is_some()
    }

    fn send_task(&mut self) -> Option<Request> {
        if !self.is_task_ready() {
            let label = labels(self.lang);
            self.say(match self.task.project {
                None => label.choose_project,
                Some(_) => label.write_first,
            });
            return None;
        }
        let folder = self.task.project.as_ref()?.to_string();
        let words = self.task.field.text().trim();
        let text = match &self.task.kind {
            Some(kind) => format!("{} `{kind}`:\n\n{words}", labels(self.lang).delegate),
            None => words.to_string(),
        };
        self.leave(Target::NewChat { folder, text })
    }

    /// Something was opened outside. Only now a task that was handed over leaves the form.
    pub fn opened(&mut self, target: &Target) {
        if matches!(target, Target::NewChat { .. }) {
            // The next one is often for the same project.
            let next = TaskForm {
                project: self.task.project.clone(),
                ..TaskForm::default()
            };
            self.sent = Some(std::mem::replace(&mut self.task, next));
            self.panel = Panel::None;
            self.back = Panel::None;
            self.say(labels(self.lang).sent_note);
        }
    }

    /// The form with a made-up task, for pictures.
    pub fn fill_demo_task(&mut self) {
        self.command(Command::NewTask, 0);
        self.task.kind = Some("reader".into());
        self.task.field = TextField::new(match self.lang {
            Lang::Ru => {
                "Прочитай отзывы за декабрь и выпиши пять частых просьб.\nК каждой добавь пример."
            }
            Lang::En => {
                "Read the reviews of December and list the five most frequent wishes.\nAdd an example to each."
            }
        });
    }

    /// Something is to be opened outside. The demo has nothing real to open.
    fn leave(&mut self, target: Target) -> Option<Request> {
        let label = labels(self.lang);
        if self.mode == Mode::Demo {
            self.say(match target {
                Target::Chat(_) => label.demo_chat,
                Target::NewChat { .. } => label.demo_task,
                Target::Web(_) | Target::File(_) => label.demo_link,
            });
            return None;
        }
        let closed = match target {
            Target::Chat(Door::Terminal) => Some(label.in_terminal),
            Target::Chat(Door::Closed) => Some(label.is_closed),
            _ => None,
        };
        if let Some(why) = closed {
            self.say(why);
            return None;
        }
        Some(Request::Open(target))
    }

    /// Something could not be opened.
    pub fn failed(&mut self, problem: &Problem) {
        let label = labels(self.lang);
        match problem {
            Problem::FolderGone => self.say(label.folder_gone),
            Problem::NoClaude => self.say(label.no_program),
            Problem::Other(why) => self.say(&format!("{}: {why}", label.not_opened)),
        }
    }

    /// Tells that something will not be remembered.
    pub fn forgets(&mut self, trouble: Trouble) {
        let label = labels(self.lang);
        let text = match trouble {
            Trouble::Damaged => label.memory_damaged,
            Trouble::Later => label.memory_later,
            Trouble::NoAccess => label.memory_shut,
        };
        self.notice = Some((text.to_string(), UNASKED));
    }

    /// Shows a short message for a few seconds.
    pub fn say(&mut self, text: &str) {
        self.notice = Some((text.to_string(), NOTICE));
    }

    /// The sheet with somebody's last message at once, for pictures.
    pub fn show_result(&mut self, who: Who, report: Report) {
        self.command(Command::Read(who), 0);
        self.read(who, Some(report));
    }

    /// The answer to a request to read; ignored when the sheet was closed meanwhile.
    pub fn read(&mut self, who: Who, report: Option<Report>) {
        let label = labels(self.lang);
        if let Some(reading) = self.reading.as_mut().filter(|r| r.who == who) {
            let report = report.unwrap_or_else(|| Report {
                text: label.nothing_said.to_string(),
                links: Vec::new(),
            });
            reading.lines = report.lines(ui::READING_WIDTH);
            reading.report = Some(report);
        }
    }

    pub fn set_filter(&mut self, filter: Filter) {
        if self.filter != filter {
            self.filter = filter;
            self.stage.snap(&self.guild, &self.filter);
        }
    }

    pub fn select(&mut self, id: Option<ActorId>) {
        self.loading = None;
        self.reading = None;
        if id.is_some() && matches!(self.panel, Panel::History | Panel::Board) {
            self.back = self.panel.clone();
        }
        if let (Some(replay), Some(id)) = (&self.replay, id)
            && !knows(&replay.guild, id)
        {
            // Somebody from the news or the history: back to the present.
            self.replay = None;
        }
        self.selected = id;
        match id {
            Some(id) => {
                // The card opens on the side where the actor is not.
                let x = self.view().1.actor(id).map_or(0.0, |a| a.x);
                self.card_left = x > layout::WIDTH as f32 / 2.0;
                self.panel = Panel::Card;
            }
            None if self.panel == Panel::Card => self.panel = Panel::None,
            None => {}
        }
    }

    /// The board on the wall of the middle floor.
    fn is_wall_board(&self, x: i32, y: i32) -> bool {
        let area = layout::WALL_BOARD;
        area.contains(&(x - self.scene.x, y - self.scene.y))
    }

    /// Where the house is drawn.
    pub fn scene(&self) -> Rect {
        self.scene
    }

    /// The chat whose sign over the head is at this point: a raised hand or a letter.
    pub fn sign_under(&self, x: i32, y: i32) -> Option<ChatId> {
        let news = |id| self.replay.is_none() && self.is_news(id);
        let at = (x - self.scene.x, y - self.scene.y);
        let inside = self.scene.contains(x, y);
        inside.then(|| sign_at(self.view().1, &news, at)).flatten()
    }

    /// Whoever fights the monster, when the mouse is on it.
    fn trouble_under(&self, x: i32, y: i32) -> Option<ActorId> {
        let place = layout::place_at(x - self.scene.x, y - self.scene.y);
        let here = self.scene.contains(x, y) && place == Some(layout::Place::Fight);
        let fighter = here.then(|| self.fighter()).flatten()?;
        Some(ActorId::Worker(fighter.id))
    }

    pub fn actor_under(&self, x: i32, y: i32) -> Option<ActorId> {
        if !self.scene.contains(x, y) {
            return None;
        }
        actor_at(self.view().1, x - self.scene.x, y - self.scene.y)
    }

    /// Where a command can be clicked now, for tests.
    pub fn places(&self, command: &Command) -> Vec<Rect> {
        let same = |h: &&Hit| h.command == *command;
        self.hits.iter().filter(same).map(|h| h.area).collect()
    }

    /// A click at this point would do something.
    pub fn is_clickable(&self, x: i32, y: i32) -> bool {
        match self.hits.iter().rev().find(|h| h.area.contains(x, y)) {
            Some(hit) => hit.command != Command::Nothing,
            None => {
                self.sign_under(x, y).is_some()
                    || self.actor_under(x, y).is_some()
                    || self.trouble_under(x, y).is_some()
                    || self.is_wall_board(x, y)
            }
        }
    }

    /// Short text for the name tag over an actor.
    fn label(&self, id: ActorId) -> String {
        let (guild, _) = self.view();
        match id {
            ActorId::Lead(c) => guild
                .chats
                .get(&c)
                .map_or(String::new(), |c| ui::chat_title(c, self.lang)),
            ActorId::Worker(a) => guild
                .agents
                .get(&a)
                .map_or(String::new(), |a| a.intro.task.to_string()),
        }
    }

    /// Draws everything. The canvas must be at least [`MIN_SIZE`].
    pub fn render(&mut self, c: &mut Canvas) {
        let area = ui::scene_area(c.width(), c.height());
        self.scene = Rect::new(
            area.x + (area.w - layout::WIDTH) / 2,
            area.y + (area.h - layout::HEIGHT) / 2,
            layout::WIDTH,
            layout::HEIGHT,
        );
        let theme = self.theme();
        let fresh = self.base.as_ref().is_some_and(|(world, base)| {
            *world == self.world && (base.width(), base.height()) == (c.width(), c.height())
        });
        if !fresh {
            let mut base = Canvas::new(c.width(), c.height());
            base.clear(theme.ink().back);
            theme.paint_around(&mut base, self.scene);
            self.base = Some((self.world, base));
        }
        if let Some((_, base)) = &self.base {
            c.blit_opaque(base, 0, 0);
        }

        // A line of a list points at its owner, the scene at whoever is under the mouse.
        let hover = self.mouse.and_then(|(x, y)| {
            match self.hits.iter().rev().find(|h| h.area.contains(x, y)) {
                Some(Hit {
                    command: Command::Select(id),
                    ..
                }) => Some(*id),
                Some(_) => None,
                None => self.actor_under(x, y),
            }
        });
        let news = match self.replay {
            Some(_) => Vec::new(),
            None => self.news.iter().copied().collect(),
        };
        let marks = Marks {
            hover,
            selected: self.selected,
            news,
        };
        self.settle_lists();
        let mut painter = self.painters[self.world]
            .take()
            .unwrap_or_else(|| Painter::new(theme));
        c.within(self.scene, |c| {
            painter.paint(c, self.view().1, &marks, &|id| self.label(id));
        });
        self.painters[self.world] = Some(painter);
        let drawn = ui::draw(c, self);
        self.hits = drawn.hits;
        // The panels know how far their lists go.
        self.projects_scroll = drawn.scroll.projects;
        self.history_scroll = drawn.scroll.history;
        match &mut self.reading {
            Some(reading) => reading.scroll = drawn.scroll.reading,
            // Under a sheet the board is not drawn and keeps its place.
            None => self.board_scroll = drawn.scroll.board,
        }
        self.size = (c.width(), c.height());
        if let Some((old, age)) = &self.wipe
            && self.size == (old.width(), old.height())
        {
            wipe(c, old, age / WIPE);
        }
    }

    /// Ends the change of worlds at once.
    pub fn skip_wipe(&mut self) {
        self.wipe = None;
    }

    /// Chats of a project for the list, and whether they are shown.
    pub fn open_project(&self) -> Option<Arc<str>> {
        match &self.filter {
            Filter::All => None,
            Filter::Project(name) => Some(name.clone()),
            Filter::Chat(id) => Some(self.guild.project_of(*id)),
        }
    }

    pub fn is_chat_selected(&self, id: ChatId) -> bool {
        self.filter == Filter::Chat(id)
    }
}

fn knows(guild: &Guild, id: ActorId) -> bool {
    match id {
        ActorId::Lead(c) => guild.chats.contains_key(&c),
        ActorId::Worker(a) => guild.agents.contains_key(&a),
    }
}

/// The new world comes in from the left behind an uneven glowing edge.
fn wipe(c: &mut Canvas, old: &Canvas, part: f32) {
    let eased = part * part * (3.0 - 2.0 * part);
    let (w, h) = (c.width(), c.height());
    let edge = (eased * (w + 60) as f32) as i32 - 30;
    for y in 0..h {
        // Blocks of four rows step in and out: a pixel curtain.
        let block = (y / 4).wrapping_mul(37) % 23;
        let x = (edge + block).clamp(0, w);
        c.blit_part(old, Rect::new(x, y, w - x, 1), x, y, false);
        c.rect(x - 2, y, 2, 1, rgb(0xFFF3C4));
        c.rect(x - 6 - block / 3, y, 2, 1, alpha(rgb(0xFFD76A), 150));
    }
}

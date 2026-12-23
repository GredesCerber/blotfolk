//! The window: size, input, time, and showing the canvas. Draws only when there is
//! something to draw and sends only changed parts to the screen.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use guild_gfx::Canvas;
use guild_gfx::canvas::Rect;
use guild_kit::Lang;
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, KeyEvent, Modifiers, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::window::{CursorIcon, Fullscreen, Icon, Theme, Window, WindowId};

use crate::app::{App, Edit, Input, Key, MIN_SIZE, Mode, Pace, Request};
use crate::args::Args;
use crate::demo::Demo;
use crate::edit::Move;
use crate::feed::{self, Feed, Message};

/// Until the first records are read people appear at their places instead of walking in,
/// but not longer than this.
const ARRIVAL: Duration = Duration::from_secs(30);
/// Shortest time between two pictures drawn because of the mouse.
const HAND: Duration = Duration::from_millis(16);
/// How often a hidden window takes new events.
const HIDDEN: Duration = Duration::from_secs(2);

pub fn run(args: &Args, lang: Lang) -> Result<(), String> {
    let now = feed::now();
    let mode = if args.demo { Mode::Demo } else { Mode::Live };
    let mut app = App::new(mode, args.world, lang, now, feed::local_offset());
    let feed = if args.demo {
        let demo = Demo::new(now, lang);
        app.begin(&demo.past());
        Some(Feed::demo(demo))
    } else {
        let home = args.home.clone().or_else(guild_claude::default_home);
        app.no_home = !home.as_ref().is_some_and(|h| h.join("projects").is_dir());
        home.map(|home| Feed::live(home, app.since()))
    };
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    let context = Context::new(events.owned_display_handle()).map_err(|e| e.to_string())?;
    let mut host = Host {
        app,
        feed,
        context,
        screen: None,
        started: Instant::now(),
        settled: false,
        last: Instant::now(),
        next: Instant::now(),
        keys: Modifiers::default(),
        problem: None,
    };
    events.run_app(&mut host).map_err(|e| e.to_string())?;
    host.problem.map_or(Ok(()), Err)
}

struct Screen {
    window: Rc<Window>,
    surface: Surface<OwnedDisplayHandle, Rc<Window>>,
    canvas: Canvas,
    /// What the window shows now; `None` after a change of size.
    shown: Option<Canvas>,
    scale: i32,
    size: PhysicalSize<u32>,
    mouse: PhysicalPosition<f64>,
}

struct Host {
    app: App,
    feed: Option<Feed>,
    context: Context<OwnedDisplayHandle>,
    screen: Option<Screen>,
    started: Instant,
    /// The first records are read: from now on people walk in.
    settled: bool,
    last: Instant,
    next: Instant,
    keys: Modifiers,
    problem: Option<String>,
}

/// The largest whole enlargement at which the panels still fit.
fn scale_for(size: PhysicalSize<u32>) -> i32 {
    let fit = (size.width as i32 / MIN_SIZE.0).min(size.height as i32 / MIN_SIZE.1);
    fit.max(1)
}

fn canvas_for(size: PhysicalSize<u32>, scale: i32) -> Canvas {
    let cells = |n: u32, min: i32| (n as i32 + scale - 1).div_euclid(scale).max(min);
    Canvas::new(
        cells(size.width, MIN_SIZE.0),
        cells(size.height, MIN_SIZE.1),
    )
}

/// The window's picture in the title bar and the taskbar: one of the creatures.
fn icon(app: &App) -> Option<Icon> {
    let figure = guild_core::stage::Figure::Worker(guild_core::event::Role::Maker);
    let outfit = guild_kit::Outfit {
        hat: None,
        hides_curl: false,
        chest: None,
        back: None,
        ..app.theme().outfit(figure)
    };
    let mut small = Canvas::new(20, 20);
    let banner = guild_kit::palette::banner_color(1);
    guild_kit::creature::portrait(&mut small, &outfit, 0, 0, banner);
    let large = small.scaled(3);
    let bytes = large
        .pixels()
        .iter()
        .flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8])
        .collect();
    Icon::from_rgba(bytes, large.width() as u32, large.height() as u32).ok()
}

impl Host {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<Screen, String> {
        let monitor = events
            .primary_monitor()
            .or_else(|| events.available_monitors().next());
        // About two thirds of the screen, in whole enlargements.
        let scale = monitor.as_ref().map_or(2, |m| {
            let s = m.size();
            let part = |n: u32, min: i32| n as i32 * 72 / 100 / min;
            part(s.width, MIN_SIZE.0)
                .min(part(s.height, MIN_SIZE.1))
                .max(1)
        });
        let size = PhysicalSize::new((MIN_SIZE.0 * scale) as u32, (MIN_SIZE.1 * scale) as u32);
        let mut attributes = Window::default_attributes()
            .with_title("Agent Guild")
            .with_inner_size(size)
            .with_min_inner_size(PhysicalSize::new(MIN_SIZE.0 as u32, MIN_SIZE.1 as u32))
            .with_window_icon(icon(&self.app))
            .with_theme(Some(Theme::Dark))
            // Appearing must not take the keyboard away from whoever is typing.
            .with_active(false)
            .with_visible(false);
        if let Some(m) = monitor {
            let (at, all) = (m.position(), m.size());
            attributes = attributes.with_position(PhysicalPosition::new(
                at.x + (all.width as i32 - size.width as i32) / 2,
                at.y + (all.height as i32 - size.height as i32) / 2,
            ));
        }
        let window = events
            .create_window(attributes)
            .map_err(|e| e.to_string())?;
        let window = Rc::new(window);
        let surface = Surface::new(&self.context, window.clone()).map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let scale = scale_for(size);
        Ok(Screen {
            canvas: canvas_for(size, scale),
            window,
            surface,
            shown: None,
            scale,
            size,
            mouse: PhysicalPosition::default(),
        })
    }

    /// Takes new events and moves the stage.
    fn advance(&mut self) {
        let instant = Instant::now();
        let dt = instant.duration_since(self.last).as_secs_f32();
        self.last = instant;
        let now = feed::now();
        self.app.offset = feed::local_offset();
        let mut fresh = Vec::new();
        let mut ready = false;
        for message in self.feed.iter_mut().flat_map(|f| f.take(now)) {
            match message {
                Message::Events(list) => fresh.extend(list),
                Message::Backlog(n) => {
                    self.app.backlog = n;
                    ready |= n == 0;
                }
                Message::Lost => self.app.lost = true,
                Message::Replay(agent, events) => self.app.play(agent, events),
                Message::Said(who, report) => self.app.read(who, report),
            }
        }
        if !self.settled && !fresh.is_empty() {
            self.app.begin(&fresh);
            fresh.clear();
        }
        self.settled |= ready || self.app.mode == Mode::Demo || self.started.elapsed() > ARRIVAL;
        self.app.update(now, dt, &fresh);
    }

    /// Moves the stage and draws it.
    fn frame(&mut self) {
        self.advance();
        if let Some(screen) = &mut self.screen
            && let Err(problem) = screen.show(&mut self.app)
        {
            self.problem = Some(problem);
        }
    }

    fn input(&mut self, input: Input) {
        match self.app.input(input) {
            Some(Request::Order(order)) => {
                if let Some(feed) = &mut self.feed {
                    feed.order(order);
                }
            }
            Some(Request::Open(target)) => match crate::open::open(&target) {
                Ok(()) => self.app.opened(&target),
                Err(problem) => self.app.say(&problem),
            },
            None => {}
        }
        // Answer soon, not with the next planned frame.
        self.next = self.next.min(self.last + HAND);
    }
}

impl Screen {
    fn show(&mut self, app: &mut App) -> Result<(), String> {
        let (Some(w), Some(h)) = (
            NonZeroU32::new(self.size.width),
            NonZeroU32::new(self.size.height),
        ) else {
            return Ok(());
        };
        app.render(&mut self.canvas);
        let changed = match &self.shown {
            Some(shown) => changed_bands(shown, &self.canvas),
            None => vec![Rect::new(0, 0, self.canvas.width(), self.canvas.height())],
        };
        if changed.is_empty() {
            return Ok(());
        }
        self.surface.resize(w, h).map_err(|e| e.to_string())?;
        let mut buffer = self.surface.buffer_mut().map_err(|e| e.to_string())?;
        let keeps = buffer.age() == 1;
        let whole = [Rect::new(0, 0, self.canvas.width(), self.canvas.height())];
        let parts: &[Rect] = if keeps { &changed } else { &whole };
        let (width, height) = (self.size.width as usize, self.size.height as usize);
        let mut damage = Vec::with_capacity(parts.len());
        for part in parts {
            enlarge(
                &self.canvas,
                *part,
                &mut buffer,
                (width, height),
                self.scale,
            );
            let s = self.scale;
            let x = (part.x * s) as u32;
            let y = (part.y * s) as u32;
            let pw = NonZeroU32::new(((part.w * s) as u32).min(self.size.width.saturating_sub(x)));
            let ph = NonZeroU32::new(((part.h * s) as u32).min(self.size.height.saturating_sub(y)));
            if let (Some(width), Some(height)) = (pw, ph) {
                damage.push(softbuffer::Rect {
                    x,
                    y,
                    width,
                    height,
                });
            }
        }
        self.window.pre_present_notify();
        buffer
            .present_with_damage(&damage)
            .map_err(|e| e.to_string())?;
        match &mut self.shown {
            Some(shown) => shown.clone_from(&self.canvas),
            None => self.shown = Some(self.canvas.clone()),
        }
        Ok(())
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            self.size = size;
            return;
        }
        self.size = size;
        self.scale = scale_for(size);
        self.canvas = canvas_for(size, self.scale);
        self.shown = None;
    }

    fn point(&self) -> (i32, i32) {
        let scale = f64::from(self.scale);
        (
            (self.mouse.x / scale).floor() as i32,
            (self.mouse.y / scale).floor() as i32,
        )
    }
}

/// Changed parts, one box for every band of rows that has any.
fn changed_bands(before: &Canvas, now: &Canvas) -> Vec<Rect> {
    const BAND: i32 = 12;
    let mut out: Vec<Rect> = Vec::new();
    let mut top = 0;
    while top < now.height() {
        let rows = BAND.min(now.height() - top);
        let (mut left, mut right) = (i32::MAX, -1);
        for y in top..top + rows {
            let (a, b) = (before.row(y), now.row(y));
            if a == b {
                continue;
            }
            let differs = |(x, y): (&u32, &u32)| x != y;
            if let Some(first) = a.iter().zip(b).position(differs) {
                left = left.min(first as i32);
            }
            if let Some(last) = a.iter().zip(b).rposition(differs) {
                right = right.max(last as i32);
            }
        }
        if right >= 0 {
            out.push(Rect::new(left, top, right - left + 1, rows));
        }
        top += BAND;
    }
    out
}

/// Copies a part of the canvas to the window's pixels, every pixel `scale` times.
fn enlarge(
    canvas: &Canvas,
    part: Rect,
    target: &mut [u32],
    (width, height): (usize, usize),
    scale: i32,
) {
    let s = scale as usize;
    let left = part.x as usize * s;
    let right = (part.right() as usize * s).min(width);
    if left >= right {
        return;
    }
    for y in part.y..part.bottom() {
        let top = y as usize * s;
        if top >= height {
            return;
        }
        let row = &canvas.row(y)[part.x as usize..part.right() as usize];
        let start = top * width;
        let line = &mut target[start + left..start + right];
        for (cells, color) in line.chunks_mut(s).zip(row) {
            cells.fill(color & 0x00FF_FFFF);
        }
        for copy in 1..s.min(height - top) {
            target.copy_within(start + left..start + right, start + copy * width + left);
        }
    }
}

/// What a key does while a text is being written.
fn typed(event: &KeyEvent, keys: ModifiersState) -> Option<Input> {
    let PhysicalKey::Code(code) = event.physical_key else {
        return event.text.as_ref().map(|t| Input::Text(t.to_string()));
    };
    let ctrl = keys.control_key() && !keys.alt_key();
    let edit = match code {
        KeyCode::Escape => return Some(Input::Key(Key::Escape)),
        KeyCode::KeyV if ctrl => return clipboard().map(Input::Text),
        KeyCode::Insert if keys.shift_key() => return clipboard().map(Input::Text),
        KeyCode::Enter | KeyCode::NumpadEnter if ctrl => Edit::Send,
        KeyCode::Enter | KeyCode::NumpadEnter => return Some(Input::Text("\n".to_string())),
        KeyCode::Backspace if ctrl => Edit::DeleteWord,
        KeyCode::Backspace => Edit::Backspace,
        KeyCode::Delete => Edit::Delete,
        KeyCode::ArrowLeft if ctrl => Edit::Go(Move::WordLeft),
        KeyCode::ArrowRight if ctrl => Edit::Go(Move::WordRight),
        KeyCode::ArrowLeft => Edit::Go(Move::Left),
        KeyCode::ArrowRight => Edit::Go(Move::Right),
        KeyCode::ArrowUp => Edit::Go(Move::Up),
        KeyCode::ArrowDown => Edit::Go(Move::Down),
        KeyCode::Home => Edit::Go(Move::LineStart),
        KeyCode::End => Edit::Go(Move::LineEnd),
        _ if ctrl => return None,
        _ => return event.text.as_ref().map(|t| Input::Text(t.to_string())),
    };
    Some(Input::Edit(edit))
}

/// The text on the clipboard; read only for Ctrl+V.
fn clipboard() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

fn key(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::Tab => Key::World,
        KeyCode::KeyH => Key::History,
        KeyCode::F1 => Key::Help,
        KeyCode::KeyW => Key::Waiting,
        KeyCode::KeyB => Key::Board,
        KeyCode::KeyN => Key::NewTask,
        KeyCode::KeyL => Key::Language,
        KeyCode::Escape => Key::Escape,
        KeyCode::Space => Key::Pause,
        KeyCode::ArrowUp | KeyCode::PageUp => Key::Up,
        KeyCode::ArrowDown | KeyCode::PageDown => Key::Down,
        _ => return None,
    })
}

impl ApplicationHandler for Host {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.screen.is_some() {
            return;
        }
        match self.open(events) {
            Ok(screen) => {
                let window = screen.window.clone();
                self.screen = Some(screen);
                // The first picture is ready before the window appears.
                self.frame();
                window.set_visible(true);
                if let Some(screen) = &mut self.screen {
                    screen.shown = None;
                }
                window.request_redraw();
            }
            Err(problem) => {
                self.problem = Some(problem);
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(screen) = &mut self.screen else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                screen.resize(size);
                self.next = Instant::now();
            }
            WindowEvent::RedrawRequested => {
                // The system lost the picture: everything has to be sent again.
                screen.shown = None;
                self.frame();
            }
            WindowEvent::CursorMoved { position, .. } => {
                screen.mouse = position;
                let (x, y) = screen.point();
                if self.app.mouse != Some((x, y)) {
                    self.input(Input::Move(x, y));
                    if let Some(screen) = &self.screen {
                        let cursor = if self.app.is_clickable(x, y) {
                            CursorIcon::Pointer
                        } else {
                            CursorIcon::Default
                        };
                        screen.window.set_cursor(cursor);
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => self.input(Input::Leave),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let (x, y) = screen.point();
                self.input(Input::Click(x, y));
            }
            WindowEvent::ModifiersChanged(keys) => self.keys = keys,
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                self.input(Input::Wheel(lines));
            }
            // Keys that were down when the window got the focus were meant for another one.
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if event.state == ElementState::Pressed => {
                if self.app.is_typing() {
                    if let Some(input) = typed(&event, self.keys.state()) {
                        self.input(input);
                    }
                    return;
                }
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if code == KeyCode::F11 && !event.repeat {
                    let full = screen.window.fullscreen().is_none();
                    let mode = full.then_some(Fullscreen::Borderless(None));
                    screen.window.set_fullscreen(mode);
                } else if let Some(key) = key(code)
                    && (!event.repeat || matches!(key, Key::Up | Key::Down))
                {
                    self.input(Input::Key(key));
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.problem.is_some() {
            events.exit();
            return;
        }
        let hidden = self
            .screen
            .as_ref()
            .is_none_or(|s| s.size.width == 0 || s.window.is_minimized() == Some(true));
        let now = Instant::now();
        if hidden {
            // Nothing to see: only keep up with the events, once in a while.
            if now >= self.next {
                self.advance();
                self.next = now + HIDDEN;
            }
            events.set_control_flow(ControlFlow::WaitUntil(self.next));
            return;
        }
        if now >= self.next {
            self.frame();
            let pause = match self.app.pace() {
                Pace::Smooth => 16,
                Pace::Lively => 33,
                Pace::Calm => 90,
                Pace::Quiet => 250,
            };
            self.next = now + Duration::from_millis(pause);
        }
        events.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guild_gfx::canvas::rgb;

    #[test]
    fn the_scale_is_whole_and_fits() {
        let scale = |w, h| scale_for(PhysicalSize::new(w, h));
        assert_eq!(scale(640, 360), 1);
        assert_eq!(scale(1920, 1080), 3);
        assert_eq!(scale(1919, 1080), 2);
        assert_eq!(scale(2880, 1620), 4);
        assert_eq!(scale(100, 100), 1);
        let c = canvas_for(PhysicalSize::new(1921, 1080), 3);
        assert_eq!((c.width(), c.height()), (641, 360));
    }

    #[test]
    fn only_changes_are_sent() {
        let a = Canvas::new(40, 30);
        let mut b = a.clone();
        assert!(changed_bands(&a, &b).is_empty());
        b.set(5, 13, rgb(1));
        b.set(9, 14, rgb(1));
        assert_eq!(changed_bands(&a, &b), [Rect::new(5, 12, 5, 12)]);
    }

    #[test]
    fn enlarging_stays_inside_the_window() {
        let mut c = Canvas::new(3, 2);
        c.clear(rgb(0x112233));
        c.set(2, 1, rgb(0xFFFFFF));
        // The window is a little smaller than the enlarged canvas.
        let (w, h) = (5, 3);
        let mut target = vec![0; w * h];
        enlarge(&c, Rect::new(0, 0, 3, 2), &mut target, (w, h), 2);
        assert_eq!(target[0], 0x112233);
        assert_eq!(target[2 * w + 4], 0xFFFFFF);
        assert!(target.iter().all(|p| *p != 0));
    }
}

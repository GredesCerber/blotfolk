//! The window: size, input, time, and showing the canvas. Draws only when there is
//! something to draw and sends only changed parts to the screen.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use guild_core::event::Role;
use guild_gfx::Canvas;
use guild_gfx::canvas::Rect;
use guild_kit::Lang;
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, KeyEvent, Modifiers, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::monitor::MonitorHandle;
use winit::window::{CursorIcon, Fullscreen, Icon, Theme, Window, WindowId};

use crate::app::{App, Edit, Input, Key, MIN_SIZE, Mode, Pace, Request};
use crate::args::Args;
use crate::demo::Demo;
use crate::edit::Move;
use crate::feed::{self, Feed, Message};
use crate::fit::{self, Fit, Place};
use crate::keeper::Keeper;
use crate::memory::{self, Memory, Trouble};
use crate::text::labels;

/// Until the first records are read people appear at their places instead of walking in,
/// but not longer than this.
const ARRIVAL: Duration = Duration::from_secs(30);
/// Shortest time between two pictures drawn because of the mouse.
const HAND: Duration = Duration::from_millis(16);
/// How often a hidden window takes new events.
const HIDDEN: Duration = Duration::from_secs(2);

/// `system` is the language of the system.
pub fn run(args: &Args, system: Lang) -> Result<(), String> {
    let now = feed::now();
    let mode = if args.demo { Mode::Demo } else { Mode::Live };
    // Made-up agents and somebody else's records leave no traces in the person's levels.
    let is_own = !args.demo && args.home.is_none();
    let home = args.home.clone().or_else(guild_claude::default_home);
    let opened = if is_own { memory::folder() } else { None };
    let opened = opened.map(|folder| Memory::open(&folder));
    let kept = opened.as_ref().map(|(_, kept, _)| kept);
    let world = args.world.or(kept.and_then(|k| k.world)).unwrap_or(0);
    let lang = args.lang.or(kept.and_then(|k| k.lang)).unwrap_or(system);
    let mut app = App::new(mode, world, lang, now, feed::local_offset());
    app.is_new_here = true;
    if is_own && opened.is_none() {
        app.forgets(Trouble::NoAccess);
    }
    // The levels are those of the usual folder of Claude Code, not of a second account.
    let has_levels = is_own && home.as_deref().is_some_and(guild_claude::is_usual);
    let keeper = opened.map(|(memory, kept, trouble)| {
        if has_levels {
            app.guild.experience.remember(&kept.past);
        }
        if let Some(trouble) = trouble {
            app.forgets(trouble);
        }
        Keeper::new(memory, kept, (world, lang), trouble)
    });
    let counted = has_levels.then(|| app.guild.experience.total());
    let feed = if args.demo {
        let demo = Demo::new(now, lang);
        app.begin(&demo.past());
        Some(Feed::demo(demo))
    } else {
        app.no_home = !home.as_ref().is_some_and(|h| h.join("projects").is_dir());
        home.map(|home| Feed::live(home, app.since()))
    };
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    let context = Context::new(events.owned_display_handle()).map_err(|e| e.to_string())?;
    let mut host = Host {
        app,
        feed,
        keeper,
        counted,
        is_moved: false,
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
    fit: Fit,
    size: PhysicalSize<u32>,
    mouse: PhysicalPosition<f64>,
    /// It has to be maximised as soon as it is shown.
    is_maximized: bool,
    /// The language of the title.
    titled: Lang,
}

struct Host {
    app: App,
    feed: Option<Feed>,
    /// `None`: nothing is remembered, as in the demo.
    keeper: Option<Keeper>,
    /// The good runs that were written down last. `None`: they are not remembered.
    counted: Option<[u32; Role::ALL.len()]>,
    /// The window was moved or resized since its place was looked at.
    is_moved: bool,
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

fn screen_of(monitor: &MonitorHandle) -> Rect {
    let (at, size) = (monitor.position(), monitor.size());
    Rect::new(at.x, at.y, size.width as i32, size.height as i32)
}

/// On its way to a screen with another scale the system resizes a window. The place that is
/// remembered is in pixels, so it would shrink or grow with every start.
fn keep_size(window: &Window, size: PhysicalSize<u32>) {
    if window.inner_size() != size {
        // On Windows it takes effect at once.
        let _ = window.request_inner_size(size);
    }
}

impl Host {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<Screen, String> {
        let monitor = events
            .primary_monitor()
            .or_else(|| events.available_monitors().next());
        let screen: (u32, u32) = monitor.as_ref().map_or((1920, 1080), |m| m.size().into());
        let (w, h) = fit::first_size(screen.0, screen.1);
        let screens: Vec<Rect> = events.available_monitors().map(|m| screen_of(&m)).collect();
        let last = self.keeper.as_ref().and_then(Keeper::window);
        let last = last.and_then(|place| fit::reachable(place, &screens));
        let size: PhysicalSize<u32> = last.map_or(PhysicalSize::new(w, h), |p| {
            PhysicalSize::new(p.width, p.height)
        });
        let mut attributes = Window::default_attributes()
            .with_title(labels(self.app.lang).name)
            .with_inner_size(size)
            .with_min_inner_size(PhysicalSize::new(MIN_SIZE.0 as u32, MIN_SIZE.1 as u32))
            .with_window_icon(icon(&self.app))
            .with_theme(Some(Theme::Dark))
            // Appearing must not take the keyboard away from whoever is typing.
            .with_active(false)
            .with_visible(false);
        if let Some(place) = last {
            attributes = attributes.with_position(PhysicalPosition::new(place.x, place.y));
        } else if let Some(m) = monitor {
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
        keep_size(&window, size);
        let surface = Surface::new(&self.context, window.clone()).map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let fit = Fit::new(size.width, size.height);
        Ok(Screen {
            canvas: fit.canvas(),
            window,
            surface,
            shown: None,
            fit,
            size,
            mouse: PhysicalPosition::default(),
            is_maximized: last.is_some_and(|p| p.is_maximized),
            titled: self.app.lang,
        })
    }

    /// Looks where the window stands. Not from an event: in the middle of maximising the
    /// window already has the new place but is not yet called maximised.
    fn look_at_place(&mut self) {
        self.is_moved = false;
        let (Some(keeper), Some(screen)) = (&mut self.keeper, &self.screen) else {
            return;
        };
        let window = &screen.window;
        if window.is_minimized() == Some(true) || window.fullscreen().is_some() {
            return;
        }
        let before = keeper.window();
        if window.is_maximized() {
            // It returns to the place it had before, but on the screen it is on now.
            if let Some(place) = before {
                let screen = window.current_monitor().map(|m| screen_of(&m));
                let place = match screen {
                    Some(s) if fit::reachable(place, &[s]).is_none() => fit::moved_to(place, &s),
                    _ => place,
                };
                keeper.place(Place {
                    is_maximized: true,
                    ..place
                });
            }
        } else if let Ok(at) = window.outer_position() {
            let size = window.inner_size();
            keeper.place(Place {
                x: at.x,
                y: at.y,
                width: size.width,
                height: size.height,
                is_maximized: false,
            });
        }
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
        if let Some(keeper) = &mut self.keeper {
            keeper.look((self.app.world, self.app.lang), instant);
            let all = &self.app.guild.experience;
            if let Some(counted) = &mut self.counted
                && *counted != all.total()
            {
                *counted = all.total();
                keeper.count(all.past(), instant);
            }
            if let Some(trouble) = keeper.tick(instant) {
                self.app.forgets(trouble);
            }
        }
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
                Err(problem) => self.app.failed(&problem),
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
        if self.titled != app.lang {
            self.titled = app.lang;
            self.window.set_title(labels(app.lang).name);
        }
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
        let mut damage = Vec::with_capacity(parts.len());
        for part in parts {
            self.fit.enlarge(&self.canvas, *part, &mut buffer);
            let area = self.fit.area(*part);
            if let (Some(width), Some(height)) = (
                NonZeroU32::new(area.w as u32),
                NonZeroU32::new(area.h as u32),
            ) {
                let (x, y) = (area.x as u32, area.y as u32);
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
        self.fit = Fit::new(size.width, size.height);
        self.canvas = self.fit.canvas();
        self.shown = None;
    }

    fn point(&self) -> (i32, i32) {
        self.fit.point(self.mouse.x, self.mouse.y)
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
                let size = window.inner_size();
                window.set_visible(true);
                keep_size(&window, size);
                // The place to return to, before it is maximised.
                self.look_at_place();
                if let Some(screen) = &mut self.screen {
                    screen.shown = None;
                    if screen.is_maximized {
                        // The system gives the keyboard to a maximised window, if it was the
                        // person who started the app.
                        window.set_maximized(true);
                    }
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
            WindowEvent::Moved(_) => self.is_moved = true,
            // Left for something else: the laptop may be shut down next.
            WindowEvent::Focused(false) => {
                if let Some(keeper) = &mut self.keeper {
                    keeper.write_soon(Instant::now());
                }
            }
            WindowEvent::Resized(size) => {
                self.is_moved = true;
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

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.look_at_place();
        if let Some(keeper) = &mut self.keeper {
            // The window is gone: there is nobody to tell.
            keeper.look((self.app.world, self.app.lang), Instant::now());
            keeper.save(Instant::now());
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.problem.is_some() {
            events.exit();
            return;
        }
        if self.is_moved {
            self.look_at_place();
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
    fn only_changes_are_sent() {
        let a = Canvas::new(40, 30);
        let mut b = a.clone();
        assert!(changed_bands(&a, &b).is_empty());
        b.set(5, 13, rgb(1));
        b.set(9, 14, rgb(1));
        assert_eq!(changed_bands(&a, &b), [Rect::new(5, 12, 5, 12)]);
    }
}

//! The app in the hands of somebody who cannot see the code: commands in, a picture out.
//! Made-up agents only, no window; nothing is really opened.
//!
//! ```text
//! walk <folder> start [--window 1366x697] [--lang ru|en] [--world office|dnd] [--as-live]
//! walk <folder> "click 300 200" "wait 5" "key Tab" "type some words" "move 10 10" "wheel -3"
//! ```
//!
//! The folder keeps the list of commands; every call plays all of them again, so the same
//! commands always give the same `screen.png`. Coordinates are pixels of that picture.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use agent_guild::app::{App, Edit, Input, Key, Mode, Request};
use agent_guild::demo::{Demo, PICTURE_TIME};
use agent_guild::edit::Move;
use agent_guild::feed::Order;
use agent_guild::fit::Fit;
use agent_guild::open::Target;
use guild_core::event::{Door, Event, EventKind, Millis, Whereabouts};
use guild_gfx::Canvas;
use guild_gfx::canvas::rgb;
use guild_gfx::export::save_png;
use guild_kit::Lang;

struct Walk {
    app: App,
    demo: Demo,
    fit: Fit,
    canvas: Canvas,
    window: (u32, u32),
    now: f64,
    as_live: bool,
    /// What happened outside of the window because of the last commands.
    outside: Vec<String>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match walk(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn walk(args: &[String]) -> Result<String, String> {
    let (folder, rest) = args.split_first().ok_or("walk <folder> <commands>")?;
    let folder = Path::new(folder);
    let log = folder.join("commands.txt");
    let io = |e: std::io::Error| e.to_string();
    if rest.first().is_some_and(|c| c == "start") {
        fs::create_dir_all(folder).map_err(io)?;
        fs::write(&log, rest.join(" ")).map_err(io)?;
    }
    let old = fs::read_to_string(&log).map_err(io)?;
    let mut lines: Vec<&str> = old.lines().collect();
    let known = lines.len();
    if rest.first().is_none_or(|c| c != "start") {
        lines.extend(rest.iter().map(String::as_str));
    }
    let mut walk = Walk::new(lines.first().ok_or("say start first")?)?;
    for (n, line) in lines.iter().enumerate().skip(1) {
        if n == known {
            walk.outside.clear();
        }
        walk.play(line)?;
    }
    fs::write(&log, lines.join("\n")).map_err(io)?;
    walk.save(&folder.join("screen.png")).map_err(io)?;
    let mut said = vec!["screen.png is new".to_string()];
    said.append(&mut walk.outside);
    Ok(said.join("\n"))
}

impl Walk {
    fn new(setup: &str) -> Result<Self, String> {
        let words: Vec<&str> = setup.split_whitespace().collect();
        let after = |name: &str| {
            let at = words.iter().position(|w| *w == name)?;
            words.get(at + 1).copied()
        };
        let (w, h) = after("--window")
            .unwrap_or("1280x720")
            .split_once('x')
            .ok_or("--window 1280x720")?;
        let number = |t: &str| t.parse::<u32>().map_err(|e| e.to_string());
        let window = (number(w)?, number(h)?);
        let lang = match after("--lang") {
            Some("en") => Lang::En,
            _ => Lang::Ru,
        };
        let world = usize::from(after("--world") == Some("dnd"));
        let as_live = words.contains(&"--as-live");
        let mode = if as_live { Mode::Live } else { Mode::Demo };
        let fit = Fit::new(window.0, window.1);
        let mut walk = Self {
            app: App::new(mode, world, lang, PICTURE_TIME, 0),
            demo: Demo::new(PICTURE_TIME, lang),
            canvas: fit.canvas(),
            fit,
            window,
            now: PICTURE_TIME as f64,
            as_live,
            outside: Vec::new(),
        };
        let past = walk.dressed(walk.demo.past());
        walk.app.begin(&past);
        walk.app.is_new_here = true;
        walk.run(20.0);
        Ok(walk)
    }

    /// As if the made-up chats were open in the Claude app.
    fn dressed(&self, mut events: Vec<Event>) -> Vec<Event> {
        if self.as_live {
            for e in &mut events {
                if let EventKind::ChatAt { chat, place } = &mut e.kind {
                    **place = Whereabouts {
                        door: Door::App(format!("{chat:?}").into()),
                        ..(**place).clone()
                    };
                }
            }
        }
        events
    }

    fn run(&mut self, seconds: f32) {
        let mut left = seconds;
        while left > 0.001 {
            let dt = left.min(1.0 / 30.0);
            left -= dt;
            self.now += f64::from(dt) * 1000.0;
            let now = self.now as Millis;
            let events = self.demo.poll(now);
            let events = self.dressed(events);
            self.app.update(now, dt, &events);
        }
        self.app.render(&mut self.canvas);
    }

    fn play(&mut self, line: &str) -> Result<(), String> {
        let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
        let numbers: Vec<f64> = rest
            .split([' ', ','])
            .filter_map(|n| n.parse().ok())
            .collect();
        let point = || match numbers[..] {
            [x, y] => Ok(self.fit.point(x, y)),
            _ => Err(format!("two numbers are needed: {line}")),
        };
        match name {
            "wait" => {
                let seconds = numbers.first().copied().unwrap_or(1.0);
                self.run(seconds.clamp(0.1, 600.0) as f32);
            }
            "click" => {
                let (x, y) = point()?;
                self.input(Input::Move(x, y));
                self.input(Input::Click(x, y));
            }
            "move" => {
                let (x, y) = point()?;
                self.input(Input::Move(x, y));
                let hand = self.app.is_clickable(x, y);
                self.outside.push(format!(
                    "the mouse pointer is {}",
                    if hand { "a hand" } else { "an arrow" }
                ));
            }
            "wheel" => {
                let lines = numbers.first().copied().unwrap_or(-1.0);
                self.input(Input::Wheel(lines as f32));
            }
            "type" => {
                if self.app.is_typing() {
                    self.input(Input::Text(rest.replace("\\n", "\n")));
                } else {
                    for letter in rest.chars() {
                        if let Some(key) = key(&letter.to_string()) {
                            self.input(Input::Key(key));
                        }
                    }
                }
            }
            "key" => self.press(rest.trim())?,
            _ => return Err(format!("unknown command: {line}")),
        }
        self.run(0.5);
        Ok(())
    }

    fn press(&mut self, name: &str) -> Result<(), String> {
        if self.app.is_typing() && name != "Esc" {
            let edit = match name {
                "Backspace" => Edit::Backspace,
                "Delete" => Edit::Delete,
                "Ctrl+Enter" => Edit::Send,
                "Enter" => {
                    self.input(Input::Text("\n".to_string()));
                    return Ok(());
                }
                "Left" => Edit::Go(Move::Left),
                "Right" => Edit::Go(Move::Right),
                "Up" => Edit::Go(Move::Up),
                "Down" => Edit::Go(Move::Down),
                "Home" => Edit::Go(Move::LineStart),
                "End" => Edit::Go(Move::LineEnd),
                _ => return Ok(()),
            };
            self.input(Input::Edit(edit));
            return Ok(());
        }
        match key(name) {
            Some(key) => self.input(Input::Key(key)),
            None => self.outside.push("nothing happened".to_string()),
        }
        Ok(())
    }

    fn input(&mut self, input: Input) {
        match self.app.input(input) {
            Some(Request::Order(Order::Replay(agent))) => {
                let events = self.demo.replay(agent);
                self.app.play(agent, events);
            }
            Some(Request::Order(Order::Said(who, _))) => {
                self.app.read(who, Some(self.demo.said(who)));
            }
            Some(Request::Open(target)) => {
                self.outside.push(format!(
                    "outside of the window: {}",
                    match &target {
                        Target::Chat(Door::App(id)) => format!(
                            "the Claude app comes to the front with the chat {}",
                            self.title(id)
                        ),
                        Target::Chat(_) => "a terminal opens with this chat".to_string(),
                        Target::NewChat { folder, text } => format!(
                            "the Claude app comes to the front with a new chat in {folder}; its \
                             text field already holds:\n{text}"
                        ),
                        Target::Web(url) => format!("the browser opens {url}"),
                        Target::File(path) => format!("Explorer shows {}", path.display()),
                    }
                ));
                self.app.opened(&target);
            }
            None => {}
        }
        self.app.render(&mut self.canvas);
    }

    fn title(&self, id: &str) -> String {
        let mine = |c: &&guild_core::model::Chat| format!("{:?}", c.id) == id;
        let chat = self.app.guild.chats.values().find(mine);
        chat.map_or("?".to_string(), |c| format!("«{}»", c.title))
    }

    fn save(&mut self, path: &Path) -> std::io::Result<()> {
        self.app.skip_wipe();
        self.app.render(&mut self.canvas);
        let pixels = self.fit.picture(&self.canvas);
        let (w, h) = (self.window.0 as i32, self.window.1 as i32);
        let mut out = Canvas::new(w, h);
        for (n, color) in pixels.iter().enumerate() {
            out.set(n as i32 % w, n as i32 / w, rgb(*color));
        }
        save_png(&out, path)
    }
}

fn key(name: &str) -> Option<Key> {
    let upper = name.to_uppercase();
    let name = if name.chars().count() == 1 {
        &upper
    } else {
        name
    };
    // Letters are keys of the keyboard: the Russian ones lie on the same places.
    Some(match name {
        "Tab" => Key::World,
        "F1" => Key::Help,
        "Esc" | "Escape" => Key::Escape,
        "Space" | " " => Key::Pause,
        "Up" | "PageUp" => Key::Up,
        "Down" | "PageDown" => Key::Down,
        "H" | "Р" => Key::History,
        "W" | "Ц" => Key::Waiting,
        "B" | "И" => Key::Board,
        "N" | "Т" => Key::NewTask,
        "L" | "Д" => Key::Language,
        _ => return None,
    })
}

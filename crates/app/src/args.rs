//! The command line.

use std::path::PathBuf;

use guild_kit::Lang;

/// Names of the worlds here and in the app's own file.
pub const WORLDS: [&str; 2] = ["office", "dnd"];

pub const HELP: &str = "\
blotfolk: watch Claude Code subagents work

USAGE: blotfolk [OPTIONS]

  --demo               made-up agents instead of this computer's
  --world <name>       office or dnd (without it: the one chosen last, at first the office)
  --lang <ru|en>       language (without it: the one chosen last, at first the system's)
  --home <folder>      Claude Code folder (default: $CLAUDE_CONFIG_DIR or ~/.claude)

Pictures without a window:
  --shot <file.png>    draw one picture and exit
  --gif <file.gif>     draw an animation and exit
  --at <seconds>       moment of the show to draw (default 40)
  --seconds <n>        length of the animation (default 8)
  --switch <seconds>   change the world every so often in the animation
  --size <WxH>         size in logical pixels (default 640x360)
  --scale <n>          enlargement (default 2)
  --open <panel>       open a panel in the picture: history, card, help, result, board, task

  -h, --help           this text
  -V, --version        version
  --licenses           licences of this program and of the libraries inside of it

Keys: Tab switches the world, W goes to the chat that waits for you, B board, N new task, H history,
L language, Esc closes, Space pauses a replay, F1 explains the signs, F11 fills the screen.
The app only reads the files of Claude Code and never connects to the network. It writes one
small file of its own, blotfolk.json in %LOCALAPPDATA%\\Blotfolk: the last world and language,
the place of the window, how many good runs of each role began on each day. Not with --demo,
--home, --shot or --gif.
";

/// The second file is made by `scripts/licences.mjs`.
const LICENCES: &str = concat!(
    include_str!("../../../LICENSE"),
    "\n",
    include_str!("../THIRD-PARTY.txt")
);

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Panel {
    #[default]
    None,
    Help,
    Board,
    /// The form of a new task.
    Task,
    History,
    /// Only for pictures: the sheet with a result.
    Result,
    Card,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    pub demo: bool,
    pub world: Option<usize>,
    pub lang: Option<Lang>,
    pub home: Option<PathBuf>,
    pub shot: Option<PathBuf>,
    pub gif: Option<PathBuf>,
    pub at: f32,
    pub seconds: f32,
    pub switch: Option<f32>,
    pub size: (i32, i32),
    pub scale: i32,
    pub open: Panel,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            demo: false,
            world: None,
            lang: None,
            home: None,
            shot: None,
            gif: None,
            at: 40.0,
            seconds: 8.0,
            switch: None,
            size: (640, 360),
            scale: 2,
            open: Panel::None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Parsed {
    Run(Box<Args>),
    /// Print this and exit.
    Say(String),
}

pub fn parse(list: impl IntoIterator<Item = String>) -> Result<Parsed, String> {
    let mut args = Args::default();
    let mut list = list.into_iter();
    while let Some(name) = list.next() {
        let mut value = || list.next().ok_or(format!("{name} needs a value"));
        match name.as_str() {
            "--demo" => args.demo = true,
            "--world" => {
                let name = value()?.replace('&', "n");
                let world = WORLDS.iter().position(|w| *w == name);
                args.world = Some(world.ok_or(format!("unknown world: {name}"))?);
            }
            "--lang" => {
                args.lang = Some(match value()?.as_str() {
                    "ru" => Lang::Ru,
                    "en" => Lang::En,
                    other => return Err(format!("unknown language: {other}")),
                })
            }
            "--home" => args.home = Some(value()?.into()),
            "--shot" => args.shot = Some(value()?.into()),
            "--gif" => args.gif = Some(value()?.into()),
            "--at" => args.at = number(&name, &value()?, 0.0, 86_400.0)?,
            "--seconds" => args.seconds = number(&name, &value()?, 0.1, 120.0)?,
            "--switch" => args.switch = Some(number(&name, &value()?, 1.0, 120.0)?),
            "--scale" => args.scale = number(&name, &value()?, 1.0, 8.0)? as i32,
            "--size" => {
                let text = value()?;
                let (w, h) = text.split_once('x').ok_or("--size looks like 640x360")?;
                args.size = (
                    number(&name, w, 640.0, 2000.0)? as i32,
                    number(&name, h, 360.0, 2000.0)? as i32,
                );
            }
            "--open" => {
                args.open = match value()?.as_str() {
                    "history" => Panel::History,
                    "help" => Panel::Help,
                    "board" => Panel::Board,
                    "task" => Panel::Task,
                    "result" => Panel::Result,
                    "card" => Panel::Card,
                    other => return Err(format!("unknown panel: {other}")),
                }
            }
            "-h" | "--help" => return Ok(Parsed::Say(HELP.to_string())),
            "-V" | "--version" => {
                return Ok(Parsed::Say(format!(
                    "blotfolk {}",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            "--licenses" | "--licences" => return Ok(Parsed::Say(LICENCES.to_string())),
            other => return Err(format!("unknown option: {other} (try --help)")),
        }
    }
    Ok(Parsed::Run(Box::new(args)))
}

fn number(name: &str, text: &str, min: f32, max: f32) -> Result<f32, String> {
    text.parse::<f32>()
        .ok()
        .filter(|n| (min..=max).contains(n))
        .ok_or(format!("{name}: a number from {min} to {max} is expected"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str) -> Result<Parsed, String> {
        parse(text.split_whitespace().map(str::to_string))
    }

    #[test]
    fn options_are_read() {
        let Ok(Parsed::Run(a)) = run("--demo --world dnd --shot a.png --at 12.5 --size 960x540")
        else {
            panic!("should parse");
        };
        assert!(a.demo);
        assert_eq!((a.world, a.at, a.size), (Some(1), 12.5, (960, 540)));
        assert_eq!(a.shot, Some("a.png".into()));
    }

    #[test]
    fn mistakes_are_explained() {
        assert!(run("--world mars").unwrap_err().contains("mars"));
        assert!(run("--at soon").unwrap_err().contains("--at"));
        assert!(run("--shot").unwrap_err().contains("--shot"));
        assert!(run("--what").unwrap_err().contains("--what"));
        assert!(matches!(run("--help"), Ok(Parsed::Say(_))));
    }

    #[test]
    fn the_licences_are_inside() {
        let Ok(Parsed::Say(text)) = run("--licenses") else {
            panic!("should be text");
        };
        for part in [
            "Blotfolk is under",
            "MIT License",
            "winit 0.",
            "Apache License",
        ] {
            assert!(text.contains(part), "{part}");
        }
    }
}

//! Work in progress.

use guild_core::event::Action;
use guild_core::stage::{Figure, Monster, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb};
use guild_kit::creature::{Art, Outfit};
use guild_kit::palette::figure_color;
use guild_kit::{Ink, Lang, Words, World};

pub struct Office;

const NOTHING: Art = Art {
    rows: &[],
    colors: &[],
    at: (0, 0),
};

static WORDS: Words = Words {
    world: "?",
    roles: ["?"; 8],
    lead: "?",
    actions: ["?"; 9],
    done: "?",
    failed: "?",
    limit: "?",
    stopped: "?",
    vanished: "?",
    projects: "?",
    everything: "?",
    working: "?",
    finished: "?",
    losses: "?",
    time: "?",
    tokens: "?",
    level: "?",
    history: "?",
    asking: "?",
    quiet: "?",
};

static INK: Ink = Ink {
    back: rgb(0x201A2C),
    panel: rgb(0x2C2540),
    raised: rgb(0x3A3254),
    active: rgb(0x54497A),
    border: rgb(0x151020),
    shine: rgb(0x5C5180),
    text: rgb(0xF4EEDF),
    dim: rgb(0xA79FBC),
    accent: rgb(0xF5B942),
    good: rgb(0x6CC24A),
    bad: rgb(0xE5484D),
    warn: rgb(0xF5B942),
};

impl World for Office {
    fn words(&self, _lang: Lang) -> &'static Words {
        &WORDS
    }
    fn ink(&self) -> &'static Ink {
        &INK
    }
    fn paint_around(&self, _c: &mut Canvas, _scene: Rect) {}
    fn paint_back(&self, _c: &mut Canvas) {}
    fn paint_front(&self, _c: &mut Canvas) {}
    fn paint_live(&self, _c: &mut Canvas, _stage: &Stage, _time: f32) {}
    fn paint_air(&self, _c: &mut Canvas, _stage: &Stage, _time: f32) {}
    fn paint_monster(&self, _c: &mut Canvas, _m: &Monster, _x: i32, _y: i32, _time: f32) {}
    fn outfit(&self, figure: Figure) -> Outfit {
        Outfit {
            skin: figure_color(figure),
            hat: None,
            hides_curl: false,
            chest: None,
            back: None,
        }
    }
    fn held(&self, _figure: Figure, _action: Action) -> Option<Art> {
        None
    }
    fn weapon(&self) -> Art {
        NOTHING
    }
    fn mug(&self) -> Art {
        NOTHING
    }
    fn parcel(&self) -> Art {
        NOTHING
    }
}

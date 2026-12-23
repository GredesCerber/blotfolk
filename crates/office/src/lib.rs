//! The office: a creative studio in a tall old town house, in the evening. Everything
//! is painted by code: walls and furniture in plain colours, then the light.

mod around;
mod boats;
mod colors;
mod held;
mod light;
mod monster;
mod neighbours;
mod outfits;
mod props;
mod rooms;
mod shell;
mod sky;
mod street;
mod words;

use guild_core::event::Action;
use guild_core::layout::{HEIGHT, WIDTH};
use guild_core::stage::{Figure, Monster, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, alpha, rgb};
use guild_kit::creature::{Art, Outfit};
use guild_kit::{Ink, Lang, Words, World};

use crate::light::Mood;
use crate::props::noise;
use crate::rooms::{lead, library, lounge, server, stairs, study, web, write};

pub struct Office;

static INK: Ink = Ink {
    back: rgb(0x1A1530),
    panel: rgb(0x2D2342),
    raised: rgb(0x3E3156),
    active: rgb(0x57416C),
    border: rgb(0x130E20),
    shine: rgb(0x6E5784),
    text: rgb(0xFBF0DC),
    dim: rgb(0xC6B9D2),
    accent: rgb(0xFFC45E),
    good: rgb(0x86D66E),
    bad: rgb(0xFF7468),
    warn: rgb(0xF8BC4C),
};

fn moods() -> Vec<Mood> {
    let mut all = shell::MOODS.to_vec();
    all.extend(library::MOODS);
    all.extend(web::MOODS);
    all.extend(study::MOODS);
    all.extend(lead::MOODS);
    all.extend(write::MOODS);
    all.extend(lounge::MOODS);
    all.extend(server::MOODS);
    all.extend(stairs::MOODS);
    all
}

/// Walls in the light, the evening in the windows, things in the light, lamps.
fn back(c: &mut Canvas) {
    let moods = moods();
    let sky = sky::behind_scene();
    let layer = |parts: &[fn(&mut Canvas)]| {
        let mut plain = Canvas::new(WIDTH, HEIGHT);
        for paint in parts {
            paint(&mut plain);
        }
        light::lit(&plain, &moods)
    };
    let walls = layer(&[
        library::wall,
        web::wall,
        study::wall,
        lead::wall,
        write::wall,
        lounge::wall,
        server::wall,
        stairs::wall,
        shell::paint,
    ]);
    c.blit(&walls, 0, 0);
    for glass in [
        library::glass,
        study::glass,
        lead::glass,
        write::glass,
        lounge::glass,
        stairs::glass,
    ] {
        glass(c, &sky);
    }
    let things = layer(&[
        library::things,
        web::things,
        study::things,
        lead::things,
        write::things,
        lounge::things,
        server::things,
        stairs::things,
    ]);
    c.blit(&things, 0, 0);
    for shine in [
        library::shine,
        web::shine,
        study::shine,
        lead::shine,
        write::shine,
        lounge::shine,
        server::shine,
        stairs::shine,
    ] {
        shine(c);
    }
}

fn front(c: &mut Canvas) {
    let mut plain = Canvas::new(WIDTH, HEIGHT);
    for paint in [study::front, lead::front, write::front] {
        paint(&mut plain);
    }
    c.blit(&light::lit(&plain, &moods()), 0, 0);
    study::front_shine(c);
}

impl World for Office {
    fn words(&self, lang: Lang) -> &'static Words {
        match lang {
            Lang::Ru => &words::RU,
            Lang::En => &words::EN,
        }
    }

    fn ink(&self) -> &'static Ink {
        &INK
    }

    fn paint_around(&self, c: &mut Canvas, scene: Rect) {
        around::paint(c, scene);
    }

    fn paint_back(&self, c: &mut Canvas) {
        back(c);
    }

    fn paint_front(&self, c: &mut Canvas) {
        front(c);
    }

    fn paint_live(&self, c: &mut Canvas, stage: &Stage, time: f32) {
        library::live(c, stage, time);
        web::live(c, stage, time);
        study::live(c, time);
        lead::live(c, stage, time);
        write::live(c, stage, time);
        lounge::live(c, stage, time);
        server::live(c, stage, time);
        stairs::live(c, time);
    }

    fn paint_air(&self, c: &mut Canvas, stage: &Stage, time: f32) {
        air(c, stage, time);
    }

    fn paint_monster(&self, c: &mut Canvas, monster: &Monster, x: i32, y: i32, time: f32) {
        monster::paint(c, monster, x, y, time);
    }

    fn outfit(&self, figure: Figure) -> Outfit {
        outfits::outfit(figure)
    }

    fn held(&self, figure: Figure, action: Action) -> Option<Art> {
        held::held(figure, action)
    }

    fn weapon(&self) -> Art {
        held::SWATTER
    }

    fn mug(&self) -> Art {
        held::MUG
    }

    fn parcel(&self) -> Art {
        held::PARCEL
    }
}

/// Dust that floats in the beams of the lamps: a few pixels, three steps a second.
fn air(c: &mut Canvas, stage: &Stage, time: f32) {
    const BEAMS: [(i32, i32, i32, i32); 6] = [
        (30, 136, 26, 44),
        (66, 136, 26, 44),
        (102, 136, 26, 44),
        (163, 38, 40, 48),
        (72, 30, 26, 40),
        (418, 226, 24, 40),
    ];
    let step = (time * 3.0) as i32;
    for (n, (x, y, w, h)) in BEAMS.into_iter().enumerate() {
        for k in 0..3 {
            let seed = noise(k, n as i32, 91) as i32;
            let fall = (step + seed) % (h * 2);
            let sway = (step / 3 + k) % 4;
            let px = x - w / 2 + (seed >> 5) % w + if sway == 3 { 1 } else { sway / 2 };
            let color = alpha(colors::BULB, if fall % 7 < 4 { 110 } else { 60 });
            c.set(px, y + fall / 2, color);
        }
    }
    // The red light of the alarm runs over the floor.
    if stage.monster.is_some_and(|m| m.beaten.is_none()) {
        let reach = [0, 14, 28, 14][(time * 6.0) as usize % 4];
        c.rect(392 + reach, 285, 36, 5, alpha(colors::LIGHT_RED, 40));
    }
}

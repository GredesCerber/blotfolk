//! The office draws at any time, for any crowd, in windows of any size.

use guild_core::event::Action;
use guild_core::layout::{HEIGHT, WIDTH};
use guild_core::stage::{Monster, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb};
use guild_kit::preview::{Crowd, scene, stage};
use guild_kit::{Lang, Words, World};
use guild_office::Office;

static OFFICE: Office = Office;

#[test]
fn every_crowd_is_drawn_at_any_time() {
    for crowd in [Crowd::Empty, Crowd::Normal, Crowd::Full] {
        for seconds in [0.0, 0.3, 5.0, 29.0] {
            let c = scene(&OFFICE, stage(crowd), seconds);
            let bare = c.pixels().iter().filter(|p| **p >> 24 != 255).count();
            assert_eq!(bare, 0, "{crowd:?} after {seconds} s has holes");
        }
    }
}

#[test]
fn the_still_picture_has_no_holes() {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    OFFICE.paint_back(&mut c);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            assert_eq!(c.get(x, y) >> 24, 255, "nothing painted at {x}, {y}");
        }
    }
}

#[test]
fn live_painting_survives_odd_times() {
    let stage = stage(Crowd::Full);
    let mut c = Canvas::new(WIDTH, HEIGHT);
    for time in [0.0, 0.01, 59.99, 86_400.0, 3_000_000.0] {
        OFFICE.paint_live(&mut c, &stage, time);
        OFFICE.paint_air(&mut c, &stage, time);
        OFFICE.paint_live(&mut c, &Stage::new(), time);
        OFFICE.paint_air(&mut c, &Stage::new(), time);
    }
}

#[test]
fn the_monster_lives_and_dies() {
    for (fought, beaten) in [
        (false, None),
        (true, None),
        (false, Some(())),
        (true, Some(())),
    ] {
        for k in 0..40 {
            let t = k as f32 * 0.05;
            let monster = Monster {
                age: t,
                beaten: beaten.map(|()| t),
                fought,
            };
            let mut c = Canvas::new(100, 100);
            OFFICE.paint_monster(&mut c, &monster, 50, 80, t);
            assert!(c.pixels().iter().any(|p| *p != 0), "nothing at {t}");
        }
    }
}

#[test]
fn the_street_fills_the_window() {
    let never = rgb(0x01FE02);
    for (w, h) in [
        (640, 360),
        (720, 400),
        (700, 420),
        (800, 450),
        (960, 540),
        (1000, 560),
        (480, 300),
    ] {
        let mut c = Canvas::new(w, h);
        c.clear(never);
        let at = Rect::new((w - WIDTH) / 2, (h - HEIGHT) / 2, WIDTH, HEIGHT);
        OFFICE.paint_around(&mut c, at);
        let left = c.pixels().iter().filter(|p| **p == never).count();
        assert_eq!(left, 0, "{w}x{h}");
        if w >= 640 {
            // Where the app puts it, beside its bars.
            let (x, y) = (150 + (w - 630) / 2, 24 + (h - 360) / 2);
            c.clear(never);
            OFFICE.paint_around(&mut c, Rect::new(x, y, WIDTH, HEIGHT));
            let left = c.pixels().iter().filter(|p| **p == never).count();
            assert_eq!(left, 0, "{w}x{h} in the app");
        }
    }
}

#[test]
fn words_are_there_in_both_languages() {
    for lang in [Lang::Ru, Lang::En] {
        let w: &Words = OFFICE.words(lang);
        let single = [
            w.world,
            w.lead,
            w.done,
            w.failed,
            w.limit,
            w.stopped,
            w.vanished,
            w.projects,
            w.everything,
            w.working,
            w.finished,
            w.losses,
            w.time,
            w.tokens,
            w.level,
            w.history,
            w.asking,
            w.quiet,
        ];
        for text in single.iter().chain(&w.roles).chain(&w.actions) {
            assert!(!text.trim().is_empty());
        }
        for role in w.roles {
            assert!(role.chars().count() <= 14, "{role} is too long");
        }
        assert_eq!(w.actions.len(), Action::ALL.len());
    }
}

#[test]
fn small_text_is_readable_on_the_panels() {
    let ink = OFFICE.ink();
    let light = |c: u32| {
        let part = |s: u32| {
            let v = f64::from((c >> s) & 255) / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
    };
    for paper in [ink.back, ink.panel, ink.raised, ink.active] {
        for text in [ink.text, ink.dim, ink.accent, ink.good, ink.warn] {
            let contrast = (light(text) + 0.05) / (light(paper) + 0.05);
            assert!(contrast >= 4.5, "{text:x} on {paper:x}: {contrast:.1}");
        }
    }
}

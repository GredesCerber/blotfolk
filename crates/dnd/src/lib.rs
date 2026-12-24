//! The fantasy world: an adventurers' guild hall, half tavern and half small castle, on
//! a moonlit night. One module per room; `colors` holds the palette, `paint` the light.

mod around;
mod castle;
mod caves;
mod colors;
mod council;
mod forge;
mod furniture;
mod library;
mod monster;
mod outfits;
mod paint;
mod scriptorium;
mod shell;
mod stairs;
mod tavern;
mod things;
mod tower;
mod village;
mod wayside;
mod words;

use guild_core::event::Action;
use guild_core::stage::{Figure, Monster, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::Rect;
use guild_kit::creature::{Art, Outfit};
use guild_kit::{Ink, Lang, Words, World};

pub struct Dnd;

impl World for Dnd {
    fn words(&self, lang: Lang) -> &'static Words {
        match lang {
            Lang::Ru => &words::RU,
            Lang::En => &words::EN,
        }
    }

    fn ink(&self) -> &'static Ink {
        &words::INK
    }

    fn paint_around(&self, c: &mut Canvas, scene: Rect) {
        around::paint(c, scene);
    }

    fn paint_back(&self, c: &mut Canvas) {
        library::back(c);
        tower::back(c);
        council::back(c);
        scriptorium::back(c);
        tavern::back(c);
        forge::back(c);
        stairs::back(c);
        shell::paint(c);
        stairs::flights(c);
    }

    fn paint_front(&self, c: &mut Canvas) {
        council::front(c);
        scriptorium::front(c);
        tower::front(c);
    }

    fn paint_live(&self, c: &mut Canvas, stage: &Stage, time: f32) {
        tower::live(c, stage, time);
        tavern::live(c, stage, time);
        forge::live(c, stage, time);
        council::live(c, stage, time);
        stairs::live(c, time);
        let rooms: [&[(furniture::Burn, i32, i32)]; 6] = [
            &library::FLAMES,
            &tower::FLAMES,
            &council::FLAMES,
            &tavern::FLAMES,
            &forge::FLAMES,
            &stairs::FLAMES,
        ];
        for (kind, x, y) in rooms.into_iter().flatten() {
            furniture::burn(c, *kind, (*x, *y), time);
        }
    }

    fn paint_air(&self, c: &mut Canvas, stage: &Stage, time: f32) {
        tower::air(c, stage, time);
        council::air(c, stage, time);
        scriptorium::air(c, stage, time);
        tavern::air(c, time);
        forge::air(c, stage, time);
    }

    fn paint_monster(&self, c: &mut Canvas, monster: &Monster, x: i32, y: i32, time: f32) {
        monster::paint(c, monster, x, y, time);
    }

    fn outfit(&self, figure: Figure) -> Outfit {
        outfits::outfit(figure)
    }

    fn held(&self, figure: Figure, action: Action) -> Option<Art> {
        things::held(figure, action)
    }

    fn weapon(&self) -> Art {
        things::SWORD
    }

    fn mug(&self) -> Art {
        things::MUG
    }

    fn parcel(&self) -> Art {
        things::TREASURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guild_core::event::{Outcome, Role};
    use guild_core::layout::{HEIGHT, WIDTH};
    use guild_kit::preview::{Crowd, scene, stage};

    static WORLD: Dnd = Dnd;

    #[test]
    fn every_crowd_is_painted_at_any_time() {
        for crowd in [Crowd::Empty, Crowd::Normal, Crowd::Full] {
            for seconds in [0.0, 0.7, 3.3, 11.9] {
                let picture = scene(&WORLD, stage(crowd), seconds);
                let holes = picture.pixels().iter().filter(|p| **p >> 24 != 255);
                assert_eq!(holes.count(), 0, "{crowd:?} after {seconds} s");
            }
        }
    }

    #[test]
    fn the_monster_lives_and_dies_inside_the_canvas() {
        for n in 0..40 {
            let t = n as f32 * 0.1;
            for (beaten, fought) in [(None, false), (None, true), (Some(t), false)] {
                let mut c = Canvas::new(80, 60);
                let monster = Monster {
                    age: t,
                    beaten,
                    fought,
                };
                WORLD.paint_monster(&mut c, &monster, 40, 56, t);
                if beaten.is_none() && t > 1.0 {
                    assert!(c.pixels().iter().filter(|p| **p >> 24 == 255).count() > 700);
                }
            }
        }
    }

    #[test]
    fn the_night_covers_a_window_of_any_size() {
        for (w, h) in [
            (640, 360),
            (720, 400),
            (700, 420),
            (800, 450),
            (960, 540),
            (1000, 560),
            (480, 300),
            (300, 200),
        ] {
            // In the middle of the canvas, and where the app puts it beside its panels.
            for (left, top, bottom) in [(0, 0, 0), (150, 24, 36)] {
                let mut c = Canvas::new(w, h);
                let x = left + (w - left - WIDTH) / 2;
                let y = top + (h - top - bottom - HEIGHT) / 2;
                WORLD.paint_around(&mut c, Rect::new(x, y, WIDTH, HEIGHT));
                let holes = c.pixels().iter().filter(|p| **p >> 24 != 255).count();
                assert_eq!(holes, 0, "{w}x{h} with the scene at {x}, {y}");
            }
        }
    }

    #[test]
    fn words_are_said_in_both_languages() {
        for lang in [Lang::Ru, Lang::En] {
            let w = WORLD.words(lang);
            let outcomes = [
                Outcome::Done,
                Outcome::Failed,
                Outcome::Limit,
                Outcome::Stopped,
                Outcome::Vanished,
            ];
            let all = Role::ALL
                .map(|r| w.role(r))
                .into_iter()
                .chain(Action::ALL.map(|a| w.action(a)))
                .chain(outcomes.map(|o| w.outcome(o)))
                .chain([
                    w.world,
                    w.lead,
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
                ]);
            for text in all {
                assert!(
                    !text.trim().is_empty() && !text.contains('?'),
                    "{lang:?}: {text:?}"
                );
            }
            assert!(Role::ALL.iter().all(|r| w.role(*r).chars().count() <= 14));
        }
    }

    #[test]
    fn eyes_stay_visible_under_every_hat() {
        for figure in [Figure::Lead]
            .into_iter()
            .chain(Role::ALL.map(Figure::Worker))
        {
            let Some(hat) = WORLD.outfit(figure).hat else {
                continue;
            };
            for (dy, row) in hat.rows.iter().enumerate() {
                for (dx, ch) in row.chars().enumerate() {
                    // The anchor is column 7, row 2 of the body.
                    let (x, y) = (7 + hat.at.0 + dx as i32, 2 + hat.at.1 + dy as i32);
                    let on_eye =
                        (4..8).contains(&y) && ((5..8).contains(&x) || (9..12).contains(&x));
                    assert!(!on_eye || ch == '.', "{figure:?} covers an eye at {x}, {y}");
                }
            }
        }
    }
}

//! The creatures: ink drops with a curl on top, big eyes and short limbs. The body and
//! its movement are the same in every world; a world dresses it with an [`Outfit`] and
//! puts things into its hand.

use guild_core::event::{Action, Outcome};
use guild_core::layout::Place;
use guild_core::stage::{Act, Actor, Figure};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, rgb, shade, tint};

use crate::palette::{OUTLINE, WHITE, banner_color};

/// A small picture made of characters; `.` is transparent.
#[derive(Clone, Copy, Debug)]
pub struct Art {
    pub rows: &'static [&'static str],
    pub colors: &'static [(char, Color)],
    /// Position of its top left corner relative to the anchor (see [`Outfit`]).
    pub at: (i32, i32),
}

impl Art {
    pub fn draw(&self, c: &mut Canvas, x: i32, y: i32) {
        c.sprite(self.rows, self.colors, x + self.at.0, y + self.at.1, false);
    }

    /// Draws it with the character `b` in the given colour, e.g. the project's banner.
    fn draw_with(&self, c: &mut Canvas, x: i32, y: i32, b: Color) {
        let mut colors = self.colors.to_vec();
        colors.push(('b', b));
        colors.push(('d', shade(b, 90)));
        c.sprite(self.rows, &colors, x + self.at.0, y + self.at.1, false);
    }
}

/// How a figure is dressed. All art is drawn for a creature that looks to the right.
/// In every piece `b` is the project's banner colour and `d` its darker shade.
///
/// Anchors: the head anchor is the middle of the forehead (hats sit with their brim on
/// it, `at.1` is negative), the chest anchor is the middle of the body below the face.
#[derive(Clone, Copy, Debug)]
pub struct Outfit {
    pub skin: Color,
    /// Drawn on the head, in front.
    pub hat: Option<Art>,
    /// The hat hides the curl.
    pub hides_curl: bool,
    /// Glasses, beard, tie, armour: over the body, anchored at the chest.
    pub chest: Option<Art>,
    /// Cape or backpack: behind the body, anchored at the chest.
    pub back: Option<Art>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Eyes {
    /// Pupil position inside the eye: x 0-1, y 0-2.
    Open(i32, i32),
    Closed,
    Happy,
    /// Tired or hurt.
    Cross,
}

/// Pixel offsets of the parts. Everything is drawn looking to the right.
#[derive(Clone, Copy, Debug)]
struct Pose {
    /// Up is negative.
    lift: i32,
    /// One row shorter: breathing out, a step, a hit.
    squash: bool,
    lean: i32,
    feet: [i32; 2],
    /// Offsets of the hands from their rest position beside the body.
    far: (i32, i32),
    near: (i32, i32),
    eyes: Eyes,
    mouth_open: bool,
}

const REST: Pose = Pose {
    lift: 0,
    squash: false,
    lean: 0,
    feet: [0, 0],
    far: (0, 0),
    near: (0, 0),
    eyes: Eyes::Open(1, 1),
    mouth_open: false,
};

/// Drawn size: a creature with a tall hat fits into this box, feet at `FEET`.
pub const BOX: (i32, i32) = (56, 56);
const FEET: (i32, i32) = (28, 48);

const BODY: [&str; 13] = [
    "....oooooo....",
    "..ooLLBBBBoo..",
    ".oLHLLBBBBBBo.",
    ".oLLLBBBBBBBo.",
    "oLLBBBBBBBBBSo",
    "oLBBBBBBBBBBSo",
    "oBBBBBBBBBBBSo",
    "oBBBBBBBBBBSSo",
    "oBBBBBBBBBBSSo",
    "oBBBBBBBBBSSSo",
    ".oBBBBBBBSSSo.",
    ".oSSBBBSSSSSo.",
    "..oooooooooo..",
];
const CURL: [&str; 5] = [
    "...ooo.", //
    "..oLBBo", //
    ".oLBooo", //
    ".oBBo..", //
    "oBBBBo.",
];

fn cycle(t: f32, speed: f32, steps: i32) -> i32 {
    ((t * speed) as i32).rem_euclid(steps)
}

fn pose_of(actor: &Actor, time: f32) -> Pose {
    let seed = actor.id.seed();
    let shift = (seed % 97) as f32 * 0.13;
    let t = time + shift;
    let mut p = REST;
    p.squash = cycle(t, 1.6, 4) == 0;
    // Blink every few seconds for a moment.
    let blink = (t * 0.31 + shift).fract() < 0.035;

    match actor.act {
        Act::Walk => {
            let k = cycle(t, 9.0, 4);
            p.squash = false;
            p.lift = if k % 2 == 1 { -1 } else { 0 };
            p.feet = match k {
                0 => [-2, 0],
                1 => [-1, -1],
                2 => [0, -2],
                _ => [-1, -1],
            };
            p.near = [(-1, 0), (0, 0), (1, 0), (0, 0)][k as usize];
            p.far = [(1, 0), (0, 0), (-1, 0), (0, 0)][k as usize];
            if actor.parcel {
                (p.near, p.far) = ((2, -3), (1, -3));
            }
            if actor.outcome().is_some_and(|o| !o.is_good()) {
                p.eyes = Eyes::Open(1, 2);
            }
        }
        Act::HandOver(at) => {
            let reach = if (0.3..1.0).contains(&at) { 4 } else { 2 };
            (p.near, p.far) = ((reach, -3), (reach - 1, -3));
            p.eyes = if at > 0.7 {
                Eyes::Happy
            } else {
                Eyes::Open(1, 1)
            };
            p.mouth_open = at > 0.7;
            p.lift = if at > 0.7 && cycle(at, 8.0, 2) == 0 {
                -2
            } else {
                0
            };
        }
        Act::Grief(Outcome::Limit, _) => {
            p.eyes = Eyes::Closed;
            p.squash = cycle(t, 0.9, 2) == 0;
            p.near = (0, 1);
            p.far = (0, 1);
        }
        Act::Grief(..) => {
            p.eyes = Eyes::Cross;
            p.squash = true;
            p.lean = 0;
            p.near = (0, 1);
            p.far = (0, 1);
        }
        Act::Poof(_) => p.eyes = Eyes::Cross,
        Act::Work => work_pose(&mut p, actor, t),
    }
    if blink && matches!(p.eyes, Eyes::Open(..)) {
        p.eyes = Eyes::Closed;
    }
    p
}

fn work_pose(p: &mut Pose, actor: &Actor, t: f32) {
    if actor.asking {
        // Waves with a raised hand: the person is needed.
        p.near = (1, -9 + cycle(t, 5.0, 2) * 2);
        p.mouth_open = cycle(t, 3.0, 2) == 0;
        p.eyes = Eyes::Open(0, 0);
        return;
    }
    if actor.place == Place::Fight {
        let k = cycle(t, 6.0, 6);
        p.near = [(3, -7), (4, -5), (6, -1), (6, 0), (4, -3), (3, -6)][k as usize];
        p.lean = [0, 1, 2, 2, 1, 0][k as usize];
        p.lift = if k == 1 { -2 } else { 0 };
        p.mouth_open = k > 1 && k < 4;
        return;
    }
    if actor.place == Place::Rest {
        // Sips from a mug now and then.
        if cycle(t, 0.45, 5) == 0 {
            p.near = (2, -4);
            p.eyes = Eyes::Closed;
        } else {
            p.near = (2, 0);
        }
        return;
    }
    match actor.action {
        Action::Thinking => {
            p.near = (3, -4);
            p.eyes = Eyes::Open(1, 0);
            if cycle(t, 0.4, 4) == 0 {
                p.eyes = Eyes::Open(0, 0);
            }
        }
        Action::Reading => {
            p.near = (3, -2);
            p.far = (2, -2);
            p.eyes = Eyes::Open(cycle(t, 1.7, 2), 2);
        }
        Action::Searching => {
            let k = cycle(t, 1.8, 4);
            p.near = [(3, -5), (4, -4), (4, -2), (4, -4)][k as usize];
            p.eyes = Eyes::Open(1, [0, 1, 2, 1][k as usize]);
            p.lean = i32::from(k == 2);
        }
        Action::Browsing => {
            let k = cycle(t, 2.4, 4);
            p.near = [(3, -4), (4, -5), (3, -6), (2, -5)][k as usize];
            p.far = [(3, -6), (2, -5), (3, -4), (4, -5)][k as usize];
        }
        Action::Writing => {
            let k = cycle(t, 7.0, 4);
            p.near = [(3, -2), (4, -1), (3, -1), (4, -2)][k as usize];
            p.far = [(3, -1), (3, -2), (4, -2), (3, -1)][k as usize];
            p.eyes = Eyes::Open(1, 2);
        }
        Action::Running => {
            let k = cycle(t, 5.0, 5);
            p.near = [(2, -7), (3, -6), (5, -2), (5, -1), (3, -4)][k as usize];
            p.lean = i32::from(k == 2 || k == 3);
            p.eyes = Eyes::Open(1, if k == 2 { 2 } else { 1 });
        }
        Action::Delegating => {
            p.near = (4, -5 + cycle(t, 3.0, 2));
            p.mouth_open = cycle(t, 4.0, 3) == 0;
        }
        Action::Waiting => {
            p.near = (1, 0);
            p.eyes = Eyes::Open(cycle(t, 0.5, 2), 1);
        }
        Action::Reporting => {
            (p.near, p.far) = ((2, -3), (1, -3));
            p.eyes = Eyes::Happy;
        }
    }
}

/// Draws an actor with its feet at `(x, y)`. `held` is the thing in its hand, anchored
/// at the hand; `scratch` is any canvas of at least [`BOX`] size, reused between calls.
pub fn draw(
    c: &mut Canvas,
    scratch: &mut Canvas,
    actor: &Actor,
    outfit: &Outfit,
    held: Option<Art>,
    time: f32,
    (x, y): (i32, i32),
) {
    scratch.clear(0);
    let pose = pose_of(actor, time);
    draw_right(scratch, &pose, outfit, held, banner_color(actor.banner));
    let whole = Rect::new(0, 0, BOX.0, BOX.1);
    let left = if actor.left {
        x - (BOX.0 - 1 - FEET.0)
    } else {
        x - FEET.0
    };
    match actor.act {
        Act::Poof(at) => {
            // Falls apart into every second pixel, then thinner, floating up.
            let keep = if at < 0.4 {
                2
            } else if at < 0.9 {
                3
            } else {
                5
            };
            let mut ghost = Canvas::new(BOX.0, BOX.1);
            for py in 0..BOX.1 {
                for px in 0..BOX.0 {
                    if (px * px * 3 + py * py * 5 + px * py) % 7 % keep == 0 {
                        ghost.set(px, py, scratch.get(px, py));
                    }
                }
            }
            c.blit_part(
                &ghost,
                whole,
                left,
                y - FEET.1 - (at * 9.0) as i32,
                actor.left,
            );
        }
        _ => c.blit_part(scratch, whole, left, y - FEET.1, actor.left),
    }
}

/// Soft shadow on the floor under an actor.
pub fn draw_shadow(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x - 6, y - 1, 12, 1, alpha(rgb(0x100A20), 90));
    c.rect(x - 8, y, 16, 1, alpha(rgb(0x100A20), 60));
}

fn draw_right(c: &mut Canvas, p: &Pose, outfit: &Outfit, held: Option<Art>, banner: Color) {
    let skin = outfit.skin;
    let (dark, light) = (shade(skin, 90), tint(skin, 90));
    let line = shade(skin, 190);
    let colors = [
        ('o', line),
        ('B', skin),
        ('S', dark),
        ('L', light),
        ('H', WHITE),
    ];
    let (fx, fy) = FEET;
    let squash = i32::from(p.squash);
    // Body box: 14 wide, 13 high (12 when squashed), one pixel above the floor.
    let left = fx - 7 + p.lean;
    let top = fy - 15 + p.lift + squash;
    let (chest_x, chest_y) = (left + 7, top + 9);

    if let Some(back) = &outfit.back {
        back.draw_with(c, chest_x, chest_y, banner);
    }
    hand(c, left + 11 + p.far.0, top + 7 + p.far.1, dark, line);
    for (i, lift) in p.feet.iter().enumerate() {
        let x = fx - 6 + 7 * i as i32;
        c.rect(x, fy - 3 + lift, 5, 3, line);
        c.rect(x + 1, fy - 3 + lift, 3, 2, dark);
    }
    if !outfit.hides_curl {
        c.sprite(&CURL, &colors, left + 3, top - 4, false);
    }
    for (i, row) in BODY.iter().enumerate() {
        let i = i as i32;
        if p.squash && i == 7 {
            continue;
        }
        let down = if p.squash && i > 7 { i - 1 } else { i };
        c.sprite(&[row], &colors, left, top + down, false);
    }
    if !outfit.hides_curl {
        // The curl grows out of the body without a seam.
        c.rect(left + 4, top, 4, 1, skin);
    }
    face(c, p, left, top, line);
    if let Some(chest) = &outfit.chest {
        chest.draw_with(c, chest_x, chest_y - squash, banner);
    }
    if let Some(hat) = &outfit.hat {
        hat.draw_with(c, left + 7, top + 2, banner);
    }
    let (hx, hy) = (left + 1 + p.near.0 * 2, top + 8 + p.near.1);
    // A hand that reaches out passes in front of the body to its right side.
    let hx = if p.near.0 >= 2 {
        left + 9 + p.near.0
    } else {
        hx
    };
    if let Some(art) = held {
        art.draw_with(c, hx + 2, hy + 1, banner);
    }
    hand(c, hx, hy, skin, line);
}

fn hand(c: &mut Canvas, x: i32, y: i32, color: Color, line: Color) {
    c.soft_rect(Rect::new(x, y, 4, 4), line);
    c.rect(x + 1, y + 1, 2, 2, color);
}

fn face(c: &mut Canvas, p: &Pose, left: i32, top: i32, line: Color) {
    let y = top + 4;
    for (i, x) in [left + 5, left + 9].into_iter().enumerate() {
        match p.eyes {
            Eyes::Open(px, py) => {
                c.rect(x, y, 3, 4, WHITE);
                c.rect(x + px, y + py, 2, 2, OUTLINE);
            }
            Eyes::Closed => c.rect(x - 1 + i as i32, y + 2, 3, 1, OUTLINE),
            Eyes::Happy => {
                let x = x - 1 + i as i32;
                c.set(x, y + 2, OUTLINE);
                c.set(x + 1, y + 1, OUTLINE);
                c.set(x + 2, y + 2, OUTLINE);
            }
            Eyes::Cross => {
                // Squeezed shut: "> <".
                let (x, back) = (x - 1 + i as i32, if i == 0 { 0 } else { 2 });
                c.set(x + back, y + 1, OUTLINE);
                c.set(x + 1, y + 2, OUTLINE);
                c.set(x + back, y + 3, OUTLINE);
            }
        }
    }
    if p.mouth_open {
        c.rect(left + 7, y + 5, 3, 2, line);
        c.set(left + 8, y + 6, rgb(0xE5707A));
    } else {
        c.rect(left + 7, y + 5, 2, 1, line);
    }
}

/// A whole creature at rest with its feet at `(x, y)`, looking to the right.
pub fn draw_still(c: &mut Canvas, outfit: &Outfit, banner: Color, x: i32, y: i32) {
    let mut whole = Canvas::new(BOX.0, BOX.1);
    draw_right(&mut whole, &REST, outfit, None, banner);
    c.blit(&whole, x - FEET.0, y - FEET.1);
}

/// Portrait for panels: the head and shoulders in a 20x20 box.
pub fn portrait(c: &mut Canvas, figure: Figure, outfit: &Outfit, x: i32, y: i32, banner: Color) {
    let _ = figure;
    let mut whole = Canvas::new(BOX.0, BOX.1);
    draw_right(&mut whole, &REST, outfit, None, banner);
    c.blit_part(
        &whole,
        Rect::new(FEET.0 - 10, FEET.1 - 23, 20, 20),
        x,
        y,
        false,
    );
}

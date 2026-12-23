//! What a world must provide. Everything it knows arrives through [`Stage`]; it holds
//! no state of its own, so worlds can be switched at any moment.

use guild_core::event::Action;
use guild_core::stage::{Effect, Figure, Monster, Stage};
use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect};

use crate::creature::{Art, Outfit};
use crate::words::{Lang, Words};

/// Sizes of the panels around the scene: left column, top bar, bottom strip. The worlds
/// need them to know which part of the surroundings is seen.
pub const PANELS: (i32, i32, i32) = (150, 24, 36);

/// Colours of the interface panels.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    /// Window background around the scene and under the panels.
    pub back: Color,
    pub panel: Color,
    /// Rows and buttons on a panel.
    pub raised: Color,
    /// Selected or pointed at.
    pub active: Color,
    pub border: Color,
    /// Light edge on top of raised things.
    pub shine: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub good: Color,
    pub bad: Color,
    pub warn: Color,
}

pub trait World: Sync {
    fn words(&self, lang: Lang) -> &'static Words;
    fn ink(&self) -> &'static Ink;

    /// What is seen around the building when the window is larger than the scene.
    /// `scene` is where the scene will be drawn on the canvas.
    fn paint_around(&self, c: &mut Canvas, scene: Rect);

    /// Everything that never moves, behind the actors. Painted once and kept.
    fn paint_back(&self, c: &mut Canvas);
    /// Furniture that hides the lower half of actors at `behind` spots. Painted once on
    /// a transparent canvas and kept.
    fn paint_front(&self, c: &mut Canvas);

    /// Things that move behind the actors: screens, fire, the door.
    fn paint_live(&self, c: &mut Canvas, stage: &Stage, time: f32);
    /// Things that move in front of the actors: light, dust, steam.
    fn paint_air(&self, c: &mut Canvas, stage: &Stage, time: f32);
    /// The monster of failed checks with its feet at `(x, y)`, looking to the left.
    fn paint_monster(&self, c: &mut Canvas, monster: &Monster, x: i32, y: i32, time: f32);
    /// A short effect; the default drawing is in [`crate::scene::spark`].
    fn paint_effect(&self, c: &mut Canvas, effect: &Effect) {
        crate::scene::spark(c, effect);
    }

    fn outfit(&self, figure: Figure) -> Outfit;
    /// The thing in the hand for an action, anchored at the hand.
    fn held(&self, figure: Figure, action: Action) -> Option<Art>;
    /// The weapon against the monster.
    fn weapon(&self) -> Art;
    /// The mug of those who rest.
    fn mug(&self) -> Art;
    /// The result an agent carries to its chat.
    fn parcel(&self) -> Art;
}

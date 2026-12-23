//! What both worlds share: the creatures, the bubbles over their heads, the way a
//! scene is put together, and the list of things a world must provide.

pub mod creature;
pub mod emote;
pub mod palette;
pub mod preview;
pub mod scene;
pub mod words;
pub mod world;

pub use creature::{Art, Outfit};
pub use words::{Lang, Words};
pub use world::{Ink, PANELS, World};

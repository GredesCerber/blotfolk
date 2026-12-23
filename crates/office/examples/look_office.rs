//! Draws this world for a look: `look_office <folder>`.

use std::path::Path;

use guild_gfx::canvas::Rect;
use guild_gfx::export::save_png;
use guild_kit::preview::{Crowd, scene, stage, wardrobe};
use guild_office::Office;

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or(".".into());
    let out = |name: &str| Path::new(&folder).join(name);
    static WORLD: Office = Office;
    for (name, crowd) in [
        ("empty", Crowd::Empty),
        ("normal", Crowd::Normal),
        ("full", Crowd::Full),
    ] {
        let picture = scene(&WORLD, stage(crowd), 0.4);
        save_png(&picture.scaled(3), &out(&format!("{name}.png")))?;
        if crowd == Crowd::Normal {
            // Close-ups of the six rooms and the stairs.
            for floor in 0..3 {
                for (side, x) in [("left", 0), ("mid", 160), ("right", 270)] {
                    let part = picture.crop(Rect::new(x, 6 + 94 * floor, 210, 100));
                    let level = 2 - floor;
                    save_png(&part.scaled(5), &out(&format!("floor{level}-{side}.png")))?;
                }
            }
        }
    }
    save_png(&wardrobe(&WORLD).scaled(3), &out("wardrobe.png"))
}

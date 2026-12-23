//! Draws the icon of the exe: `make_icon <file.ico>`.

use std::io;

use guild_core::event::Role;
use guild_core::stage::Figure;
use guild_gfx::Canvas;
use guild_gfx::canvas::{Rect, rgb};
use guild_gfx::export::save_png;
use guild_kit::Outfit;
use guild_kit::creature::draw_still;
use guild_kit::palette::{banner_color, figure_color};

fn main() -> io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("icon.ico".into());
    let figure = Figure::Worker(Role::Maker);
    let outfit = Outfit {
        skin: figure_color(figure),
        hat: None,
        hides_curl: false,
        chest: None,
        back: None,
    };
    let mut creature = Canvas::new(20, 20);
    draw_still(&mut creature, &outfit, banner_color(1), 9, 20);
    let mut files = Vec::new();
    for (size, scale) in [(16, 1), (24, 1), (32, 1), (48, 2), (64, 3), (256, 10)] {
        let mut c = Canvas::new(size, size);
        if size >= 48 {
            // Room for a lit doorway behind it.
            let r = Rect::new(0, 0, size, size);
            c.soft_rect(r, rgb(0x2C2540));
            c.soft_rect(r.inset(size / 24), rgb(0x4A3F6B));
            c.disc(size / 2, size * 9 / 20, size * 2 / 5, rgb(0x6A5A92));
        }
        let big = creature.scaled(scale);
        let at = (size - big.width()) / 2;
        // The creature is 19 high: it stands a little below the middle.
        c.blit(&big, at, (size - big.height()) / 2 - scale / 2);
        let temp = std::env::temp_dir().join(format!("guild-icon-{size}.png"));
        save_png(&c, &temp)?;
        files.push((size, std::fs::read(&temp)?));
        std::fs::remove_file(&temp)?;
    }
    let count = files.len() as u16;
    let mut out: Vec<u8> = [0u16, 1, count]
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect();
    let mut offset = 6 + 16 * files.len() as u32;
    for (size, png) in &files {
        let side = if *size == 256 { 0 } else { *size as u8 };
        out.extend([side, side, 0, 0, 1, 0, 32, 0]);
        out.extend((png.len() as u32).to_le_bytes());
        out.extend(offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in files {
        out.extend(png);
    }
    std::fs::write(path, out)
}

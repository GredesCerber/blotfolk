//! Pictures without a window: PNG and GIF files.

use std::fs::File;
use std::io::{self, BufWriter};
use std::path::Path;

use crate::canvas::Canvas;

/// Writes the canvas as an RGBA PNG.
pub fn save_png(canvas: &Canvas, path: &Path) -> io::Result<()> {
    let mut enc = png::Encoder::new(
        BufWriter::new(File::create(path)?),
        canvas.width() as u32,
        canvas.height() as u32,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(io::Error::other)?;
    let bytes: Vec<u8> = canvas
        .pixels()
        .iter()
        .flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8])
        .collect();
    writer.write_image_data(&bytes).map_err(io::Error::other)
}

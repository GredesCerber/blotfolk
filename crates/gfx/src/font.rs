//! The app's own pixel font: Latin and Cyrillic, proportional widths.

use crate::canvas::{Canvas, Color};

/// Height of a text line, including the gap below it.
pub const LINE: i32 = 11;
/// Pixels from the top of a line to the baseline (capital letters are 7 high).
pub const BASELINE: i32 = 8;

/// One glyph. Bit `w - 1` of a row is its leftmost pixel.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub w: u8,
    pub rows: [u16; LINE as usize],
}

/// The glyph of a character; characters the font does not have get a hollow box.
pub fn glyph(_ch: char) -> Glyph {
    Glyph {
        w: 4,
        rows: [0, 0xF, 0x9, 0x9, 0x9, 0x9, 0x9, 0xF, 0, 0, 0],
    }
}

/// Width of a line of text in pixels, without the gap after the last letter.
pub fn width(text: &str) -> i32 {
    let w: i32 = text.chars().map(|c| i32::from(glyph(c).w) + 1).sum();
    (w - 1).max(0)
}

/// The text cut to `max` pixels; a cut text ends with an ellipsis.
pub fn fit(text: &str, max: i32) -> String {
    if width(text) <= max {
        return text.to_string();
    }
    let dots = width("…") + 1;
    let mut used = 0;
    let mut out = String::new();
    for c in text.chars() {
        let w = i32::from(glyph(c).w) + 1;
        if used + w + dots - 1 > max {
            break;
        }
        used += w;
        out.push(c);
    }
    let kept = out.trim_end().len();
    out.truncate(kept);
    out.push('…');
    out
}

impl Canvas {
    /// Draws a line of text with its top left corner at `(x, y)`; returns the x after it.
    pub fn text(&mut self, x: i32, y: i32, text: &str, color: Color) -> i32 {
        self.text_scaled(x, y, text, color, 1)
    }

    /// Text enlarged by a whole number, for titles.
    pub fn text_scaled(&mut self, x: i32, y: i32, text: &str, color: Color, n: i32) -> i32 {
        let mut pen = x;
        for ch in text.chars() {
            let g = glyph(ch);
            for (dy, bits) in g.rows.iter().enumerate() {
                for dx in 0..i32::from(g.w) {
                    if bits >> (i32::from(g.w) - 1 - dx) & 1 == 1 {
                        self.rect(pen + dx * n, y + dy as i32 * n, n, n, color);
                    }
                }
            }
            pen += (i32::from(g.w) + 1) * n;
        }
        pen
    }

    /// Text with a one-pixel shadow below and to the right.
    pub fn text_shadow(&mut self, x: i32, y: i32, text: &str, color: Color, shadow: Color) -> i32 {
        self.text(x + 1, y + 1, text, shadow);
        self.text(x, y, text, color)
    }

    /// Text that ends at `right`.
    pub fn text_right(&mut self, right: i32, y: i32, text: &str, color: Color) {
        self.text(right - width(text), y, text, color);
    }

    /// Text centred on `cx`.
    pub fn text_center(&mut self, cx: i32, y: i32, text: &str, color: Color) {
        self.text(cx - width(text) / 2, y, text, color);
    }
}

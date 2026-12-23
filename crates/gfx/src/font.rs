//! The app's own pixel font: Latin and Cyrillic, proportional widths.
//!
//! The letters are drawn as rows of `#` and `.` in `font/glyphs.txt`. They are turned into
//! bits once, on first use; after that a letter is found by index or by binary search.

use std::sync::OnceLock;

use crate::canvas::{Canvas, Color};

/// Height of a text line, including the gap below it.
pub const LINE: i32 = 11;
/// Pixels from the top of a line to the baseline (capital letters are 7 high).
pub const BASELINE: i32 = 8;

/// One glyph. Bit `w - 1` of a row is its leftmost pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub w: u8,
    pub rows: [u16; LINE as usize],
}

const DRAWINGS: &str = include_str!("font/glyphs.txt");
/// Rows drawn for each glyph; the last row of a line is the gap and always empty.
const DRAWN_ROWS: usize = LINE as usize - 1;

/// Stands for characters the font does not have.
const HOLLOW_BOX: Glyph = Glyph {
    w: 4,
    rows: [0, 0xF, 0x9, 0x9, 0x9, 0x9, 0x9, 0xF, 0, 0, 0],
};

struct Font {
    /// Latin (U+0000-00FF), then Cyrillic (U+0400-04FF), found by index.
    letters: [Glyph; 512],
    /// Everything else, sorted for binary search.
    signs: Vec<(char, Glyph)>,
}

impl Font {
    fn new(drawn: Vec<(char, Glyph)>) -> Self {
        let mut font = Font {
            letters: [HOLLOW_BOX; 512],
            signs: Vec::new(),
        };
        for (ch, glyph) in drawn {
            match letter_index(ch) {
                Some(i) => font.letters[i] = glyph,
                None => font.signs.push((ch, glyph)),
            }
        }
        font.signs.sort_unstable_by_key(|&(ch, _)| ch);
        font
    }

    fn glyph(&self, ch: char) -> Glyph {
        if let Some(i) = letter_index(ch) {
            return self.letters[i];
        }
        self.signs
            .binary_search_by_key(&ch, |&(c, _)| c)
            .map_or(HOLLOW_BOX, |i| self.signs[i].1)
    }
}

fn letter_index(ch: char) -> Option<usize> {
    match ch as usize {
        code @ 0..0x100 => Some(code),
        code @ 0x400..0x500 => Some(code - 0x400 + 0x100),
        _ => None,
    }
}

/// Reads the drawings; the format is described at the top of `glyphs.txt`.
fn parse(drawings: &str) -> Result<Vec<(char, Glyph)>, String> {
    let mut lines = drawings
        .lines()
        .filter(|l| !l.trim().is_empty() && *l != "//" && !l.starts_with("// "));
    let mut drawn = Vec::new();
    while let Some(names) = lines.next() {
        let mut block = Vec::new();
        for name in names.split_whitespace() {
            let ch = named_char(name).ok_or(format!("not a character: {name}"))?;
            let rows = [0; LINE as usize];
            block.push((ch, Glyph { w: 0, rows }));
        }
        for y in 0..DRAWN_ROWS {
            let row = lines.next().unwrap_or_default();
            if row.split_whitespace().count() != block.len() {
                return Err(format!("row {y} under {names} has a wrong number of cells"));
            }
            for ((ch, glyph), cell) in block.iter_mut().zip(row.split_whitespace()) {
                if y == 0 {
                    glyph.w = cell.len() as u8;
                }
                if cell.len() != usize::from(glyph.w) || cell.len() > 16 {
                    return Err(format!("row {y} of {ch} has a wrong width"));
                }
                for pixel in cell.chars() {
                    let ink = match pixel {
                        '#' => 1,
                        '.' => 0,
                        _ => return Err(format!("row {y} of {ch} has a stray {pixel}")),
                    };
                    glyph.rows[y] = glyph.rows[y] << 1 | ink;
                }
            }
        }
        drawn.append(&mut block);
    }
    Ok(drawn)
}

/// A character written as itself or as `U+XXXX`.
fn named_char(name: &str) -> Option<char> {
    if let Some(hex) = name.strip_prefix("U+") {
        return char::from_u32(u32::from_str_radix(hex, 16).ok()?);
    }
    let mut chars = name.chars();
    chars.next().filter(|_| chars.next().is_none())
}

/// The glyph of a character; characters the font does not have get a hollow box.
pub fn glyph(ch: char) -> Glyph {
    static FONT: OnceLock<Font> = OnceLock::new();
    FONT.get_or_init(|| Font::new(parse(DRAWINGS).expect("the tests read the same drawings")))
        .glyph(ch)
}

/// Width of a line of text in pixels, without the gap after the last letter.
pub fn width(text: &str) -> i32 {
    let w: i32 = text.chars().map(|c| i32::from(glyph(c).w) + 1).sum();
    (w - 1).max(0)
}

/// The text cut to `max` pixels; a cut text ends with an ellipsis. Where even the ellipsis
/// does not fit, nothing is left.
pub fn fit(text: &str, max: i32) -> String {
    if width(text) <= max {
        return text.to_string();
    }
    if width("…") > max {
        return String::new();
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

#[cfg(test)]
mod tests {
    use super::*;

    const PROMISED: [&str; 7] = [
        " !\"#$%&'()*+,-./0123456789:;<=>?@[\\]^_`{|}~",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz",
        "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя",
        "ӘәҒғҚқҢңӨөҰұҮүҺһІі",
        "«»—–…№•·“”‘’„°×÷±€\u{A0}\u{202F}",
        "←→↑↓▶⏸⏹↻✓✗★☆♥⚠⏱●○◆▲▼◀∞",
        "éèüöäçñß",
    ];

    fn drawn() -> Vec<(char, Glyph)> {
        parse(DRAWINGS).unwrap()
    }

    fn ink(g: Glyph) -> u32 {
        g.rows.iter().map(|r| r.count_ones()).sum()
    }

    #[test]
    fn every_promised_character_is_drawn() {
        for ch in PROMISED.iter().flat_map(|s| s.chars()) {
            assert_ne!(glyph(ch), HOLLOW_BOX, "{ch:?} has no drawing");
            assert_eq!(ink(glyph(ch)) == 0, ch.is_whitespace(), "{ch:?}");
        }
        for ascii in ' '..='~' {
            assert!(PROMISED.iter().any(|s| s.contains(ascii)), "{ascii:?}");
        }
    }

    #[test]
    fn lookup_returns_the_drawing_of_that_character() {
        let drawn = drawn();
        for &(ch, g) in &drawn {
            assert_eq!(glyph(ch), g, "{ch:?} is drawn twice or found wrongly");
        }
        for ch in ['漢', '\u{0}', '\u{4FF}', '\u{10FFFF}'] {
            assert_eq!(glyph(ch), HOLLOW_BOX);
        }
    }

    #[test]
    fn glyphs_stay_inside_their_cell() {
        for (ch, g) in drawn() {
            assert!((1..=9).contains(&g.w), "{ch:?} is {} wide", g.w);
            assert!(g.rows.iter().all(|r| r >> g.w == 0), "{ch:?} is too wide");
            assert_eq!(g.rows[LINE as usize - 1], 0, "{ch:?} fills the line gap");
        }
    }

    #[test]
    fn no_empty_columns_at_the_sides_of_letters() {
        for (ch, g) in drawn().into_iter().filter(|(ch, _)| ch.is_alphabetic()) {
            let all = g.rows.iter().fold(0, |a, r| a | r);
            assert!(all & 1 == 1 && all >> (g.w - 1) == 1, "{ch:?} has a gap");
        }
    }

    #[test]
    fn capitals_and_digits_stand_on_the_baseline() {
        for ch in ('A'..='Z').chain('0'..='9').chain('А'..='Я') {
            let rows = glyph(ch).rows;
            assert_ne!(rows[BASELINE as usize - 1], 0, "{ch} floats");
            assert_ne!(rows[1], 0, "{ch} is too low");
            let tail = rows[BASELINE as usize] != 0;
            assert_eq!(tail, "ДЦЩ".contains(ch), "{ch} below the baseline");
        }
    }

    #[test]
    fn digits_have_one_width() {
        for digit in '0'..='9' {
            assert_eq!(glyph(digit).w, glyph('0').w, "{digit}");
        }
        assert_eq!(width("1:11:11"), width("2:48:07"));
        assert_ne!(glyph('0').w, glyph('O').w);
    }

    /// Only letters that are written the same way in both alphabets may share a drawing.
    #[test]
    fn different_letters_look_different() {
        const TWINS: [&str; 26] = [
            "AА",
            "BВ",
            "CС",
            "EЕ",
            "HНҢ",
            "IІ",
            "KК",
            "MМ",
            "OО",
            "PР",
            "TТ",
            "XХ",
            "YҮ",
            "aа",
            "cс",
            "eе",
            "hһ",
            "iі",
            "oо",
            "pр",
            "xх",
            "yу",
            "ëё",
            "ïї",
            "-\u{2011}",
            "–−",
        ];
        let drawn = drawn();
        for (i, (a, ga)) in drawn.iter().enumerate() {
            for (b, _) in drawn[i + 1..].iter().filter(|(_, gb)| ga == gb) {
                let twins = TWINS.iter().any(|t| t.contains(*a) && t.contains(*b));
                assert!(twins, "{a:?} and {b:?} look the same");
            }
        }
    }

    #[test]
    fn mistakes_in_the_drawings_are_reported() {
        let rows = |row: &str, n: usize| format!("{row}\n").repeat(n);
        assert!(parse(&format!("a\n{}", rows("#.", 10))).is_ok());
        assert!(parse(&format!("ab\n{}", rows("#.", 10))).is_err());
        assert!(parse(&format!("a b\n{}", rows("#.", 10))).is_err());
        assert!(parse(&format!("a\n{}", rows("#.", 9))).is_err());
        assert!(parse(&format!("a\n{}#\n", rows("#.", 9))).is_err());
        assert!(parse(&format!("a\n{}", rows("#o", 10))).is_err());
        assert!(parse(&format!("a\n{}", rows(&"#".repeat(17), 10))).is_err());
    }

    #[test]
    fn width_counts_gaps_between_letters_only() {
        assert_eq!(width(""), 0);
        assert_eq!(width("о"), 4);
        assert_eq!(width("он"), 9);
        let mut canvas = Canvas::new(40, 12);
        let after = canvas.text(3, 0, "он", 0xFFFF_FFFF);
        assert_eq!(after, 3 + width("он") + 1);
        assert_eq!(
            canvas.text_scaled(0, 0, "он", 0xFFFF_FFFF, 3),
            3 * (width("он") + 1)
        );
    }

    #[test]
    fn text_puts_the_pixels_of_the_drawing() {
        let mut canvas = Canvas::new(8, 12);
        canvas.text(1, 0, "г", 0xFFFF_FFFF);
        let row = |y| (0..8).map(|x| canvas.get(x, y) != 0).collect::<Vec<_>>();
        assert_eq!(row(3)[..5], [false, true, true, true, false]);
        assert_eq!(row(7)[..5], [false, true, false, false, false]);
        assert!(!row(2).contains(&true) && !row(8).contains(&true));
    }

    #[test]
    fn fit_never_exceeds_the_limit() {
        for text in ["Проверить миграцию базы", "a b  c", "……", "漢字", "i"]
        {
            for max in 0..=width(text) + 3 {
                let cut = fit(text, max);
                assert!(width(&cut) <= max, "{cut:?} does not fit {max}");
                if width(text) <= max {
                    assert_eq!(cut, text);
                } else if max >= width("…") {
                    assert!(cut.ends_with('…'), "{cut:?} at {max}");
                } else {
                    assert_eq!(cut, "");
                }
            }
        }
        assert_eq!(fit("text", -5), "");
        assert_eq!(fit("", 0), "");
    }

    #[test]
    fn fit_leaves_no_space_before_the_ellipsis() {
        let max = width("база …");
        assert_eq!(fit("база данных", max), "база…");
    }
}

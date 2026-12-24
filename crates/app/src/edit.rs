//! A small text field: typing, moving, deleting, pasting, wrapping. Knows nothing about
//! the window or the clipboard.

use guild_gfx::font;

/// Longer texts are cut. The text goes to Claude in a link that takes about 14,000
/// characters, folder included, and a Russian letter is six of them there.
const LONGEST: usize = 13_000;

/// What a character takes in a link.
fn cost(c: char) -> usize {
    match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => 1,
        _ => 3 * c.len_utf8(),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextField {
    text: String,
    /// Byte position, always between two characters.
    caret: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    Up,
    Down,
    LineStart,
    LineEnd,
}

impl TextField {
    pub fn new(text: &str) -> Self {
        let mut field = Self::default();
        field.insert(text);
        field
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// Puts typed or pasted text at the caret. False when not all of it had room.
    pub fn insert(&mut self, text: &str) -> bool {
        let mut room = LONGEST.saturating_sub(self.text.chars().map(cost).sum());
        let mut fits = true;
        let clean: String = text
            .replace("\r\n", "\n")
            .chars()
            .map(|c| if c == '\t' { ' ' } else { c })
            .filter(|c| *c == '\n' || !c.is_control())
            .map_while(|c| {
                fits = cost(c) <= room;
                room = room.saturating_sub(cost(c));
                fits.then_some(c)
            })
            .collect();
        self.text.insert_str(self.caret, &clean);
        self.caret += clean.len();
        fits
    }

    pub fn backspace(&mut self) {
        let from = self.before(self.caret);
        self.text.drain(from..self.caret);
        self.caret = from;
    }

    pub fn delete(&mut self) {
        let to = self.after(self.caret);
        self.text.drain(self.caret..to);
    }

    /// Deletes back to the beginning of the word.
    pub fn delete_word(&mut self) {
        let from = self.word_left();
        self.text.drain(from..self.caret);
        self.caret = from;
    }

    fn before(&self, at: usize) -> usize {
        let last = self.text[..at].chars().next_back();
        at - last.map_or(0, char::len_utf8)
    }

    fn after(&self, at: usize) -> usize {
        let next = self.text[at..].chars().next();
        at + next.map_or(0, char::len_utf8)
    }

    fn word_left(&self) -> usize {
        let head = self.text[..self.caret].trim_end();
        head.rfind(char::is_whitespace)
            .map_or(0, |at| self.after(at))
    }

    fn word_right(&self) -> usize {
        let tail = &self.text[self.caret..];
        let word = tail.trim_start();
        let skipped = tail.len() - word.len();
        let len = word.find(char::is_whitespace).unwrap_or(word.len());
        self.caret + skipped + len
    }

    /// Lines as they are shown, as byte ranges. A space or a line break at the end of a
    /// line belongs to no line.
    pub fn lines(&self, width: i32) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut start = 0;
        let mut used = 0;
        let mut space = None;
        for (at, c) in self.text.char_indices() {
            if c == '\n' {
                out.push((start, at));
                (start, used, space) = (at + 1, 0, None);
                continue;
            }
            used += i32::from(font::glyph(c).w) + 1;
            if c == ' ' {
                space = Some(at);
            }
            if used > width && at > start {
                let (end, next) = match space {
                    Some(s) if s > start => (s, s + 1),
                    _ => (at, at),
                };
                out.push((start, end));
                start = next;
                used = font::width(&self.text[start..at + c.len_utf8()]) + 1;
                space = None;
            }
        }
        out.push((start, self.text.len()));
        out
    }

    /// Line number of the caret and the text before it in that line.
    pub fn caret_in(&self, lines: &[(usize, usize)]) -> (usize, &str) {
        let line = lines
            .iter()
            .rposition(|(start, _)| *start <= self.caret)
            .unwrap_or(0);
        let start = lines.get(line).map_or(0, |l| l.0);
        (line, &self.text[start..self.caret])
    }

    pub fn go(&mut self, step: Move, width: i32) {
        let lines = self.lines(width);
        let (line, head) = self.caret_in(&lines);
        let column = font::width(head);
        self.caret = match step {
            Move::Left => self.before(self.caret),
            Move::Right => self.after(self.caret),
            Move::WordLeft => self.word_left(),
            Move::WordRight => self.word_right(),
            Move::LineStart => lines[line].0,
            Move::LineEnd => lines[line].1.max(self.caret.min(lines[line].1)),
            Move::Up if line > 0 => self.nearest(lines[line - 1], column),
            Move::Up => 0,
            Move::Down if line + 1 < lines.len() => self.nearest(lines[line + 1], column),
            Move::Down => self.text.len(),
        };
    }

    /// Puts the caret to a point: line number and pixels from the left.
    pub fn click(&mut self, line: usize, x: i32, width: i32) {
        let lines = self.lines(width);
        let line = line.min(lines.len() - 1);
        self.caret = self.nearest(lines[line], x);
    }

    /// The position in a line that is closest to `x` pixels.
    fn nearest(&self, (start, end): (usize, usize), x: i32) -> usize {
        let mut best = (i32::MAX, start);
        let mut at = start;
        loop {
            let far = (font::width(&self.text[start..at]) - x).abs();
            if far < best.0 {
                best = (far, at);
            }
            if at >= end {
                return best.1;
            }
            at = self.after(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_and_deleting() {
        let mut f = TextField::default();
        f.insert("Привет мир");
        f.go(Move::WordLeft, 500);
        f.insert("большой ");
        assert_eq!(f.text(), "Привет большой мир");
        f.backspace();
        f.delete();
        assert_eq!(f.text(), "Привет большойир");
        f.delete_word();
        assert_eq!(f.text(), "Привет ир");
        f.go(Move::LineStart, 500);
        f.backspace();
        f.delete();
        assert_eq!(f.text(), "ривет ир");
    }

    #[test]
    fn pasting_is_cleaned_and_limited() {
        let mut f = TextField::new("a\r\nb\tc\u{7}");
        assert_eq!(f.text(), "a\nb c");
        assert!(f.insert("x"));
        assert!(!f.insert(&"ы".repeat(LONGEST)));
        // Six characters of a link for a letter.
        let letters = f.text().chars().count();
        assert!((2_100..2_180).contains(&letters), "{letters}");
        assert!(!f.insert("ы"));
        f.backspace();
        assert!(f.insert("ы"));
    }

    #[test]
    fn wrapped_lines_lose_nothing() {
        let f = TextField::new("раз два три четыре пять\n\nшестьсемьвосемьдевятьдесять");
        let lines = f.lines(60);
        assert!(lines.len() > 5);
        let mut back = String::new();
        for (start, end) in &lines {
            assert!(font::width(&f.text()[*start..*end]) <= 60);
            back.push_str(&f.text()[*start..*end]);
        }
        let plain = |s: &str| s.replace([' ', '\n'], "");
        assert_eq!(plain(&back), plain(f.text()));
    }

    #[test]
    fn the_caret_walks_everywhere_without_falling() {
        let mut f = TextField::new("раз два три\nчетыре\n\nпять шесть семь");
        for step in [
            Move::Up,
            Move::Left,
            Move::Up,
            Move::LineEnd,
            Move::Down,
            Move::WordRight,
            Move::Down,
            Move::Down,
            Move::Right,
            Move::Up,
            Move::LineStart,
            Move::Up,
            Move::Up,
            Move::Up,
            Move::WordLeft,
            Move::Left,
        ] {
            f.go(step, 50);
            let lines = f.lines(50);
            let (line, head) = f.caret_in(&lines);
            assert!(line < lines.len() && head.len() <= f.text().len());
        }
        f.click(99, 9999, 50);
        f.insert("!");
        assert!(f.text().ends_with('!'));
        f.click(0, 0, 50);
        f.insert(">");
        assert!(f.text().starts_with('>'));
    }
}

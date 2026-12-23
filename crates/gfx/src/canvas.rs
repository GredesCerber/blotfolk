//! A canvas of 32-bit pixels with whole-pixel drawing. Colours are `0xAARRGGBB`,
//! not premultiplied. Drawing is clipped, so nothing can go out of bounds.

/// `0xAARRGGBB`.
pub type Color = u32;

pub const CLEAR: Color = 0;

/// Opaque colour from `0xRRGGBB`.
pub const fn rgb(hex: u32) -> Color {
    0xFF00_0000 | hex
}

/// The same colour with another alpha (0-255).
pub const fn alpha(color: Color, a: u8) -> Color {
    (color & 0x00FF_FFFF) | ((a as u32) << 24)
}

/// Mix of two colours: `t` = 0 gives `a`, 255 gives `b`. The result is opaque.
pub fn mix(a: Color, b: Color, t: u8) -> Color {
    let t = u32::from(t);
    let ch = |s: u32| {
        let (x, y) = ((a >> s) & 255, (b >> s) & 255);
        (x * (255 - t) + y * t + 127) / 255
    };
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Darker version of a colour with a small shift to blue: shadows look alive.
pub fn shade(color: Color, t: u8) -> Color {
    (color & 0xFF00_0000) | (mix(color, rgb(0x1A1030), t) & 0x00FF_FFFF)
}

/// Lighter version of a colour with a small shift to yellow.
pub fn tint(color: Color, t: u8) -> Color {
    (color & 0xFF00_0000) | (mix(color, rgb(0xFFF6D8), t) & 0x00FF_FFFF)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn right(&self) -> i32 {
        self.x + self.w
    }

    pub const fn bottom(&self) -> i32 {
        self.y + self.h
    }

    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }

    pub const fn inset(&self, by: i32) -> Rect {
        Rect::new(self.x + by, self.y + by, self.w - 2 * by, self.h - 2 * by)
    }

    pub fn intersect(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let (r, b) = (self.right().min(o.right()), self.bottom().min(o.bottom()));
        Rect::new(x, y, (r - x).max(0), (b - y).max(0))
    }

    pub const fn is_empty(&self) -> bool {
        self.w <= 0 || self.h <= 0
    }
}

#[derive(Clone, Debug)]
pub struct Canvas {
    w: i32,
    h: i32,
    px: Vec<Color>,
    clip: Rect,
    /// Added to every coordinate before drawing.
    origin: (i32, i32),
}

impl Canvas {
    /// A fully transparent canvas.
    pub fn new(w: i32, h: i32) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        Self {
            w,
            h,
            px: vec![CLEAR; (w * h) as usize],
            clip: Rect::new(0, 0, w, h),
            origin: (0, 0),
        }
    }

    pub fn width(&self) -> i32 {
        self.w
    }

    pub fn height(&self) -> i32 {
        self.h
    }

    pub fn pixels(&self) -> &[Color] {
        &self.px
    }

    pub fn row(&self, y: i32) -> &[Color] {
        let start = (y * self.w) as usize;
        &self.px[start..start + self.w as usize]
    }

    /// Colour at a position of the canvas itself (the origin is not applied).
    pub fn get(&self, x: i32, y: i32) -> Color {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return CLEAR;
        }
        self.px[(y * self.w + x) as usize]
    }

    /// Replaces everything, ignoring the clip and the origin.
    pub fn clear(&mut self, color: Color) {
        self.px.fill(color);
    }

    /// Runs `draw` with the origin moved to the corner of `area` and drawing limited to it.
    pub fn within<R>(&mut self, area: Rect, draw: impl FnOnce(&mut Canvas) -> R) -> R {
        let (clip, origin) = (self.clip, self.origin);
        let moved = Rect::new(area.x + origin.0, area.y + origin.1, area.w, area.h);
        self.clip = clip.intersect(&moved);
        self.origin = (moved.x, moved.y);
        let result = draw(self);
        self.clip = clip;
        self.origin = origin;
        result
    }

    fn blend_at(&mut self, i: usize, color: Color) {
        let a = color >> 24;
        if a == 255 {
            self.px[i] = color;
            return;
        }
        if a == 0 {
            return;
        }
        let under = self.px[i];
        let ua = under >> 24;
        if ua == 255 {
            self.px[i] = mix(under, color, a as u8);
            return;
        }
        // Source-over on a partly transparent pixel.
        let keep = ua * (255 - a) / 255;
        let out = a + keep;
        let ch = |s: u32| (((color >> s) & 255) * a + ((under >> s) & 255) * keep) / out.max(1);
        self.px[i] = (out << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0);
    }

    pub fn set(&mut self, x: i32, y: i32, color: Color) {
        let (x, y) = (x + self.origin.0, y + self.origin.1);
        if self.clip.contains(x, y) {
            self.blend_at((y * self.w + x) as usize, color);
        }
    }

    pub fn fill(&mut self, r: Rect, color: Color) {
        let r = Rect::new(r.x + self.origin.0, r.y + self.origin.1, r.w, r.h).intersect(&self.clip);
        if r.is_empty() {
            return;
        }
        for y in r.y..r.bottom() {
            let start = (y * self.w + r.x) as usize;
            if color >> 24 == 255 {
                self.px[start..start + r.w as usize].fill(color);
            } else {
                for i in start..start + r.w as usize {
                    self.blend_at(i, color);
                }
            }
        }
    }

    /// Shorthand for [`Canvas::fill`].
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.fill(Rect::new(x, y, w, h), color);
    }

    pub fn hline(&mut self, x: i32, y: i32, w: i32, color: Color) {
        self.rect(x, y, w, 1, color);
    }

    pub fn vline(&mut self, x: i32, y: i32, h: i32, color: Color) {
        self.rect(x, y, 1, h, color);
    }

    /// One-pixel frame inside `r`.
    pub fn frame(&mut self, r: Rect, color: Color) {
        self.hline(r.x, r.y, r.w, color);
        self.hline(r.x, r.bottom() - 1, r.w, color);
        self.vline(r.x, r.y + 1, r.h - 2, color);
        self.vline(r.right() - 1, r.y + 1, r.h - 2, color);
    }

    /// Filled rectangle with its corner pixels cut off.
    pub fn soft_rect(&mut self, r: Rect, color: Color) {
        self.rect(r.x + 1, r.y, r.w - 2, 1, color);
        self.rect(r.x, r.y + 1, r.w, r.h - 2, color);
        self.rect(r.x + 1, r.bottom() - 1, r.w - 2, 1, color);
    }

    /// Frame with its corner pixels left out.
    pub fn soft_frame(&mut self, r: Rect, color: Color) {
        self.hline(r.x + 1, r.y, r.w - 2, color);
        self.hline(r.x + 1, r.bottom() - 1, r.w - 2, color);
        self.vline(r.x, r.y + 1, r.h - 2, color);
        self.vline(r.right() - 1, r.y + 1, r.h - 2, color);
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, color);
            if x == x1 && y == y1 {
                return;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Filled ellipse that touches all four sides of `r`.
    pub fn oval(&mut self, r: Rect, color: Color) {
        if r.is_empty() {
            return;
        }
        let (rx, ry) = (f64::from(r.w) / 2.0, f64::from(r.h) / 2.0);
        for row in 0..r.h {
            let dy = (f64::from(row) + 0.5 - ry) / ry;
            let half = rx * (1.0 - dy * dy).max(0.0).sqrt();
            let x0 = (rx - half).round() as i32;
            let x1 = (rx + half).round() as i32;
            self.rect(r.x + x0, r.y + row, (x1 - x0).max(1), 1, color);
        }
    }

    pub fn disc(&mut self, cx: i32, cy: i32, radius: i32, color: Color) {
        self.oval(
            Rect::new(cx - radius, cy - radius, 2 * radius + 1, 2 * radius + 1),
            color,
        );
    }

    /// Vertical gradient in `steps` flat bands with a dithered edge between them.
    pub fn gradient(&mut self, r: Rect, top: Color, bottom: Color, steps: i32) {
        let steps = steps.max(1);
        for y in 0..r.h {
            for x in 0..r.w {
                // 2x2 ordered dither, a quarter of a band wide per step.
                let bias = [[0, 2], [3, 1]][(y & 1) as usize][(x & 1) as usize];
                let pos = (y * steps * 4 + bias * r.h / 4 * 2) / (r.h.max(1) * 4);
                let t = pos.min(steps - 1) * 255 / (steps - 1).max(1);
                self.set(r.x + x, r.y + y, mix(top, bottom, t as u8));
            }
        }
    }

    /// Every second pixel in a checkerboard: cheap texture and soft shadows.
    pub fn dither(&mut self, r: Rect, color: Color) {
        for y in r.y..r.bottom() {
            for x in r.x..r.right() {
                if (x + y) & 1 == 0 {
                    self.set(x, y, color);
                }
            }
        }
    }

    /// Soft light: three flat rings that brighten what is already drawn.
    /// `strength` is 0-255 in the centre.
    pub fn glow(&mut self, cx: i32, cy: i32, radius: i32, color: Color, strength: u8) {
        let (ox, oy) = self.origin;
        let r2 = radius * radius;
        for y in -radius..=radius {
            for x in -radius..=radius {
                let d2 = x * x + y * y;
                if d2 > r2 {
                    continue;
                }
                let ring = if d2 * 9 < r2 {
                    3
                } else if d2 * 9 < r2 * 4 {
                    2
                } else {
                    1
                };
                let (px, py) = (cx + x + ox, cy + y + oy);
                if !self.clip.contains(px, py) {
                    continue;
                }
                let i = (py * self.w + px) as usize;
                let under = self.px[i];
                if under >> 24 == 0 {
                    continue;
                }
                let k = u32::from(strength) * ring / 3;
                let ch = |s: u32| (((under >> s) & 255) + ((color >> s) & 255) * k / 255).min(255);
                self.px[i] = (under & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0);
            }
        }
    }

    /// Draws another canvas with its corner at `(x, y)`.
    pub fn blit(&mut self, src: &Canvas, x: i32, y: i32) {
        self.blit_part(src, Rect::new(0, 0, src.w, src.h), x, y, false);
    }

    /// Draws a canvas without transparent pixels: whole rows are copied.
    pub fn blit_opaque(&mut self, src: &Canvas, x: i32, y: i32) {
        let (x, y) = (x + self.origin.0, y + self.origin.1);
        let seen = Rect::new(x, y, src.w, src.h).intersect(&self.clip);
        if seen.is_empty() {
            return;
        }
        for py in seen.y..seen.bottom() {
            let from = (seen.x - x) as usize;
            let to = (py * self.w + seen.x) as usize;
            let len = seen.w as usize;
            self.px[to..to + len].copy_from_slice(&src.row(py - y)[from..from + len]);
        }
    }

    /// Draws a part of another canvas, mirrored left to right when `flip` is set.
    pub fn blit_part(&mut self, src: &Canvas, part: Rect, x: i32, y: i32, flip: bool) {
        let part = part.intersect(&Rect::new(0, 0, src.w, src.h));
        let (x, y) = (x + self.origin.0, y + self.origin.1);
        let seen = Rect::new(x, y, part.w, part.h).intersect(&self.clip);
        if seen.is_empty() {
            return;
        }
        for py in seen.y..seen.bottom() {
            let row = src.row(part.y + py - y);
            if !flip {
                let from = (part.x + seen.x - x) as usize;
                let slice = &row[from..from + seen.w as usize];
                let to = (py * self.w + seen.x) as usize;
                for (k, &c) in slice.iter().enumerate() {
                    if c >> 24 == 255 {
                        self.px[to + k] = c;
                    } else if c >> 24 != 0 {
                        self.blend_at(to + k, c);
                    }
                }
            } else {
                for px in seen.x..seen.right() {
                    let c = row[(part.right() - 1 - (px - x)) as usize];
                    self.blend_at((py * self.w + px) as usize, c);
                }
            }
        }
    }

    /// Draws a sprite given as rows of characters. `.` and space are transparent, the
    /// other characters are looked up in `palette`; unknown ones are drawn magenta.
    pub fn sprite(&mut self, rows: &[&str], palette: &[(char, Color)], x: i32, y: i32, flip: bool) {
        let width = rows
            .iter()
            .map(|r| r.chars().count())
            .max()
            .unwrap_or_default() as i32;
        for (dy, row) in rows.iter().enumerate() {
            for (dx, ch) in row.chars().enumerate() {
                if ch == '.' || ch == ' ' {
                    continue;
                }
                let color = palette
                    .iter()
                    .find(|(c, _)| *c == ch)
                    .map_or(rgb(0xFF00FF), |(_, color)| *color);
                let dx = dx as i32;
                let px = if flip { width - 1 - dx } else { dx };
                self.set(x + px, y + dy as i32, color);
            }
        }
    }

    /// Enlarged copy (whole-number scale).
    pub fn scaled(&self, n: i32) -> Canvas {
        let n = n.max(1);
        let mut out = Canvas::new(self.w * n, self.h * n);
        for y in 0..self.h {
            let start = (y * n * out.w) as usize;
            for (x, &c) in self.row(y).iter().enumerate() {
                let from = start + x * n as usize;
                out.px[from..from + n as usize].fill(c);
            }
            for k in 1..n as usize {
                let len = out.w as usize;
                out.px.copy_within(start..start + len, start + k * len);
            }
        }
        out
    }

    /// Copy of a part, for close-up pictures.
    pub fn crop(&self, r: Rect) -> Canvas {
        let r = r.intersect(&Rect::new(0, 0, self.w, self.h));
        let mut out = Canvas::new(r.w, r.h);
        out.blit_part(self, r, 0, 0, false);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = rgb(0xFF0000);
    const BLUE: Color = rgb(0x0000FF);

    #[test]
    fn drawing_is_clipped() {
        let mut c = Canvas::new(4, 4);
        c.rect(-5, -5, 100, 100, RED);
        c.set(50, 50, BLUE);
        c.line(-3, 2, 9, 2, BLUE);
        assert_eq!(c.get(0, 0), RED);
        assert_eq!(c.get(3, 2), BLUE);
        assert_eq!(c.get(4, 0), CLEAR);
    }

    #[test]
    fn within_moves_and_limits() {
        let mut c = Canvas::new(10, 10);
        c.within(Rect::new(2, 3, 4, 4), |c| {
            c.rect(0, 0, 100, 100, RED);
            c.within(Rect::new(1, 1, 9, 9), |c| c.set(0, 0, BLUE));
        });
        assert_eq!(c.get(1, 3), CLEAR);
        assert_eq!(c.get(2, 3), RED);
        assert_eq!(c.get(5, 6), RED);
        assert_eq!(c.get(6, 6), CLEAR);
        assert_eq!(c.get(3, 4), BLUE);
        c.set(0, 0, BLUE);
        assert_eq!(c.get(0, 0), BLUE, "the origin is restored");
    }

    #[test]
    fn half_transparent_mixes() {
        let mut c = Canvas::new(1, 1);
        c.set(0, 0, rgb(0));
        c.set(0, 0, alpha(rgb(0xFFFFFF), 128));
        assert_eq!(c.get(0, 0), rgb(0x808080));
    }

    #[test]
    fn opaque_blit_equals_the_careful_one() {
        let mut s = Canvas::new(5, 4);
        s.clear(RED);
        s.set(2, 1, BLUE);
        for (x, y) in [(0, 0), (-2, 1), (6, -1), (3, 5)] {
            let (mut a, mut b) = (Canvas::new(8, 7), Canvas::new(8, 7));
            let area = Rect::new(1, 1, 6, 5);
            a.within(area, |c| c.blit(&s, x, y));
            b.within(area, |c| c.blit_opaque(&s, x, y));
            assert_eq!(a.pixels(), b.pixels(), "at {x} {y}");
        }
    }

    #[test]
    fn pictures_outside_of_the_clip_draw_nothing() {
        let mut s = Canvas::new(5, 4);
        s.clear(RED);
        for (x, y) in [(-50, 0), (50, 0), (0, -50), (0, 50), (-5, 1), (8, 2)] {
            for flip in [false, true] {
                let mut c = Canvas::new(8, 7);
                c.blit_part(&s, Rect::new(0, 0, 5, 4), x, y, flip);
                c.within(Rect::new(2, 2, 3, 3), |c| c.blit_opaque(&s, x, y));
                c.within(Rect::new(20, 2, 3, 3), |c| c.blit(&s, 0, 0));
                assert!(c.pixels().iter().all(|p| *p == CLEAR), "{x} {y} {flip}");
            }
        }
        let mut c = Canvas::new(8, 7);
        c.blit_part(&s, Rect::new(9, 9, 5, 4), 0, 0, false);
        assert!(c.pixels().iter().all(|p| *p == CLEAR));
    }

    #[test]
    fn flipped_blit_mirrors() {
        let mut s = Canvas::new(3, 1);
        s.set(0, 0, RED);
        s.set(2, 0, BLUE);
        let mut c = Canvas::new(3, 1);
        c.blit_part(&s, Rect::new(0, 0, 3, 1), 0, 0, true);
        assert_eq!((c.get(0, 0), c.get(2, 0)), (BLUE, RED));
    }

    #[test]
    fn scaling_repeats_pixels() {
        let mut c = Canvas::new(2, 1);
        c.set(0, 0, RED);
        c.set(1, 0, BLUE);
        let s = c.scaled(3);
        assert_eq!((s.width(), s.height()), (6, 3));
        assert_eq!((s.get(2, 2), s.get(3, 0)), (RED, BLUE));
    }

    #[test]
    fn ovals_touch_their_box() {
        let mut c = Canvas::new(8, 6);
        c.oval(Rect::new(0, 0, 8, 6), RED);
        assert_eq!(c.get(0, 0), CLEAR);
        assert_eq!(c.get(0, 3), RED);
        assert_eq!(c.get(7, 2), RED);
        assert_eq!(c.get(4, 0), RED);
        assert_eq!(c.get(4, 5), RED);
    }
}

//! How the canvas fills the window: the enlargement, and the copying of changed parts.
//!
//! A large window gets a whole or a half enlargement and shows more of the surroundings.
//! A small one, like the 1366x768 of many laptops, is filled exactly: a whole number would
//! leave letters seven pixels high there.

use guild_gfx::Canvas;
use guild_gfx::canvas::Rect;

use crate::app::MIN_SIZE;

/// One pixel of the window lies over one pixel of the canvas or over two neighbours.
#[derive(Clone, Copy)]
struct Cell {
    first: usize,
    second: usize,
    /// How much of the pixel the second one takes, of 256.
    part: u32,
}

pub struct Fit {
    pub scale: f64,
    window: (usize, usize),
    canvas: (i32, i32),
    columns: Vec<Cell>,
    rows: Vec<Cell>,
}

/// The enlargement at which the panels fit into this many pixels.
fn scale_for(width: u32, height: u32) -> f64 {
    let fit = (f64::from(width) / f64::from(MIN_SIZE.0))
        .min(f64::from(height) / f64::from(MIN_SIZE.1))
        .max(1.0);
    if fit < 2.0 {
        fit
    } else {
        (fit * 2.0).floor() / 2.0
    }
}

/// Size of the window to open on a screen of this size: a whole enlargement if there is
/// room for it, with the title bar and the taskbar in mind.
pub fn first_size(width: u32, height: u32) -> (u32, u32) {
    let fit =
        (f64::from(width) / f64::from(MIN_SIZE.0)).min(f64::from(height) / f64::from(MIN_SIZE.1));
    let scale = if fit * 0.8 >= 2.0 {
        (fit * 0.8).floor()
    } else {
        (fit * 0.86).clamp(1.0, 2.0)
    };
    let size = |n: i32| (f64::from(n) * scale).round() as u32;
    (size(MIN_SIZE.0), size(MIN_SIZE.1))
}

/// Where the window stands on the screen when it is neither maximised nor minimised: the
/// corner of its frame and the size inside of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_maximized: bool,
}

/// The place, if the mouse can still get hold of the title bar there: the screen of
/// yesterday may be gone. Not larger than that screen.
pub fn reachable(place: Place, screens: &[Rect]) -> Option<Place> {
    /// So much of the title bar has to be seen.
    const HANDLE: (i64, i64) = (120, 32);
    let (x, y) = (i64::from(place.x), i64::from(place.y));
    let on = |s: &&Rect| {
        let (left, right) = (i64::from(s.x), i64::from(s.right()));
        let seen = (x + i64::from(place.width)).min(right) - x.max(left);
        seen >= HANDLE.0 && y >= i64::from(s.y) && y + HANDLE.1 <= i64::from(s.bottom())
    };
    Some(limited(place, screens.iter().find(on)?))
}

/// The same window on another screen, in the middle of it.
pub fn moved_to(place: Place, screen: &Rect) -> Place {
    let place = limited(place, screen);
    Place {
        x: screen.x + (screen.w - place.width as i32).max(0) / 2,
        y: screen.y + (screen.h - place.height as i32).max(0) / 2,
        ..place
    }
}

fn limited(place: Place, screen: &Rect) -> Place {
    let fit = |n: u32, min: i32, max: i32| n.clamp(min as u32, max.max(min) as u32);
    Place {
        width: fit(place.width, MIN_SIZE.0, screen.w),
        height: fit(place.height, MIN_SIZE.1, screen.h),
        ..place
    }
}

fn cells(count: usize, scale: f64, limit: i32) -> Vec<Cell> {
    let last = (limit - 1).max(0) as usize;
    (0..count)
        .map(|n| {
            let (from, to) = (n as f64 / scale, (n + 1) as f64 / scale);
            // The small number hides the rounding of the division.
            let first = (from + 1e-6).floor();
            let over = ((to - first - 1.0) * scale).clamp(0.0, 1.0);
            let first = first as usize;
            Cell {
                first: first.min(last),
                second: (first + 1).min(last),
                part: (over * 256.0).round() as u32,
            }
        })
        .collect()
}

impl Fit {
    pub fn new(width: u32, height: u32) -> Self {
        let scale = scale_for(width, height);
        let whole = |n: u32, min: i32| ((f64::from(n) / scale - 1e-6).ceil() as i32).max(min);
        let canvas = (whole(width, MIN_SIZE.0), whole(height, MIN_SIZE.1));
        Self {
            scale,
            window: (width as usize, height as usize),
            canvas,
            columns: cells(width as usize, scale, canvas.0),
            rows: cells(height as usize, scale, canvas.1),
        }
    }

    pub fn canvas(&self) -> Canvas {
        Canvas::new(self.canvas.0, self.canvas.1)
    }

    /// The pixel of the canvas under a point of the window.
    pub fn point(&self, x: f64, y: f64) -> (i32, i32) {
        (
            (x / self.scale).floor() as i32,
            (y / self.scale).floor() as i32,
        )
    }

    /// The pixels of the window that show this part of the canvas.
    pub fn area(&self, part: Rect) -> Rect {
        let from = |n: i32| (f64::from(n) * self.scale + 1e-6).floor() as i32;
        let to =
            |n: i32, max: usize| ((f64::from(n) * self.scale - 1e-6).ceil() as i32).min(max as i32);
        let (x, y) = (from(part.x), from(part.y));
        let (right, bottom) = (
            to(part.right(), self.window.0),
            to(part.bottom(), self.window.1),
        );
        Rect::new(x, y, (right - x).max(0), (bottom - y).max(0))
    }

    /// Copies a part of the canvas into the window's pixels.
    pub fn enlarge(&self, canvas: &Canvas, part: Rect, target: &mut [u32]) {
        let area = self.area(part);
        let width = self.window.0;
        let (left, right) = (area.x as usize, area.right() as usize);
        if left >= right {
            return;
        }
        let columns = &self.columns[left..right];
        // The row of the canvas that the line above shows alone.
        let mut above = None;
        let rows = self.rows.iter().enumerate();
        for (y, cell) in rows.take(area.bottom() as usize).skip(area.y as usize) {
            let start = y * width;
            if cell.part == 0 && above == Some(cell.first) {
                target.copy_within(start - width + left..start - width + right, start + left);
                continue;
            }
            above = (cell.part == 0).then_some(cell.first);
            let line = &mut target[start + left..start + right];
            let upper = canvas.row(cell.first as i32);
            let across = |row: &[u32], c: &Cell| blend(row[c.first], row[c.second], c.part);
            if cell.part == 0 {
                for (pixel, c) in line.iter_mut().zip(columns) {
                    *pixel = across(upper, c);
                }
            } else {
                let lower = canvas.row(cell.second as i32);
                for (pixel, c) in line.iter_mut().zip(columns) {
                    *pixel = blend(across(upper, c), across(lower, c), cell.part);
                }
            }
        }
    }

    /// The whole window with this canvas in it.
    pub fn picture(&self, canvas: &Canvas) -> Vec<u32> {
        let mut out = vec![0; self.window.0 * self.window.1];
        let all = Rect::new(0, 0, canvas.width(), canvas.height());
        self.enlarge(canvas, all, &mut out);
        out
    }
}

/// `part` of 256 of the second colour over the first; without the alpha byte.
fn blend(a: u32, b: u32, part: u32) -> u32 {
    if part == 0 || a == b {
        return a & 0x00FF_FFFF;
    }
    let mix = |mask: u32| {
        let (a, b) = (u64::from(a & mask), u64::from(b & mask));
        (((a * u64::from(256 - part) + b * u64::from(part)) >> 8) as u32) & mask
    };
    mix(0x00FF_00FF) | mix(0x0000_FF00)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guild_gfx::canvas::rgb;

    #[test]
    fn a_large_window_gets_a_simple_enlargement() {
        for (size, scale) in [
            ((640, 360), 1.0),
            ((100, 100), 1.0),
            ((1280, 720), 2.0),
            ((1920, 1009), 2.5),
            ((1920, 1080), 3.0),
            ((2880, 1620), 4.5),
        ] {
            assert_eq!(scale_for(size.0, size.1), scale, "{size:?}");
        }
        let c = Fit::new(1921, 1080).canvas();
        assert_eq!((c.width(), c.height()), (641, 360));
    }

    #[test]
    fn a_small_laptop_is_filled() {
        let fit = Fit::new(1366, 697);
        assert!((1.9..2.0).contains(&fit.scale));
        let c = fit.canvas();
        assert_eq!(c.height(), 360);
        assert!((700..712).contains(&c.width()), "{}", c.width());
        // The window that opens leaves room for the title bar and the taskbar.
        let (w, h) = first_size(1366, 768);
        assert!((1100..1366).contains(&w) && (600..690).contains(&h));
        assert_eq!(first_size(1920, 1080), (1280, 720));
        assert_eq!(first_size(2880, 1620), (1920, 1080));
        assert_eq!(first_size(800, 600), (688, 387));
    }

    #[test]
    fn a_window_opens_only_where_it_can_be_reached() {
        let at = |x, y, width, height| Place {
            x,
            y,
            width,
            height,
            is_maximized: false,
        };
        let one = [Rect::new(0, 0, 1920, 1080)];
        let two = [one[0], Rect::new(-1366, 200, 1366, 768)];
        let good = at(100, 50, 1280, 720);
        assert_eq!(reachable(good, &one), Some(good));
        let left = at(-1300, 220, 1280, 720);
        assert_eq!(reachable(left, &two), Some(left));
        assert_eq!(reachable(left, &one), None, "the second screen is gone");
        // Partly outside is fine as long as there is something to take it by.
        assert!(reachable(at(1700, 900, 1280, 720), &one).is_some());
        assert_eq!(reachable(at(1850, 900, 1280, 720), &one), None);
        assert_eq!(reachable(at(100, 1070, 1280, 720), &one), None);
        assert_eq!(reachable(at(100, -40, 1280, 720), &one), None);
        // What Windows says about a minimised window.
        assert_eq!(reachable(at(-32_000, -32_000, 160, 28), &one), None);
        assert_eq!(reachable(at(i32::MAX, i32::MAX, u32::MAX, 1), &one), None);
        assert_eq!(reachable(good, &[]), None);
        // Maximised on the other screen: that is where it has to open again.
        let there = moved_to(good, &two[1]);
        assert_eq!(there, at(-1366 + 43, 224, 1280, 720));
        assert_eq!(reachable(there, &two[1..]), Some(there));
        let odd = reachable(at(0, 0, 1, u32::MAX), &one);
        assert_eq!(odd, None, "nothing to take it by");
        let odd = reachable(at(0, 0, 200, u32::MAX), &one);
        assert_eq!(odd, Some(at(0, 0, 640, 1080)));
    }

    #[test]
    fn enlarging_stays_inside_the_window() {
        let mut c = Fit::new(1921, 1081).canvas();
        c.clear(rgb(0x112233));
        c.set(c.width() - 1, c.height() - 1, rgb(0xFFFFFF));
        for size in [(1921, 1081), (1366, 697), (641, 361), (1601, 903)] {
            let fit = Fit::new(size.0, size.1);
            let mut c = fit.canvas();
            c.clear(rgb(0x112233));
            let picture = fit.picture(&c);
            assert!(picture.iter().all(|p| *p == 0x112233), "{size:?}");
        }
    }

    #[test]
    fn a_shared_pixel_mixes_its_neighbours() {
        // One and a half: the middle one of three pixels lies over both.
        let fit = Fit::new(960, 540);
        assert_eq!(fit.scale, 1.5);
        let mut c = fit.canvas();
        c.clear(rgb(0));
        c.set(1, 0, rgb(0xFFFFFF));
        let picture = fit.picture(&c);
        assert_eq!(picture[0], 0);
        assert_eq!(picture[1], 0x7F7F7F);
        assert_eq!(picture[2], 0xFFFFFF);
        assert_eq!(picture[3], 0);
        // A changed pixel sends every pixel of the window it touches.
        assert_eq!(fit.area(Rect::new(1, 0, 1, 1)), Rect::new(1, 0, 2, 2));
    }

    #[test]
    fn a_part_gives_the_same_as_the_whole() {
        let fit = Fit::new(1366, 697);
        let mut c = fit.canvas();
        for y in 0..c.height() {
            for x in 0..c.width() {
                c.set(x, y, rgb((x * 7919 + y * 104_729) as u32 & 0x00FF_FFFF));
            }
        }
        let whole = fit.picture(&c);
        let mut parts = vec![0; whole.len()];
        for top in (0..c.height()).step_by(12) {
            let rows = 12.min(c.height() - top);
            fit.enlarge(&c, Rect::new(0, top, c.width(), rows), &mut parts);
        }
        assert!(whole == parts);
    }

    #[test]
    fn the_mouse_finds_its_pixel() {
        let fit = Fit::new(960, 540);
        assert_eq!(fit.point(1.4, 3.2), (0, 2));
        assert_eq!(fit.point(959.0, 539.0), (639, 359));
    }
}

//! Animated GIF from canvases: one palette for all frames, and every frame stores only
//! what changed, so pixel art stays sharp and small.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::Path;

use crate::canvas::{Canvas, Color};

const COLORS: usize = 255;
/// Palette number of "not changed".
const SAME: u8 = 255;

/// Writes the frames enlarged by `scale`. All frames must have the size of the first.
pub fn save_gif(frames: &[Canvas], path: &Path, scale: i32, fps: u16) -> io::Result<()> {
    let Some(first) = frames.first() else {
        return Err(io::Error::other("no frames"));
    };
    let palette = palette(frames);
    let mut bytes: Vec<u8> = palette
        .iter()
        .flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8])
        .collect();
    bytes.resize(256 * 3, 0);

    let scale = scale.max(1);
    let size = |n: i32| u16::try_from(n * scale).map_err(io::Error::other);
    let (w, h) = (size(first.width())?, size(first.height())?);
    let file = BufWriter::new(File::create(path)?);
    let mut encoder = gif::Encoder::new(file, w, h, &bytes).map_err(io::Error::other)?;
    encoder
        .set_repeat(gif::Repeat::Infinite)
        .map_err(io::Error::other)?;

    let mut known: HashMap<Color, u8> = HashMap::new();
    let mut before: Option<&Canvas> = None;
    // Hundredths of a second do not divide evenly: the rest goes to the next frame.
    let mut owed = 0;
    for canvas in frames {
        let index = |c: Color, known: &mut HashMap<Color, u8>| {
            *known.entry(c).or_insert_with(|| nearest(&palette, c))
        };
        let changed = changed_box(before, canvas);
        let (x, y, cw, ch) = changed;
        let mut small = Vec::with_capacity((cw * ch) as usize);
        for py in y..y + ch {
            for px in x..x + cw {
                let c = canvas.get(px, py);
                let same = before.is_some_and(|b| b.get(px, py) == c);
                small.push(if same { SAME } else { index(c, &mut known) });
            }
        }
        let mut large = Vec::with_capacity(small.len() * (scale * scale) as usize);
        for row in small.chunks(cw as usize) {
            let start = large.len();
            for &p in row {
                large.extend(std::iter::repeat_n(p, scale as usize));
            }
            let end = large.len();
            for _ in 1..scale {
                large.extend_from_within(start..end);
            }
        }
        owed += 100;
        let delay = owed / fps.max(1);
        owed %= fps.max(1);
        let frame = gif::Frame {
            delay,
            dispose: gif::DisposalMethod::Keep,
            transparent: Some(SAME),
            left: size(x)?,
            top: size(y)?,
            width: size(cw)?,
            height: size(ch)?,
            buffer: large.into(),
            ..gif::Frame::default()
        };
        encoder.write_frame(&frame).map_err(io::Error::other)?;
        before = Some(canvas);
    }
    Ok(())
}

/// Corner and size of the part that differs; one pixel when nothing does.
fn changed_box(before: Option<&Canvas>, now: &Canvas) -> (i32, i32, i32, i32) {
    let Some(before) = before else {
        return (0, 0, now.width(), now.height());
    };
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, -1, -1);
    for y in 0..now.height() {
        for x in 0..now.width() {
            if before.get(x, y) != now.get(x, y) {
                (x0, y0) = (x0.min(x), y0.min(y));
                (x1, y1) = (x1.max(x), y1.max(y));
            }
        }
    }
    if x1 < 0 {
        (0, 0, 1, 1)
    } else {
        (x0, y0, x1 - x0 + 1, y1 - y0 + 1)
    }
}

fn channel(c: Color, i: usize) -> i32 {
    ((c >> (16 - 8 * i)) & 255) as i32
}

fn nearest(palette: &[Color], c: Color) -> u8 {
    let distance = |p: &Color| {
        (0..3)
            .map(|i| {
                let d = channel(*p, i) - channel(c, i);
                d * d * [3, 6, 2][i]
            })
            .sum::<i32>()
    };
    palette
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| distance(p))
        .map_or(0, |(i, _)| i as u8)
}

/// Median cut over the colours of all frames, weighted by how often they are seen.
fn palette(frames: &[Canvas]) -> Vec<Color> {
    let mut seen: HashMap<Color, u32> = HashMap::new();
    // A few frames are enough: the scene hardly changes its colours.
    let step = (frames.len() / 12).max(1);
    for frame in frames.iter().step_by(step) {
        for &c in frame.pixels() {
            *seen.entry(c | 0xFF00_0000).or_default() += 1;
        }
    }
    let mut colors: Vec<(Color, u32)> = seen.into_iter().collect();
    colors.sort_unstable();
    if colors.len() <= COLORS {
        return colors.into_iter().map(|(c, _)| c).collect();
    }
    let mut boxes = vec![colors];
    while boxes.len() < COLORS {
        // The box with the largest spread, a little in favour of the frequent ones.
        let spread = |b: &Vec<(Color, u32)>| -> (i64, usize) {
            (0..3)
                .map(|i| {
                    let values = b.iter().map(|(c, _)| channel(*c, i));
                    let (lo, hi) = values.fold((255, 0), |(lo, hi), v| (lo.min(v), hi.max(v)));
                    let weight: u32 = b.iter().map(|(_, n)| n).sum();
                    let width = i64::from((hi - lo).max(0));
                    (width * i64::from(weight.ilog2() + 4), i)
                })
                .max()
                .unwrap_or_default()
        };
        let Some((which, (width, axis))) = boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.len() > 1)
            .map(|(i, b)| (i, spread(b)))
            .max_by_key(|(i, s)| (s.0, std::cmp::Reverse(*i)))
        else {
            break;
        };
        if width == 0 {
            break;
        }
        let mut b = boxes.swap_remove(which);
        b.sort_by_key(|(c, _)| channel(*c, axis));
        let half = b.split_off(b.len() / 2);
        boxes.push(b);
        boxes.push(half);
    }
    boxes
        .iter()
        .map(|b| {
            let total: u64 = b.iter().map(|(_, n)| u64::from(*n)).sum();
            let mean = |i| {
                let sum: u64 = b
                    .iter()
                    .map(|(c, n)| channel(*c, i) as u64 * u64::from(*n))
                    .sum();
                (sum / total.max(1)) as u32
            };
            0xFF00_0000 | (mean(0) << 16) | (mean(1) << 8) | mean(2)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::rgb;

    #[test]
    fn few_colours_stay_exact() {
        let mut c = Canvas::new(4, 4);
        c.clear(rgb(0x102030));
        c.set(1, 1, rgb(0xFF0000));
        let p = palette(&[c]);
        assert_eq!(p, vec![rgb(0x102030), rgb(0xFF0000)]);
    }

    #[test]
    fn many_colours_are_reduced() {
        let mut c = Canvas::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                c.set(x, y, rgb((x as u32 * 4) << 16 | (y as u32 * 4) << 8 | 40));
            }
        }
        let p = palette(&[c]);
        assert_eq!(p.len(), COLORS);
        let close = p[usize::from(nearest(&p, rgb(0x808028)))];
        assert!((channel(close, 0) - 0x80).abs() < 24, "{close:x}");
    }

    #[test]
    fn a_file_is_written() -> io::Result<()> {
        let mut a = Canvas::new(8, 8);
        a.clear(rgb(0x223344));
        let mut b = a.clone();
        b.set(3, 4, rgb(0xFFFFFF));
        assert_eq!(changed_box(Some(&a), &b), (3, 4, 1, 1));
        let path = std::env::temp_dir().join(format!("guild-{}.gif", std::process::id()));
        save_gif(&[a.clone(), b, a], &path, 2, 12)?;
        let bytes = std::fs::read(&path)?;
        std::fs::remove_file(&path)?;
        assert!(bytes.starts_with(b"GIF89a"));
        Ok(())
    }
}

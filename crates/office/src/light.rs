//! Evening light of the still layers. Rooms are painted in their plain colours, then
//! darkened to violet and brightened around lamps in flat steps with a dithered edge.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, rgb};

#[derive(Clone, Copy, Debug)]
enum Shape {
    Oval {
        rx: i32,
        ry: i32,
    },
    /// Falls down from a shade: half width at the top and at the bottom.
    Cone {
        top: i32,
        bottom: i32,
        height: i32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    x: i32,
    y: i32,
    shape: Shape,
    color: Color,
    /// Brightness in the middle, percent of plain light.
    power: i32,
}

impl Lamp {
    pub const fn oval(x: i32, y: i32, rx: i32, ry: i32, color: Color, power: i32) -> Self {
        Self {
            x,
            y,
            shape: Shape::Oval { rx, ry },
            color,
            power,
        }
    }

    pub const fn cone(
        (x, y): (i32, i32),
        (top, bottom, height): (i32, i32, i32),
        color: Color,
        power: i32,
    ) -> Self {
        Self {
            x,
            y,
            shape: Shape::Cone {
                top,
                bottom,
                height,
            },
            color,
            power,
        }
    }

    /// Brightness at a point, 0 to 1.
    fn at(&self, x: i32, y: i32) -> f32 {
        let (dx, dy) = ((x - self.x) as f32, (y - self.y) as f32);
        match self.shape {
            Shape::Oval { rx, ry } => {
                let d = (dx / rx as f32).hypot(dy / ry as f32);
                smooth(1.0 - d)
            }
            Shape::Cone {
                top,
                bottom,
                height,
            } => {
                let k = dy / height as f32;
                if !(0.0..1.0).contains(&k) {
                    return 0.0;
                }
                let half = top as f32 + (bottom - top) as f32 * k;
                smooth((1.0 - dx.abs() / half) * 1.6) * (1.0 - 0.55 * k)
            }
        }
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The light of one room.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    pub area: Rect,
    pub ambient: Color,
    pub lamps: &'static [Lamp],
}

/// The evening before any lamp is lit.
pub const DUSK: Color = rgb(0x8278A6);

const STEPS: f32 = 9.0;

/// Flat steps; only the last third of a step is dithered into the next one.
fn step(v: f32, x: i32, y: i32) -> f32 {
    let v = v * STEPS;
    let (low, rest) = (v.floor(), v.fract());
    let edge = [[0.70, 0.90], [0.96, 0.80]][(y & 1) as usize][(x & 1) as usize];
    (low + f32::from(rest > edge)) / STEPS
}

fn channels(c: Color) -> [f32; 3] {
    [16, 8, 0].map(|s| ((c >> s) & 255) as f32 / 255.0)
}

/// A copy of `src` in the light of `moods`; the first mood that holds a pixel wins.
pub fn lit(src: &Canvas, moods: &[Mood]) -> Canvas {
    let mut out = Canvas::new(src.width(), src.height());
    let mut done = Canvas::new(src.width(), src.height());
    let mark = rgb(0);
    for mood in moods {
        let ambient = channels(mood.ambient);
        for y in mood.area.y.max(0)..mood.area.bottom().min(src.height()) {
            for x in mood.area.x.max(0)..mood.area.right().min(src.width()) {
                let color = src.get(x, y);
                if color >> 24 == 0 || done.get(x, y) != 0 {
                    continue;
                }
                done.set(x, y, mark);
                let mut sum = ambient;
                for lamp in mood.lamps {
                    let v = step(lamp.at(x, y), x, y) * lamp.power as f32 / 100.0;
                    if v > 0.0 {
                        for (s, k) in sum.iter_mut().zip(channels(lamp.color)) {
                            *s += v * k;
                        }
                    }
                }
                let own = channels(color);
                let mut result = color & 0xFF00_0000;
                for (i, s) in [16, 8, 0].into_iter().enumerate() {
                    let v = (own[i] * sum[i].min(1.35) * 255.0).min(255.0) as u32;
                    result |= v << s;
                }
                out.set(x, y, result);
            }
        }
    }
    out
}

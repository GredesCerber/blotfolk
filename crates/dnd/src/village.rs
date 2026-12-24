//! The village at the foot of the castle: timbered houses along the road, seen from the
//! same side as the hall, and small ones on the slope behind them.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, alpha, mix, rgb, shade, tint};

use crate::colors::*;
use crate::furniture::{beam, flask};
use crate::paint::*;

/// What the night leaves of a colour out of doors.
pub const NIGHT: Glow = [0.47, 0.45, 0.72];

/// Height of a ground floor; the roof stands out by `EAVES` on both sides.
const LOW: i32 = 46;
const EAVES: i32 = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Trade {
    Bread,
    Potions,
    Boots,
    None,
}

struct House {
    w: i32,
    /// Height of the upper storey.
    upper: i32,
    plaster: &'static Tones,
    roof: &'static Tones,
    shutters: &'static Tones,
    /// The gable looks at the road; otherwise the long side of the roof does.
    gable: bool,
    door_left: bool,
    trade: Trade,
}

const PLASTER_PALE: Tones = Tones {
    dark: rgb(0xA08A7C),
    base: rgb(0xC4AC94),
    light: rgb(0xDFCBAF),
};

const HOUSES: [House; 5] = [
    House {
        w: 58,
        upper: 36,
        plaster: &PLASTER_PALE,
        roof: &BRICK,
        shutters: &MOSS,
        gable: true,
        door_left: true,
        trade: Trade::Potions,
    },
    House {
        w: 62,
        upper: 32,
        plaster: &PLASTER,
        roof: &PLUM,
        shutters: &NAVY,
        gable: false,
        door_left: true,
        trade: Trade::Bread,
    },
    House {
        w: 50,
        upper: 44,
        plaster: &PLASTER_PALE,
        roof: &NAVY,
        shutters: &WINE,
        gable: true,
        door_left: false,
        trade: Trade::None,
    },
    House {
        w: 66,
        upper: 30,
        plaster: &PLASTER_PALE,
        roof: &BRICK,
        shutters: &PLUM,
        gable: false,
        door_left: false,
        trade: Trade::Boots,
    },
    House {
        w: 54,
        upper: 38,
        plaster: &PLASTER,
        roof: &MOSS,
        shutters: &WINE,
        gable: true,
        door_left: true,
        trade: Trade::None,
    },
];

/// Where the row of houses begins at the right: the market and the oak come first.
const RIGHT_ROW: i32 = 660;

/// Both rows of houses, as far as the window goes; `ground` is the line of the road.
pub fn houses(c: &mut Canvas, ox: i32, ground: i32) {
    const GAP: i32 = 7;
    // The first house stands half behind the tower.
    let (mut x, mut i) = (ox - 28, 0);
    while x > -EAVES {
        let h = &HOUSES[i % HOUSES.len()];
        x -= h.w;
        house(c, x, ground, h, i as i32);
        x -= GAP;
        i += 1;
    }
    let (mut x, mut i) = (ox + RIGHT_ROW, 2);
    while x - EAVES < c.width() {
        let h = &HOUSES[i % HOUSES.len()];
        house(c, x, ground, h, i as i32 + 20);
        x += h.w + GAP;
        i += 1;
    }
}

fn house(c: &mut Canvas, x: i32, ground: i32, h: &House, seed: i32) {
    let rise = if h.gable { h.w * 4 / 5 } else { 38 };
    let tall = LOW + h.upper + rise + 14;
    let mut p = Canvas::new(h.w + 2 * EAVES, tall);
    let low = Rect::new(EAVES + 2, tall - LOW, h.w - 4, LOW);
    let high = Rect::new(EAVES, low.y - h.upper, h.w, h.upper);
    let top = high.y;
    chimney(&mut p, EAVES + h.w * 3 / 4, top - rise / 2);
    if h.gable {
        gable(&mut p, h, top, rise);
    } else {
        long_roof(&mut p, h, top, rise, seed);
    }
    timbered(&mut p, high, h.plaster);
    masonry(&mut p, low, &STONE_WARM, (12, 7), seed + 60);
    // The upper storey stands out over the street on the ends of its beams.
    beam(&mut p, Rect::new(EAVES - 1, low.y - 3, h.w + 2, 5), &TIMBER);
    for bx in (low.x + 3..low.right() - 4).step_by(10) {
        p.rect(bx, low.y + 2, 4, 3, TIMBER.dark);
        p.hline(bx, low.y + 2, 4, WOOD.base);
    }
    p.hline(low.x, low.y + 5, low.w, shade(STONE_WARM.dark, 110));

    let door = Rect::new(
        if h.door_left {
            low.x + 6
        } else {
            low.right() - 22
        },
        tall - 33,
        16,
        33,
    );
    let shop = Rect::new(
        if h.door_left {
            door.right() + 9
        } else {
            low.x + 8
        },
        tall - 33,
        low.w - 39,
        16,
    );
    door_leaf(&mut p, door, h.shutters);
    p.rect(shop.x - 2, shop.y - 2, shop.w + 4, shop.h + 4, TIMBER.dark);
    p.rect(shop.x - 3, shop.bottom() + 1, shop.w + 6, 3, WOOD.base);
    p.hline(shop.x - 3, shop.bottom() + 1, shop.w + 6, WOOD.light);
    let rooms = [
        Rect::new(high.x + h.w / 4 - 5, high.y + 9, 11, 15),
        Rect::new(high.x + h.w * 3 / 4 - 6, high.y + 9, 11, 15),
    ];
    let attic = Rect::new(EAVES + h.w / 2 - 4, top - rise / 2 + 2, 9, 11);
    for (r, wide) in rooms.into_iter().map(|r| (r, 4)).chain([(attic, 0)]) {
        p.rect(r.x - 1, r.y - 1, r.w + 2, r.h + 2, TIMBER.dark);
        p.rect(r.x - 2, r.bottom() + 1, r.w + 4, 2, WOOD.light);
        for (sx, light) in [(r.x - 1 - wide, true), (r.right() + 1, false)] {
            let t = h.shutters;
            p.rect(sx, r.y, wide, r.h, if light { t.base } else { t.dark });
            p.hline(sx, r.y, wide, t.light);
            p.hline(sx, r.y + r.h / 2, wide, t.dark);
        }
    }
    // A box of flowers under one of them.
    let bed = rooms[(seed % 2) as usize];
    p.rect(bed.x - 1, bed.bottom() + 1, bed.w + 2, 3, WOOD.dark);
    for k in 0..bed.w / 2 {
        let color = [FIRE_RED, BRASS.light, PLUM.light][pick(k, seed, 3) as usize];
        p.rect(bed.x + 2 * k, bed.bottom() - 1, 2, 2, MOSS.base);
        p.set(bed.x + 2 * k + k % 2, bed.bottom() - 2, color);
    }
    trade_sign(&mut p, door.x + 8, low.y + 6, h.trade);

    let lit = |k: i32| !hash(seed * 7 + k, 5).is_multiple_of(4);
    let mut lights = vec![lamp(
        shop.x + shop.w / 2,
        shop.y + 10,
        shop.w / 2 + 14,
        28,
        CANDLE,
    )];
    lights.push(lamp(door.x + 8, door.y + 4, 17, 26, CANDLE));
    for (k, r) in rooms.into_iter().chain([attic]).enumerate() {
        if lit(k as i32) {
            lights.push(lamp(r.x + 5, r.y + 7, 18, 20, CANDLE));
        }
    }
    let all = Rect::new(0, 0, p.width(), p.height());
    light_up(&mut p, all, NIGHT, &lights);
    // Windows shine by themselves.
    glass(&mut p, shop, true, seed * 5 + 1);
    goods(&mut p, shop, h.trade, seed);
    p.rect(door.x + 5, door.y + 7, 6, 5, WINDOW_LIT);
    p.vline(door.x + 8, door.y + 7, 5, shade(WOOD.dark, 120));
    for (k, r) in rooms.into_iter().chain([attic]).enumerate() {
        glass(&mut p, r, lit(k as i32), seed * 5 + 2 + k as i32);
    }
    c.blit(&p, x - EAVES, ground - tall);
    // Their light on the road.
    halo(
        c,
        (x - EAVES + shop.x + shop.w / 2, ground + 1),
        (shop.w / 2 + 14, 8),
        FIRE,
        0.5,
    );
}

fn chimney(p: &mut Canvas, x: i32, y: i32) {
    let r = Rect::new(x - 4, y - 14, 9, 40);
    masonry(p, r, &BRICK, (5, 4), x);
    p.vline(r.x, r.y, r.h, BRICK.light);
    p.rect(r.x - 1, r.y - 2, 11, 3, STONE.base);
    p.hline(r.x - 1, r.y - 2, 11, STONE.light);
}

/// Rows of tiles; `dx` counts from the left end of the row.
fn tile(t: &Tones, dx: i32, row: i32, seed: i32) -> Color {
    let (line, at) = (row / 5, row % 5);
    let along = dx + line % 2 * 3;
    let own = match hash(along.div_euclid(6) + line * 41, seed + 2) % 6 {
        0 => mix(t.base, t.light, 90),
        1 => mix(t.base, t.dark, 110),
        _ => t.base,
    };
    match (at, along.rem_euclid(6)) {
        (4, _) => t.dark,
        (0, _) => mix(own, t.light, 90),
        (_, 0) => mix(own, t.dark, 150),
        _ => own,
    }
}

fn long_roof(p: &mut Canvas, h: &House, top: i32, rise: i32, seed: i32) {
    for row in 0..rise {
        let inset = (rise - 1 - row) / 3;
        let y = top - rise + row + 2;
        let w = h.w + 2 * EAVES - 2 * inset;
        for dx in 0..w {
            p.set(inset + dx, y, tile(h.roof, dx + inset, row, seed));
        }
    }
    let ridge = (rise - 1) / 3;
    p.hline(
        ridge,
        top - rise + 1,
        h.w + 2 * EAVES - 2 * ridge,
        h.roof.light,
    );
    p.hline(0, top + 2, h.w + 2 * EAVES, shade(h.roof.dark, 90));
    // A dormer for the attic window.
    let mid = EAVES + h.w / 2;
    let foot = top - rise / 2 + 15;
    p.rect(mid - 7, foot - 16, 15, 16, h.plaster.base);
    for k in 0..9 {
        p.hline(mid - k - 1, foot - 25 + k, 2 * k + 3, h.roof.dark);
        if k > 2 {
            p.hline(mid - k + 2, foot - 25 + k, 2 * k - 3, h.plaster.dark);
        }
    }
    p.hline(mid - 10, foot - 16, 21, h.roof.light);
}

fn gable(p: &mut Canvas, h: &House, top: i32, rise: i32) {
    let mid = EAVES + h.w / 2;
    let full = h.w / 2 + EAVES;
    for row in 0..rise {
        let half = full * (row + 1) / rise;
        let y = top - rise + row + 2;
        p.hline(mid - half, y, 2 * half + 1, h.plaster.base);
        // Posts and beams of the frame.
        for dx in [-18_i32, -9, 0, 9, 18] {
            if dx.abs() < half {
                p.rect(mid + dx - 1, y, 2, 1, TIMBER.base);
            }
        }
        // The edges of the roof: tiles, then a carved board.
        let thick = 7.min(half);
        for k in 0..thick {
            let (l, r) = match k {
                0 => (h.roof.light, h.roof.dark),
                1..=3 if row % 4 == 3 => (h.roof.dark, shade(h.roof.dark, 90)),
                1..=3 => (h.roof.base, mix(h.roof.base, h.roof.dark, 170)),
                4 | 5 => (WOOD.light, WOOD.base),
                _ => (shade(h.plaster.dark, 90), h.plaster.dark),
            };
            p.set(mid - half + k, y, l);
            p.set(mid + half - k, y, r);
        }
    }
    let y = top - rise / 3 + 2;
    let half = full * 2 / 3 - 6;
    p.rect(mid - half, y, 2 * half + 1, 3, TIMBER.base);
    p.hline(mid - half, y, 2 * half + 1, TIMBER.light);
}

/// Plaster between dark posts, with slanted braces at both ends.
fn timbered(p: &mut Canvas, r: Rect, t: &Tones) {
    p.fill(r, t.base);
    for (dx, dy, w) in [(r.w / 2 - 4, 6, 9), (4, r.h - 9, 12), (r.w - 18, 4, 10)] {
        p.soft_rect(Rect::new(r.x + dx, r.y + dy, w, 5), mix(t.base, t.dark, 80));
    }
    for (x, dir) in [(r.x + 2, 1), (r.right() - 3, -1)] {
        for i in 0..12 {
            p.vline(x + dir * i * 2 / 3, r.bottom() - 13 + i, 3, TIMBER.base);
        }
    }
    for x in [r.x, r.x + r.w / 2 - 1, r.right() - 3] {
        p.rect(x, r.y, 3, r.h, TIMBER.base);
        p.vline(x, r.y, r.h, TIMBER.light);
        p.vline(x + 2, r.y, r.h, TIMBER.dark);
    }
    p.rect(r.x, r.y, r.w, 3, TIMBER.base);
    p.hline(r.x, r.y, r.w, shade(TIMBER.dark, 110));
    p.hline(r.x, r.y + 1, r.w, TIMBER.light);
}

fn door_leaf(p: &mut Canvas, r: Rect, t: &Tones) {
    p.rect(r.x - 2, r.y - 2, r.w + 4, r.h + 2, TIMBER.dark);
    p.hline(r.x - 2, r.y - 2, r.w + 4, WOOD.light);
    for dx in 0..r.w {
        let color = match dx % 4 {
            0 => t.dark,
            1 => t.light,
            _ => t.base,
        };
        p.vline(r.x + dx, r.y, r.h, color);
    }
    for y in [r.y + 3, r.bottom() - 9] {
        p.rect(r.x, y, r.w - 4, 2, IRON.dark);
        p.hline(r.x, y, r.w - 4, IRON.base);
    }
    p.rect(r.right() - 4, r.y + 16, 2, 3, BRASS.light);
    p.rect(r.x - 3, r.bottom() - 3, r.w + 6, 3, STONE.base);
    p.hline(r.x - 3, r.bottom() - 3, r.w + 6, STONE.light);
}

/// Small panes: warm when somebody is at home, moonlit when not.
fn glass(p: &mut Canvas, r: Rect, lit: bool, seed: i32) {
    let lead = shade(WOOD.dark, 130);
    for row in 0..r.h {
        let color = match (lit, row * 3 / r.h) {
            (true, 0) => rgb(0xFFE3A0),
            (true, 1) => WINDOW_LIT,
            (true, _) => rgb(0xF0A254),
            (false, k) => SKY[3 + k as usize],
        };
        p.hline(r.x, r.y + row, r.w, color);
    }
    if lit && r.w < 14 {
        // Somebody's cat, a jug, a candle or a curtain.
        let (x, y) = (r.x + r.w / 2, r.bottom());
        let dark = rgb(0x8A4A3E);
        match pick(seed, 9, 4) {
            0 => {
                p.rect(x + 1, y - 4, 3, 4, dark);
                p.rect(x, y - 6, 3, 3, dark);
                p.set(x, y - 7, dark);
                p.set(x + 2, y - 7, dark);
                p.vline(x + 4, y - 5, 3, dark);
            }
            1 => {
                p.rect(x - 3, y - 4, 3, 4, dark);
                p.rect(x - 4, y - 8, 5, 4, MOSS.dark);
            }
            2 => {
                p.rect(x + 1, y - 4, 2, 4, WAX.light);
                p.rect(x + 1, y - 6, 2, 2, FIRE_WHITE);
            }
            _ => {
                for (dx, w) in [(0, 3), (r.w - 3, 3)] {
                    p.rect(r.x + dx, r.y, w, r.h, rgb(0xC9705A));
                }
            }
        }
    } else if !lit {
        for k in 0..r.h.min(r.w) - 3 {
            p.set(r.x + 1 + k, r.bottom() - 2 - k, mix(SKY[5], MOONLIGHT, 90));
        }
    }
    for x in (r.x + 3..r.right() - 1).step_by(4) {
        p.vline(x, r.y, r.h, alpha(lead, 120));
    }
    for y in (r.y + 4..r.bottom() - 1).step_by(5) {
        p.hline(r.x, y, r.w, alpha(lead, 120));
    }
    p.vline(r.x + r.w / 2, r.y, r.h, lead);
}

/// What the shop sells, on the sill behind the glass.
fn goods(p: &mut Canvas, r: Rect, trade: Trade, seed: i32) {
    let floor = r.bottom();
    let colors = [rgb(0xB0405A), rgb(0x3F8A62), rgb(0x4A6CC0), rgb(0x8A56A8)];
    for k in 0..(r.w - 2) / 6 {
        let x = r.x + 1 + 6 * k;
        match trade {
            Trade::Potions => flask(p, x, floor, colors[pick(k, seed + 3, 4) as usize]),
            Trade::Bread => {
                let h = 3 + pick(k, seed, 2);
                p.rect(x, floor - h, 5, h, rgb(0xA8603A));
                p.hline(x + 1, floor - h - 1, 3, rgb(0xD08A4E));
            }
            Trade::Boots => {
                p.rect(x, floor - 5, 2, 5, rgb(0x6E3A34));
                p.rect(x, floor - 2, 4, 2, rgb(0x6E3A34));
            }
            Trade::None => {
                if k % 2 == 0 {
                    p.rect(x + 1, floor - 3, 3, 3, rgb(0x8A4A3E));
                    p.rect(x, floor - 7, 5, 4, MOSS.dark);
                }
            }
        }
    }
}

/// A painted board on an iron arm over the door.
fn trade_sign(p: &mut Canvas, x: i32, y: i32, trade: Trade) {
    if trade == Trade::None {
        return;
    }
    p.hline(x - 1, y - 1, 13, IRON.dark);
    let r = Rect::new(x + 1, y + 1, 11, 10);
    p.rect(r.x - 1, r.y - 1, r.w + 2, r.h + 2, shade(WOOD.dark, 130));
    p.fill(r, WAX.dark);
    p.hline(r.x, r.y, r.w, WAX.light);
    let (cx, cy) = (r.x + 5, r.y + 5);
    match trade {
        Trade::Potions => {
            p.rect(cx - 1, cy - 4, 2, 4, MOSS.dark);
            p.rect(cx - 3, cy, 6, 4, MOSS.base);
            p.hline(cx - 2, cy - 1, 4, MOSS.base);
            p.set(cx - 2, cy + 1, MOSS.light);
        }
        Trade::Bread => {
            p.soft_rect(Rect::new(cx - 4, cy - 2, 9, 5), WOOD.base);
            for k in 0..3 {
                p.vline(cx - 2 + 2 * k, cy - 1, 2, WOOD.dark);
            }
        }
        _ => {
            p.rect(cx - 2, cy - 3, 3, 6, WINE.base);
            p.rect(cx - 2, cy + 1, 6, 2, WINE.base);
            p.hline(cx - 2, cy + 3, 6, WINE.dark);
        }
    }
}

// ---------------------------------------------------------------- further away

/// Cottages on the slope: the further, the more they sink into the blue of the night.
pub fn cottages(c: &mut Canvas, ox: i32, oy: i32, w: i32) {
    for (gap, base, wide, haze) in [(31, 248, 17, 130), (43, 267, 25, 60)] {
        for n in (-ox).div_euclid(gap) - 1..=(w - ox).div_euclid(gap) + 1 {
            let r = hash(n, gap);
            if r.is_multiple_of(5) {
                continue;
            }
            let x = ox + n * gap + (r >> 4) as i32 % 9;
            let y = oy + base + (r >> 8) as i32 % 7;
            cottage(c, (x, y), wide + (r >> 12) as i32 % 6, haze, r);
        }
    }
}

fn cottage(c: &mut Canvas, (x, y): (i32, i32), w: i32, haze: u8, r: u32) {
    let far = |color: Color| mix(times(color, NIGHT), FOREST_FAR, haze);
    let wall = [&PLASTER, &PLASTER_PALE, &STONE_WARM][(r >> 16) as usize % 3];
    let roof = [&BRICK, &PLUM, &WINE, &NAVY][(r >> 18) as usize % 4];
    let h = w * 2 / 3;
    let rise = w * 3 / 5;
    // It stands on its slope.
    c.rect(x, y - h, w, h + 30, far(wall.base));
    c.vline(x, y - h, h + 30, far(wall.light));
    c.rect(x + w - w / 4, y - h, w / 4, h + 30, far(wall.dark));
    c.rect(x + w * 2 / 3, y - h - rise - 2, 3, rise, far(BRICK.dark));
    for k in 0..rise {
        let half = (w / 2 + 2) * (k + 1) / rise;
        let row = y - h - rise + k;
        c.hline(x + w / 2 - half, row, 2 * half + 1, far(roof.base));
        c.hline(x + w / 2, row, half + 1, far(roof.dark));
        c.set(x + w / 2 - half, row, far(tint(roof.light, 60)));
    }
    let count = w / 9;
    for k in 0..count {
        let wx = x + w * (2 * k + 1) / (2 * count) - 1;
        if (r >> (20 + k)) & 3 != 0 {
            c.rect(wx, y - h + 4, 3, 4, WINDOW_LIT);
            c.set(wx + 1, y - h + 4, FIRE_WHITE);
        } else {
            c.rect(wx, y - h + 4, 3, 4, far(NAVY.dark));
        }
    }
}

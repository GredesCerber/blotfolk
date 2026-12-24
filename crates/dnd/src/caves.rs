//! What lies under the guild hall, layer by layer: seen when the window is taller than
//! the scene. The top rows are also the ground of the scene itself.

use guild_gfx::Canvas;
use guild_gfx::canvas::{Color, Rect, mix, rgb, shade};

use crate::around::{GROUND, Sight};
use crate::colors::*;
use crate::furniture::{chest, flags, keg, lantern, vault};
use crate::paint::*;

type Find = fn(&mut Canvas, i32, i32);
/// A find and the room it needs, relative to the scene.
type Placed = (Find, Rect);

/// Large finds with the small one that takes the place when there is less room.
const FINDS: [(Find, Rect, Option<Placed>); 9] = [
    (
        cellar,
        Rect::new(66, 304, 130, 48),
        Some((small_chest, Rect::new(84, 300, 44, 20))),
    ),
    (
        lair,
        Rect::new(380, 304, 94, 50),
        Some((small_crystals, Rect::new(414, 300, 40, 20))),
    ),
    (
        dragon,
        Rect::new(-96, 312, 92, 34),
        Some((pot, Rect::new(-54, 303, 24, 14))),
    ),
    (lake, Rect::new(214, 346, 104, 40), None),
    (crystals, Rect::new(-160, 350, 64, 34), None),
    (crystals, Rect::new(520, 350, 64, 34), None),
    // Deeper than most windows reach.
    (gate, Rect::new(92, 404, 60, 58), None),
    (crystals, Rect::new(-40, 424, 64, 34), None),
    (crystals, Rect::new(396, 418, 64, 34), None),
];
/// Small things that always fit beside the large ones.
const TRIFLES: [Placed; 4] = [
    (skull, Rect::new(222, 304, 26, 14)),
    (mole, Rect::new(312, 302, 50, 17)),
    (old_sword, Rect::new(498, 306, 47, 12)),
    (shell_of_stone, Rect::new(-140, 306, 22, 20)),
];

/// The ground of the whole window and everything in it.
pub fn paint(c: &mut Canvas, see: &Sight, ox: i32, oy: i32) {
    for y in (oy + GROUND).max(0)..c.height() {
        for x in 0..c.width() {
            c.set(x, y, soil(x - ox, y - oy));
        }
    }
    roots(c, ox, oy);
    let fits = |r: &Rect| see.fits(Rect::new(ox + r.x - 1, oy + r.y, r.w + 2, r.h + 2));
    if see.fits(Rect::new(ox + 579, oy + GROUND, 66, 62)) {
        under_the_oak(c, ox + 612, oy + GROUND);
    }
    for (large, room, small) in FINDS {
        if fits(&room) {
            large(c, ox + room.x, oy + room.y);
        } else if let Some((small, room)) = small
            && fits(&room)
        {
            small(c, ox + room.x, oy + room.y);
        }
    }
    for (find, room) in TRIFLES {
        if fits(&room) {
            find(c, ox + room.x, oy + room.y);
        }
    }
}

/// A gentle wave through random heights every `gap` pixels.
fn wave(x: i32, gap: i32, high: u32, seed: i32) -> i32 {
    let (n, at) = (x.div_euclid(gap), x.rem_euclid(gap));
    let (a, b) = (pick(n, seed, high), pick(n + 1, seed, high));
    a + ((b - a) * at + gap / 2).div_euclid(gap)
}

/// Earth under the house: black humus, clay with stones, then slabs of rock.
pub fn soil(x: i32, y: i32) -> Color {
    let depth = y - GROUND;
    let humus = 15 + wave(x, 23, 6, 4);
    let clay = 50 + wave(x, 41, 14, 9);
    let rock = 96 + wave(x, 37, 12, 21);
    if depth >= clay {
        return bedrock(x, y, depth - clay, depth >= rock);
    }
    let (base, into) = if depth < humus {
        (EARTH.light, depth)
    } else {
        (EARTH.base, depth - humus)
    };
    if depth >= humus && into == 0 {
        return mix(EARTH.base, EARTH.dark, 120);
    }
    // Streaks of another clay follow the layer.
    if depth >= humus {
        let line = into + wave(x, 53, 9, 13);
        if (12..14).contains(&line) || (24..25).contains(&line) {
            return mix(EARTH.base, EARTH.light, 80);
        }
    }
    stone(x, y).map_or(base, |light| {
        let body = mix(base, STONE.dark, 120);
        match light {
            1 => mix(body, STONE.light, 70),
            -1 => shade(base, 90),
            _ => body,
        }
    })
}

/// One pebble in some cells of a coarse grid: 1 on its lit top, -1 in its shadow.
fn stone(x: i32, y: i32) -> Option<i32> {
    let row = (y - GROUND - 6).div_euclid(13);
    let x = x + row * 11;
    let r = hash(x.div_euclid(33) + 91, row);
    if y < GROUND + 6 || !r.is_multiple_of(3) {
        return None;
    }
    let (w, h) = (5 + (r >> 3) as i32 % 6, 3 + (r >> 6) as i32 % 3);
    let dx = x.rem_euclid(33) - 2 - (r >> 9) as i32 % 20;
    let dy = (y - GROUND - 6).rem_euclid(13) - 1 - (r >> 14) as i32 % 6;
    let corner = (dx == 0 || dx == w - 1) && (dy == 0 || dy == h - 1);
    if (0..w).contains(&dx) && (0..h).contains(&dy) && !corner {
        return Some(i32::from(dy == 0 || (dy == 1 && dx == 0)));
    }
    ((1..w).contains(&dx) && dy == h).then_some(-1)
}

/// Rough slabs, each a little lighter or darker than its neighbours.
fn bedrock(x: i32, y: i32, into: i32, deep: bool) -> Color {
    let tone = if deep {
        shade(EARTH.dark, 70)
    } else {
        mix(EARTH.dark, STONE_COLD.dark, 26)
    };
    if into == 0 {
        return mix(tone, STONE.dark, 90);
    }
    let y = y + wave(x, 29, 5, 33);
    let row = y.div_euclid(15);
    let x = x + pick(row, 14, 40) + (y.rem_euclid(15) - 7) / 4;
    let slab = x.div_euclid(38);
    if y.rem_euclid(15) == 0 || x.rem_euclid(38) == 0 {
        return shade(tone, 90);
    }
    match hash(slab, row) % 5 {
        0 => mix(tone, STONE_COLD.dark, 20),
        1 => shade(tone, 40),
        _ => tone,
    }
}

/// Thin roots that hang down from the grass and from under the foundation.
pub fn roots(c: &mut Canvas, ox: i32, oy: i32) {
    const GAP: i32 = 58;
    for n in (-ox).div_euclid(GAP) - 1..=(c.width() - ox).div_euclid(GAP) + 1 {
        let x = n * GAP + pick(n, 2, 40);
        let top = if (-8..488).contains(&x) { 8 } else { 3 };
        let long = 9 + pick(n, 12, 14);
        root(c, (ox + x, oy + GROUND + top), long, n, 2);
        if n % 2 == 0 {
            root(c, (ox + x + 3, oy + GROUND + top), long / 2, n + 50, 1);
        }
    }
}

fn root(c: &mut Canvas, (x, y): (i32, i32), long: i32, seed: i32, thick: i32) {
    let color = mix(EARTH.light, WOOD.dark, 130);
    let lean = pick(seed, 1, 3) - 1;
    let mut x = x;
    for k in 0..long {
        let w = (thick * (long - k) + long - 1) / long;
        c.rect(x, y + k, w.max(1), 1, color);
        if k % 3 == 2 {
            x += (pick(seed * 31 + k, 8, 3) - 1 + lean).clamp(-1, 1);
        }
        // A side root in the middle.
        if k == long / 2 && thick > 1 {
            let dir = if lean > 0 { -1 } else { 1 };
            for i in 1..5 {
                c.set(x + dir * i, y + k + i / 2, color);
            }
        }
    }
}

/// The oak holds a chest in its roots; somebody marked the place well.
fn under_the_oak(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x - 19, y + 30, 40, 24), 5);
    for (dx, seed, long, thick) in [
        (-13, 3, 30, 4),
        (-5, 8, 22, 4),
        (4, 11, 24, 5),
        (12, 6, 34, 4),
    ] {
        let mut px = x + dx;
        for k in 0..long {
            let w = (thick * (long - k) + long - 1) / long;
            c.rect(px, y + 2 + k, w, 1, TIMBER.dark);
            c.set(px, y + 2 + k, mix(TIMBER.dark, WOOD.dark, 150));
            if k % 2 == 1 {
                let away = if dx < 0 { -1 } else { 1 };
                px += if k > 8 && pick(k, seed, 3) > 0 {
                    away
                } else {
                    0
                };
            }
        }
    }
    chest(c, x - 8, y + 52, true);
    halo(c, (x + 1, y + 43), (26, 18), BRASS.base, 0.42);
    for (dx, w) in [(-14, 5), (12, 6)] {
        c.hline(x + dx, y + 51, w, BRASS.base);
        c.hline(x + dx + 1, y + 50, w - 3, BRASS.light);
    }
}

/// Roof and floor of a hollow at column `i`.
fn span(r: Rect, seed: i32, i: i32) -> (i32, i32) {
    let mid = (2 * i + 1 - r.w).abs() * 100 / r.w;
    let round = r.h * (mid * mid / 100) / 130;
    let top = r.y + round + pick(i / 3, seed, 4);
    (
        top,
        r.bottom() - pick(i / 7, seed + 1, 2) - i32::from(mid > 90) * 2,
    )
}

/// A hollow in the earth with a jagged roof and a flat floor.
fn hollow(c: &mut Canvas, r: Rect, seed: i32) {
    let (dark, rim) = (shade(EARTH.dark, 150), mix(EARTH.base, EARTH.light, 120));
    for i in 0..r.w {
        let (top, floor) = span(r, seed, i);
        if floor <= top {
            continue;
        }
        c.vline(r.x + i, top, floor - top, dark);
        c.vline(r.x + i, top - 2, 2, mix(EARTH.dark, EARTH.base, 120));
        c.vline(r.x + i, floor, 2, rim);
        if pick(i, seed + 2, 9) == 0 && (r.w / 6..r.w * 5 / 6).contains(&i) {
            // A stone tooth.
            let long = 3 + pick(i, 4, 5);
            c.vline(r.x + i, top, long, STONE.dark);
            c.vline(r.x + i + 1, top, long - 2, shade(STONE.dark, 110));
        }
    }
}

/// The guild's own cellar: kegs, a rack of old wine, and a mouse that found the cheese.
fn cellar(c: &mut Canvas, x: i32, y: i32) {
    let r = Rect::new(4, 4, 122, 42);
    let mut p = Canvas::new(130, 48);
    // The cut walls and the vault over the room.
    masonry(&mut p, Rect::new(0, 0, 130, 48), &STONE, (9, 5), 3);
    masonry(&mut p, r, &STONE_SOOT, (13, 7), 12);
    for k in 0..3 {
        vault(&mut p, Rect::new(4 + 41 * k, 4, 40, 30), false, &STONE_WARM);
    }
    flags(&mut p, (4, 126), 42, &STONE);
    for (kx, ky) in [(14, 33), (30, 33), (22, 20)] {
        keg(&mut p, kx, ky, 7);
    }
    p.rect(6, 41, 33, 2, WOOD.base);
    // Bottles lie with their necks to the viewer.
    p.rect(88, 15, 34, 26, TIMBER.dark);
    for row in 0..4 {
        for col in 0..5 {
            let (bx, by) = (90 + col * 6 + row % 2 * 2, 16 + row * 6);
            let t = [&MOSS, &WINE, &MOSS, &PLUM][pick(col, row + 3, 4) as usize];
            p.soft_rect(Rect::new(bx, by, 5, 5), t.dark);
            p.rect(bx + 1, by + 1, 3, 3, t.base);
            p.set(bx + 1, by + 1, t.light);
        }
        p.hline(88, 21 + row * 6, 34, WOOD.base);
    }
    // Sacks, a crate with a candle end, and cheese.
    for (sx, w, h) in [(46, 11, 9), (54, 12, 12)] {
        p.soft_rect(Rect::new(sx, 42 - h, w, h), OAK.dark);
        p.hline(sx + 1, 42 - h, w - 4, OAK.base);
        p.vline(sx + 1, 43 - h, h - 3, OAK.base);
        p.rect(sx + w / 2 - 1, 40 - h, 3, 3, OAK.base);
    }
    p.rect(74, 38, 7, 4, BRASS.light);
    p.set(76, 39, BRASS.dark);
    p.set(79, 40, BRASS.dark);
    p.rect(74, 37, 4, 1, BRASS.light);
    let mouse = ["..m.m", ".mmkm", "mmmmp", "m.m.."];
    let colors = [
        ('m', STEEL.light),
        ('k', rgb(0x2A1E30)),
        ('p', rgb(0xE8A0A0)),
    ];
    p.sprite(&mouse, &colors, 68, 38, false);
    light_up(
        &mut p,
        Rect::new(0, 0, 130, 48),
        [0.34, 0.30, 0.44],
        &[lamp(66, 18, 62, 40, TORCH), lamp(66, 20, 34, 26, CANDLE)],
    );
    lantern(&mut p, 66, 5, 20);
    halo(&mut p, (66, 20), (28, 24), FIRE, 0.42);
    // The walls were built from inside: their stones reach unevenly into the clay.
    for row in 0..10 {
        for (side, seed) in [(-1, 61), (1, 62)] {
            let out = 1 + pick(row, seed, 5);
            let sx = if side < 0 { x - out } else { x + 130 };
            let tone = [STONE.dark, STONE.base][(row % 2) as usize];
            c.rect(sx, y + row * 5, out, 4, times(tone, [0.5, 0.45, 0.6]));
            c.hline(sx, y + row * 5, out, times(STONE.light, [0.5, 0.45, 0.6]));
        }
    }
    c.blit(&p, x, y);
    // A ladder goes up to the trapdoor in the tavern.
    for dx in [46, 52] {
        c.vline(x + dx, y - 6, 34, times(OAK.base, [0.6, 0.5, 0.5]));
    }
    for k in 0..7 {
        c.hline(x + 47, y - 4 + 5 * k, 5, times(OAK.light, [0.6, 0.5, 0.5]));
    }
}

/// Where the monster comes from: a nest, and one egg that is already awake.
fn lair(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y, 94, 48), 22);
    halo(c, (x + 46, y + 38), (54, 36), rgb(0x2F9A70), 0.62);
    // A hoard to sleep on.
    for i in 0..58_i32 {
        let mid = (i - 29).abs();
        let high = 7 - mid * mid / 130 + pick(i / 2, 4, 2);
        let px = x + 17 + i;
        if high > 0 {
            c.vline(px, y + 46 - high, high, BRASS.dark);
            c.set(px, y + 46 - high, BRASS.base);
            if pick(i, 7, 4) == 0 {
                c.set(px, y + 47 - high + pick(i, 8, high as u32), BRASS.light);
            }
        }
    }
    // Straw around the eggs.
    for i in 0..44 {
        let px = x + 24 + i;
        c.vline(px, y + 38 - pick(i, 9, 3), 4, OAK.dark);
        if i % 3 == 0 {
            c.set(px, y + 37 - pick(i, 9, 3), OAK.base);
        }
    }
    let egg = [
        "...LL....",
        "..LLgg...",
        ".LLgggg..",
        ".Lgggsg..",
        "Lggggggg.",
        "Lgsggggd.",
        "ggggggsd.",
        "gggsgggd.",
        ".gggggdd.",
        "..gggdd..",
    ];
    let shell = [
        ('L', MOSS.light),
        ('g', MOSS.base),
        ('d', MOSS.dark),
        ('s', WINE.light),
    ];
    for (dx, dy) in [(30, 28), (52, 28), (41, 26)] {
        outlined(c, Rect::new(x + dx, y + dy, 9, 10), |c| {
            c.sprite(&egg, &shell, 0, 0, false)
        });
    }
    // The one in the middle looks around.
    c.rect(x + 42, y + 29, 6, 4, shade(MOSS.dark, 190));
    c.set(x + 41, y + 30, shade(MOSS.dark, 190));
    c.set(x + 48, y + 31, shade(MOSS.dark, 190));
    c.rect(x + 43, y + 30, 1, 2, FIRE_YELLOW);
    c.rect(x + 46, y + 30, 1, 2, FIRE_YELLOW);
    for (dx, h) in [(12, 6), (16, 4), (76, 5), (81, 7)] {
        c.vline(x + dx, y + 45 - h, h, BONE.dark);
        c.hline(x + dx - 1, y + 44 - h, 3, FUNGUS);
        c.hline(x + dx - 1, y + 45 - h, 3, rgb(0x46B08A));
    }
    // Leftovers of the last supper.
    c.hline(x + 66, y + 43, 8, BONE.base);
    c.rect(x + 65, y + 42, 2, 3, BONE.base);
    c.rect(x + 73, y + 42, 2, 3, BONE.light);
}

fn small_chest(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y + 1, 44, 18), 3);
    chest(c, x + 13, y + 18, true);
    halo(c, (x + 22, y + 11), (28, 14), BRASS.base, 0.42);
    for (dx, w) in [(6, 5), (34, 6)] {
        c.hline(x + dx, y + 17, w, BRASS.base);
        c.hline(x + dx + 1, y + 16, w - 3, BRASS.light);
    }
}

fn small_crystals(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y + 1, 40, 18), 8);
    halo(c, (x + 20, y + 14), (30, 18), RUNE_DARK, 0.8);
    for (dx, tall, wide, lean) in [(10, 6, 3, -1), (15, 11, 4, 0), (21, 9, 4, 1), (27, 5, 3, 1)] {
        crystal(c, (x + dx, y + 18), (wide, tall), lean);
    }
}

/// A jar somebody hid and forgot; the coins found their own way out.
fn pot(c: &mut Canvas, x: i32, y: i32) {
    outlined(c, Rect::new(x, y, 13, 13), |c| {
        let t = &BRICK;
        c.soft_rect(Rect::new(0, 3, 12, 10), t.base);
        c.vline(1, 4, 7, t.light);
        c.rect(9, 4, 3, 8, t.dark);
        c.hline(1, 7, 10, t.dark);
        c.rect(2, 0, 8, 3, t.base);
        c.hline(2, 0, 8, t.light);
    });
    for (dx, dy) in [(14, 11), (17, 12), (16, 9), (20, 12), (22, 10)] {
        c.rect(x + dx, y + dy, 2, 1, BRASS.light);
        c.set(x + dx + 1, y + dy, BRASS.base);
    }
}

fn skull(c: &mut Canvas, x: i32, y: i32) {
    let (bone, lit) = (
        mix(BONE.dark, EARTH.base, 70),
        mix(BONE.base, EARTH.base, 40),
    );
    for (dx, dy) in [(12, 9), (15, 5)] {
        c.rect(x + dx, y + dy, 9, 2, bone);
        c.hline(x + dx, y + dy, 9, lit);
        for end in [dx - 1, dx + 8] {
            c.rect(x + end, y + dy - 1, 2, 4, lit);
        }
    }
    outlined(c, Rect::new(x, y + 1, 11, 11), |c| {
        c.soft_rect(Rect::new(0, 0, 11, 8), lit);
        c.vline(10, 2, 5, bone);
        c.rect(2, 7, 7, 4, bone);
        for dx in [2, 6] {
            c.rect(dx, 3, 3, 3, shade(EARTH.dark, 140));
        }
        c.set(5, 6, shade(EARTH.dark, 140));
        for dx in [3, 5, 7] {
            c.vline(dx, 8, 3, lit);
        }
    });
}

/// A mole at work with a lamp on its head.
fn mole(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y, 50, 16), 31);
    halo(c, (x + 38, y + 8), (26, 15), FIRE, 0.8);
    let art = [
        "........yyy.....",
        "......llyyyY....",
        "...llllmmmmm....",
        "..lmmmmmmmkmmm..",
        ".lmmmmmmmmmmmmpp",
        ".mmmmdmmmmmdww..",
        "tmdddpp.ddpp....",
    ];
    let colors = [
        ('l', rgb(0xA490B8)),
        ('m', rgb(0x7E6C9A)),
        ('d', rgb(0x56486E)),
        ('w', rgb(0xC4B4CC)),
        ('k', rgb(0x1E1630)),
        ('p', rgb(0xF0B0B0)),
        ('t', rgb(0xE0A0A8)),
        ('y', BRASS.base),
        ('Y', FIRE_WHITE),
    ];
    c.sprite(&art, &colors, x + 15, y + 7, false);
    // The heap it leaves behind.
    for i in 0..4 {
        c.hline(x + 4 + i, y + 13 - i, 9 - 2 * i, EARTH.light);
    }
}

/// Nobody knows who shut this gate, or what is behind it.
fn gate(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y, 60, 57), 27);
    halo(c, (x + 30, y + 36), (40, 36), RUNE_DARK, 0.7);
    let dim = |color: Color| times(color, [0.44, 0.52, 0.70]);
    let door = Rect::new(x + 17, y + 20, 27, 35);
    let rim = Rect::new(door.x - 4, door.y - 4, 35, 39);
    fill_arch(c, rim, false, dim(STONE_COLD.light));
    fill_arch(c, rim.inset(1), false, dim(STONE_COLD.base));
    fill_arch(c, door, false, dim(STONE_COLD.dark));
    c.vline(door.x + 13, door.y, 35, shade(STONE_COLD.dark, 170));
    for (dx, dy) in [(6, 13), (19, 13), (6, 23), (19, 23)] {
        c.vline(door.x + dx, door.y + dy, 5, RUNE);
        c.set(door.x + dx + 1, door.y + dy + (dy + dx) % 4, RUNE);
        c.set(door.x + dx - 1, door.y + dy + 3, RUNE);
    }
    c.disc(door.x + 13, door.y + 10, 3, RUNE_DARK);
    c.disc(door.x + 13, door.y + 10, 1, RUNE_WHITE);
}

/// A snail as old as the rock.
fn shell_of_stone(c: &mut Canvas, x: i32, y: i32) {
    let (dark, base, light) = (
        mix(EARTH.dark, STONE.dark, 60),
        mix(EARTH.base, STONE.base, 130),
        mix(EARTH.light, STONE.light, 150),
    );
    c.disc(x + 10, y + 10, 9, base);
    for i in 0..46 {
        let a = i as f32 * 0.36;
        let r = 9.0 - i as f32 * 0.19;
        let (px, py) = (10.0 + a.cos() * r, 10.0 + a.sin() * r);
        let color = if a.sin() + a.cos() < 0.0 { light } else { dark };
        c.set(x + px.round() as i32, y + py.round() as i32, color);
    }
}

fn crystals(c: &mut Canvas, x: i32, y: i32) {
    hollow(c, Rect::new(x, y, 64, 32), 8);
    halo(c, (x + 30, y + 24), (38, 26), RUNE_DARK, 0.8);
    for (dx, tall, wide, lean) in [
        (14, 9, 3, -1),
        (20, 16, 5, 0),
        (28, 21, 6, 1),
        (36, 13, 4, 1),
        (43, 8, 3, 1),
    ] {
        crystal(c, (x + dx, y + 31), (wide, tall), lean);
    }
}

/// One crystal with its foot at `y`, leaning to a side.
fn crystal(c: &mut Canvas, (x, y): (i32, i32), (wide, tall): (i32, i32), lean: i32) {
    for i in 0..tall {
        let w = if i < 3 { 1 + i * wide / 3 } else { wide };
        let px = x + lean * (tall - i) / 5 + (wide - w) / 2;
        let py = y - tall + i;
        c.hline(px, py, w, RUNE);
        c.set(px, py, RUNE_WHITE);
        if w > 2 {
            c.hline(px + w - w / 2, py, w / 2, RUNE_DARK);
        }
    }
}

/// Still water that nobody has crossed.
fn lake(c: &mut Canvas, x: i32, y: i32) {
    let r = Rect::new(x, y, 104, 38);
    hollow(c, r, 15);
    for i in 0..r.w {
        let (top, floor) = span(r, 15, i);
        // The shore is shallow.
        let shore = i.min(r.w - 1 - i);
        let floor = floor - (12 - shore).max(0) * 3 / 4;
        for py in (y + 28).max(top)..floor {
            let deep = (py - y - 28) as u8;
            let color = if deep == 0 {
                NAVY.light
            } else {
                mix(NAVY.base, NAVY.dark, 60 + deep * 18)
            };
            c.set(x + i, py, color);
        }
    }
    for (dx, dy, w) in [(22, 31, 9), (48, 33, 13), (70, 31, 7), (34, 35, 8)] {
        c.hline(x + dx, y + dy, w, NAVY.light);
    }
    // Something looks out of it.
    for i in 0..3 {
        let dx = 40 + i * 9;
        c.rect(x + dx, y + 25 + i % 2, 6, 5 - i % 2, MOSS.dark);
        c.hline(x + dx + 1, y + 24 + i % 2, 4, MOSS.base);
    }
    c.rect(x + 30, y + 19, 5, 10, MOSS.dark);
    c.rect(x + 25, y + 18, 9, 5, MOSS.base);
    c.hline(x + 26, y + 17, 6, MOSS.light);
    c.set(x + 27, y + 19, FIRE_YELLOW);
}

/// Somebody's good blade, lost long ago.
fn old_sword(c: &mut Canvas, x: i32, y: i32) {
    outlined(c, Rect::new(x, y, 46, 11), |c| {
        for i in 0..32 {
            let top = 4 + i / 12;
            c.vline(
                13 + i,
                top,
                if i > 28 { 1 } else { 3 },
                mix(STEEL.dark, EARTH.base, 60),
            );
            c.set(13 + i, top, mix(STEEL.base, EARTH.base, 60));
        }
        c.rect(3, 3, 9, 3, WOOD.dark);
        c.hline(3, 3, 9, WOOD.base);
        c.rect(0, 2, 3, 4, BRASS.base);
        c.rect(11, 0, 3, 10, BRASS.base);
        c.vline(11, 0, 9, BRASS.light);
    });
}

/// The last dragon of these lands lies where it fell asleep.
fn dragon(c: &mut Canvas, x: i32, y: i32) {
    let bone: Color = mix(BONE.dark, EARTH.base, 80);
    let lit = mix(BONE.base, EARTH.base, 40);
    let dim = mix(BONE.dark, EARTH.base, 150);
    // Wing bones behind the back.
    for (dx, dy) in [(36, 0), (46, 3), (55, 8)] {
        c.line(x + 40, y + 14, x + dx, y + dy, dim);
        c.line(x + dx, y + dy, x + dx + 16, y + 13 + dy / 2, dim);
    }
    // The spine runs down into a long tail.
    for i in 0..15 {
        let px = x + 20 + i * 5;
        let bend = [6, 3, 1, 0, 0, 0, 1, 2, 4, 7, 10, 13, 15, 16, 16][i as usize];
        let h = if i < 9 { 3 } else { 2 };
        c.rect(px, y + 12 + bend, 4, h, bone);
        c.hline(px, y + 12 + bend, 3, lit);
        c.set(px + 1, y + 11 + bend, bone);
        if (2..9).contains(&i) {
            let long = 15 - (i - 5).abs() * 2;
            for k in 0..long {
                let px = px + 1 + k * k / 30;
                c.set(px, y + 15 + bend + k, if k < long / 2 { lit } else { bone });
            }
        }
    }
    outlined(c, Rect::new(x, y + 12, 24, 17), |c| {
        // Horns, the skull, a jaw full of teeth.
        c.line(17, 4, 23, 0, lit);
        c.line(18, 5, 23, 2, bone);
        c.soft_rect(Rect::new(9, 3, 13, 9), lit);
        c.soft_rect(Rect::new(0, 6, 14, 5), lit);
        c.hline(9, 11, 12, bone);
        c.rect(12, 5, 4, 4, shade(EARTH.dark, 140));
        c.set(2, 7, shade(EARTH.dark, 140));
        for i in 0..5 {
            c.vline(2 + i * 2, 11, 1 + i % 2, lit);
        }
        c.rect(2, 14, 15, 2, bone);
        c.rect(15, 12, 4, 3, bone);
        c.hline(2, 14, 12, lit);
    });
}

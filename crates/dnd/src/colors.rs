//! The one palette of this world. Local colours are as seen in full light: the light map
//! of a room (`paint::light_up`) turns them to violet shadow or warm firelight.

use guild_gfx::canvas::{Color, rgb};

/// Three tones of one material.
#[derive(Clone, Copy, Debug)]
pub struct Tones {
    pub dark: Color,
    pub base: Color,
    pub light: Color,
}

const fn tones(dark: u32, base: u32, light: u32) -> Tones {
    Tones {
        dark: rgb(dark),
        base: rgb(base),
        light: rgb(light),
    }
}

// Building.
pub const STONE: Tones = tones(0x6F678A, 0x877E9F, 0xA39ABA);
pub const STONE_WARM: Tones = tones(0x7E6A74, 0x957E86, 0xB39A9C);
pub const STONE_COLD: Tones = tones(0x5D6590, 0x7480AC, 0x95A2CB);
pub const STONE_TOWER: Tones = tones(0x5B5490, 0x6F68AB, 0x8D88C9);
pub const STONE_SOOT: Tones = tones(0x5F5264, 0x766673, 0x96848C);
pub const STONE_DEEP: Tones = tones(0x47667A, 0x587B8C, 0x7AA0AB);
pub const PLASTER: Tones = tones(0x8F6B57, 0xA98066, 0xC49A78);
pub const BRICK: Tones = tones(0x8A4A44, 0xA85D4E, 0xC87C60);

// Things.
pub const TIMBER: Tones = tones(0x55353A, 0x744A40, 0x956347);
pub const WOOD: Tones = tones(0x7A4A38, 0xA26A42, 0xCB9358);
pub const OAK: Tones = tones(0x93603B, 0xC08A4F, 0xE6B871);
pub const BRASS: Tones = tones(0xA06A2C, 0xDBA23F, 0xFBDD84);
pub const IRON: Tones = tones(0x45435F, 0x67668A, 0xA0A2C4);
pub const STEEL: Tones = tones(0x6E7398, 0xA3A9C8, 0xDDE1F0);
pub const PAPER: Tones = tones(0xBFA070, 0xE6D09C, 0xFBF0CE);
pub const WINE: Tones = tones(0x722640, 0x9E3649, 0xC9574F);
pub const NAVY: Tones = tones(0x2D3468, 0x40509A, 0x6C82CC);
pub const MOSS: Tones = tones(0x33574A, 0x4B7A57, 0x7AA566);
pub const PLUM: Tones = tones(0x4C2F63, 0x6B4588, 0x9468B2);
pub const TEAL: Tones = tones(0x2B5566, 0x3D7C88, 0x6CB0AE);
pub const OCHRE: Tones = tones(0x85592F, 0xB4823C, 0xDDB25E);
pub const BONE: Tones = tones(0xA79A92, 0xD6CBB6, 0xF5EFDC);
pub const WAX: Tones = tones(0xCDB58C, 0xF0E2BC, 0xFFF8E2);
pub const EARTH: Tones = tones(0x2A2036, 0x3A2B3F, 0x523C4C);
pub const GRASS: Tones = tones(0x24423F, 0x35604B, 0x5C8E58);

/// Spines on the shelves: calmer than any creature.
pub const BOOKS: [Tones; 7] = [
    tones(0x6A343F, 0x8C474A, 0xAD6A5C),
    tones(0x3A4A70, 0x4F648F, 0x7488AE),
    tones(0x3F5A4C, 0x56785C, 0x7C9A72),
    tones(0x86633C, 0xA9834E, 0xCDAA6E),
    tones(0x54406E, 0x71588E, 0x967DB0),
    tones(0x7E7068, 0xA3937F, 0xC6B79C),
    tones(0x5C3D36, 0x7C5546, 0xA07860),
];

// Things that shine by themselves and take no light from the room.
pub const FIRE_RED: Color = rgb(0xD5402F);
pub const FIRE: Color = rgb(0xF47B2A);
pub const FIRE_YELLOW: Color = rgb(0xFFC043);
pub const FIRE_WHITE: Color = rgb(0xFFF3B4);
pub const RUNE: Color = rgb(0x6FE3F2);
pub const RUNE_WHITE: Color = rgb(0xD8FBFF);
pub const RUNE_DARK: Color = rgb(0x2F86B8);
pub const MOON: Color = rgb(0xF6F0D2);
pub const MOON_DARK: Color = rgb(0xD5CBB4);
pub const MOONLIGHT: Color = rgb(0xA9C6FF);
pub const FUNGUS: Color = rgb(0x7CF0B0);

/// Night sky from the zenith to the horizon.
pub const SKY: [Color; 7] = [
    rgb(0x121130),
    rgb(0x171840),
    rgb(0x1D2253),
    rgb(0x273067),
    rgb(0x35427D),
    rgb(0x495792),
    rgb(0x6670A5),
];
pub const STAR: Color = rgb(0xDDE6FF);
pub const STAR_DIM: Color = rgb(0x7F8CC4);
pub const PEAK_FAR: Color = rgb(0x3A4681);
pub const PEAK_FAR_LIT: Color = rgb(0x5A68A3);
pub const PEAK_NEAR: Color = rgb(0x29315F);
pub const PEAK_NEAR_LIT: Color = rgb(0x36407A);
pub const FOREST_FAR: Color = rgb(0x1F2A4E);
pub const FOREST: Color = rgb(0x18213F);
pub const FOREST_NEAR: Color = rgb(0x121A32);
pub const HAZE: Color = rgb(0x44508C);
pub const WINDOW_LIT: Color = rgb(0xFFC76A);

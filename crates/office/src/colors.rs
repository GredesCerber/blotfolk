//! Every colour of the office in one place. Materials are given as seen in plain
//! light; [`crate::light`] turns them into an evening.

use guild_gfx::Color;
use guild_gfx::canvas::rgb;

// Wood.
pub const OAK: Color = rgb(0xB9824F);
pub const WALNUT: Color = rgb(0x8E5A3E);
pub const MAHOGANY: Color = rgb(0x8A4638);
pub const PALE_WOOD: Color = rgb(0xD6A56C);
pub const BEAM: Color = rgb(0x6E4638);

// Walls.
pub const LIBRARY_GREEN: Color = rgb(0x5C7F70);
pub const BROWSE_BLUE: Color = rgb(0x4D638F);
pub const STUDY_RED: Color = rgb(0x8C4658);
pub const LEAD_BRICK: Color = rgb(0x9C6457);
pub const WRITE_PLUM: Color = rgb(0x80659A);
pub const LOUNGE_CREAM: Color = rgb(0xA98468);
pub const LOUNGE_TILE: Color = rgb(0x5E9891);
pub const SERVER_SLATE: Color = rgb(0x5D6A8C);
pub const STAIR_OCHRE: Color = rgb(0xA97B52);
pub const STAIR_PAINT: Color = rgb(0xC9AE90);
pub const OUTER_BRICK: Color = rgb(0xA4584A);
pub const PLASTER: Color = rgb(0xC9A58A);
pub const STONE: Color = rgb(0x8D859C);

// Metal, cloth, things.
pub const BRASS: Color = rgb(0xE3AE4A);
pub const STEEL: Color = rgb(0x8E98B4);
pub const IRON: Color = rgb(0x4B4C68);
pub const LEATHER: Color = rgb(0x9C4F3C);
pub const LEATHER_DARK: Color = rgb(0x6B3440);
pub const VELVET: Color = rgb(0x55699E);
pub const CURTAIN: Color = rgb(0x5B8F74);
pub const PAPER: Color = rgb(0xF2E4C8);
pub const LEAF: Color = rgb(0x5FA45A);
pub const LEAF_DARK: Color = rgb(0x3F7F5C);
pub const CLAY: Color = rgb(0xC87850);
pub const CERAMIC: Color = rgb(0xE8DCCB);
pub const MINT: Color = rgb(0x8CCBB4);
pub const HAZARD: Color = rgb(0xF0B93A);
pub const HAZARD_DARK: Color = rgb(0x3A3148);
pub const RED: Color = rgb(0xD8493F);

/// Spines of books, muted so that heads and bubbles stand out.
pub const BOOKS: [Color; 8] = [
    rgb(0xA6503F),
    rgb(0x4E7A8C),
    rgb(0xC08A4A),
    rgb(0x5F8A5B),
    rgb(0x7A5A92),
    rgb(0xB8A07A),
    rgb(0x884050),
    rgb(0x46608E),
];

/// Sticky notes.
pub const NOTES: [Color; 5] = [
    rgb(0xF6D860),
    rgb(0xF08FA8),
    rgb(0x8FD1EE),
    rgb(0xA6DB86),
    rgb(0xF4A860),
];

// Things that shine by themselves: never darkened by the evening.
pub const BULB: Color = rgb(0xFFF3C4);
pub const LAMP_WARM: Color = rgb(0xFFCE7A);
pub const LAMP_GREEN: Color = rgb(0x4FA06A);
pub const SCREEN_OFF: Color = rgb(0x232643);
pub const SCREEN: Color = rgb(0x16283C);
pub const SCREEN_EDGE: Color = rgb(0x2A5468);
pub const CYAN: Color = rgb(0x6FE3E1);
pub const TERMINAL: Color = rgb(0x7CF08A);
pub const LED_GREEN: Color = rgb(0x74E07A);
pub const LED_AMBER: Color = rgb(0xFFC04A);
pub const LED_RED: Color = rgb(0xFF5A52);
pub const LED_OFF: Color = rgb(0x3B4562);
pub const CODE: [Color; 5] = [
    rgb(0x8EC5F0),
    rgb(0xF4A9C4),
    rgb(0xF9D65C),
    rgb(0x9BE08A),
    rgb(0xD9D2F0),
];

/// Light of lamps, screens and the sky; added to the darkness of a room.
pub const LIGHT_WARM: Color = rgb(0xFFC27C);
pub const LIGHT_GOLD: Color = rgb(0xFFB054);
pub const LIGHT_DUSK: Color = rgb(0x8A7CFF);
pub const LIGHT_CYAN: Color = rgb(0x5CC8E8);
pub const LIGHT_RED: Color = rgb(0xFF5048);

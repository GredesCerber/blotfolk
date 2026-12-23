//! Colours both worlds share, so that a role is recognised in either of them.

use guild_core::event::Role;
use guild_core::stage::Figure;
use guild_gfx::Color;
use guild_gfx::canvas::rgb;

pub const OUTLINE: Color = rgb(0x1E1830);
pub const WHITE: Color = rgb(0xFFFDF5);
pub const GOOD: Color = rgb(0x6CC24A);
pub const BAD: Color = rgb(0xE5484D);
pub const WARN: Color = rgb(0xF5B942);

pub fn role_color(role: Role) -> Color {
    rgb(match role {
        Role::Scout => 0x62BD5B,
        Role::Reader => 0x4C8FE2,
        Role::Advisor => 0x9C6FE4,
        Role::Reviewer => 0xE2587C,
        Role::Fixer => 0xEFB03C,
        Role::Maker => 0x36B9B1,
        Role::Planner => 0xB4C750,
        Role::Other => 0x9BA5BC,
    })
}

pub fn figure_color(figure: Figure) -> Color {
    match figure {
        Figure::Lead => rgb(0xF1E3C6),
        Figure::Worker(role) => role_color(role),
    }
}

const BANNERS: [u32; 8] = [
    0xD8413F, 0x3F7BD9, 0x3FA65A, 0xE7B52C, 0x8D53C8, 0xE9803A, 0x2DA7B8, 0xD85B9F,
];

/// Colour of a project's banner.
pub fn banner_color(number: usize) -> Color {
    rgb(BANNERS[number % BANNERS.len()])
}

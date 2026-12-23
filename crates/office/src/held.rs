//! Things in hands. The anchor is the hand itself, which is drawn over them.

use guild_core::event::{Action, Role};
use guild_core::stage::Figure;
use guild_gfx::Color;
use guild_gfx::canvas::rgb;
use guild_kit::creature::Art;

const INK: Color = rgb(0x2A2038);
const WHITE: Color = rgb(0xFFFDF5);

pub fn held(figure: Figure, action: Action) -> Option<Art> {
    use Figure::{Lead, Worker};
    Some(match (action, figure) {
        (Action::Reading, Worker(Role::Reader | Role::Reviewer)) => SHEETS,
        (Action::Reading, Worker(Role::Advisor)) => TOME,
        (Action::Reading, _) => BOOK,
        (Action::Searching, Worker(Role::Scout)) => LAMP,
        (Action::Searching, _) => LENS,
        (Action::Browsing, _) => TABLET,
        (Action::Writing, Worker(Role::Reviewer)) => RED_PEN,
        (Action::Writing, Worker(Role::Maker | Role::Fixer)) => return None,
        (Action::Writing, _) => PENCIL,
        (Action::Running, Worker(Role::Fixer)) => WRENCH,
        (Action::Running, _) => PLUG,
        (Action::Delegating, Lead) => MEGAPHONE,
        (Action::Delegating, Worker(Role::Planner)) => CLIPBOARD,
        (Action::Delegating, _) => NOTE,
        (Action::Reporting, _) => PARCEL,
        (Action::Thinking | Action::Waiting, _) => return None,
    })
}

/// Open, seen from the side of the covers.
const BOOK: Art = Art {
    rows: &[
        "..ww...ww..",
        ".owwwowwwo.",
        "obbbbdbbbbo",
        "obbbbdbyybo",
        "obbbbdbyybo",
        "obbbbdbbbbo",
        "obbbbdbbbbo",
        ".ooooooooo.",
    ],
    colors: &[('o', INK), ('w', WHITE), ('y', rgb(0xFFE070))],
    at: (-2, -6),
};
const TOME: Art = Art {
    rows: &[
        "..www...www..",
        ".owwwwowwwwo.",
        "onnnnnmnnnnno",
        "onynnnmnnnyno",
        "onnnnnmnyynno",
        "onnnnnmnyynno",
        "onynnnmnnnyno",
        "onnnnnmnnnnno",
        ".ooooobooooo.",
        "......b......",
    ],
    colors: &[
        ('o', rgb(0x3A2030)),
        ('w', rgb(0xF6E6C4)),
        ('n', rgb(0xA8464E)),
        ('m', rgb(0x7A2C3C)),
        ('y', rgb(0xF0C25A)),
    ],
    at: (-2, -7),
};
const SHEETS: Art = Art {
    rows: &[
        ".oooooooo",
        "oowwwwwwo",
        "owowssswo",
        "owowwwwwo",
        "owowsswwo",
        "owowwwrwo",
        "oooooooo.",
    ],
    colors: &[
        ('o', INK),
        ('w', WHITE),
        ('s', rgb(0x8C87A0)),
        ('r', rgb(0xE5484D)),
    ],
    at: (-1, -5),
};
const LENS: Art = Art {
    rows: &[
        "...oooo.", "..ogccgo", "..ocwcco", "..occcco", "..ogccgo", ".oynooo.", "oyno....",
        "ono.....", ".o......",
    ],
    colors: &[
        ('o', INK),
        ('c', rgb(0xA8E0F4)),
        ('g', rgb(0xE3AE4A)),
        ('w', WHITE),
        ('y', rgb(0xC98A4A)),
        ('n', rgb(0x8A5A34)),
    ],
    at: (0, -6),
};
/// A torch with a small beam.
const LAMP: Art = Art {
    rows: &[
        "........y..",
        "......yyl..",
        ".ooooolllyy",
        "obbdkollll.",
        ".ooooolllyy",
        "......yyl..",
        "........y..",
    ],
    colors: &[
        ('o', INK),
        ('k', rgb(0x9A94B8)),
        ('l', rgb(0xFFF3C4)),
        ('y', rgb(0xFFD36E)),
    ],
    at: (0, -4),
};
const TABLET: Art = Art {
    rows: &[
        "ooooooo", "occcwco", "ocgccco", "oggcgco", "occcggo", "ooookoo",
    ],
    colors: &[
        ('o', INK),
        ('c', rgb(0x4FA0E0)),
        ('g', rgb(0x8AD47A)),
        ('w', WHITE),
        ('k', rgb(0x9A94B8)),
    ],
    at: (1, -4),
};
const PENCIL: Art = Art {
    rows: &[
        "......rr.",
        ".....orro",
        "....oyyo.",
        "...oyyo..",
        "..oyyo...",
        "..opo....",
        "..k......",
    ],
    colors: &[
        ('o', rgb(0x5A3A24)),
        ('y', rgb(0xF8CC48)),
        ('r', rgb(0xF08FA8)),
        ('p', rgb(0xF2D2A8)),
        ('k', INK),
    ],
    at: (-1, -5),
};
const RED_PEN: Art = Art {
    rows: &[
        "......rr.",
        ".....orro",
        "....orro.",
        "...orro..",
        "..owwo...",
        "..oro....",
        "..r......",
    ],
    colors: &[('o', rgb(0x5A1428)), ('r', rgb(0xF0444A)), ('w', WHITE)],
    at: (-1, -5),
};
const WRENCH: Art = Art {
    rows: &[
        ".oo.oo..", "oso.oso.", "osoooso.", "osssso..", ".osso...", ".oslo...", ".oslo...",
        ".oslo...", ".oooo...",
    ],
    colors: &[('o', INK), ('s', rgb(0xB8BED6)), ('l', rgb(0xEEF0FA))],
    at: (-2, -7),
};
/// A cable to put the thing together again.
const PLUG: Art = Art {
    rows: &[
        "......oooo..",
        ".....obbbomm",
        "ccccccbbbo..",
        "c....obbbomm",
        ".c....oooo..",
        "..cc........",
    ],
    colors: &[('o', INK), ('c', rgb(0x5A5478)), ('m', rgb(0xDADDEA))],
    at: (-4, -3),
};
const MEGAPHONE: Art = Art {
    rows: &[
        "......oo", "...ooowo", "ooowwbwo", "obwwwbwo", "obwwwbwo", "ooowwbwo", ".ko.oowo",
        ".oo...oo",
    ],
    colors: &[('o', INK), ('w', WHITE), ('k', rgb(0x9A94B8))],
    at: (-1, -5),
};
const CLIPBOARD: Art = Art {
    rows: &[
        "..okko..", "onnkknno", "onwwwwno", "onbsswno", "onwwwwno", "onbsswno", "onwwwwno",
        "oooooooo",
    ],
    colors: &[
        ('o', INK),
        ('n', rgb(0xB87A48)),
        ('w', WHITE),
        ('k', rgb(0xC8CCE0)),
        ('s', rgb(0x8C87A0)),
    ],
    at: (0, -6),
};
const NOTE: Art = Art {
    rows: &[
        "oooooo.", "oyyyyo.", "ysssyo.", "yyyyyo.", "yssyoo.", "ooooo..",
    ],
    colors: &[
        ('o', rgb(0x6A5024)),
        ('y', rgb(0xFFE070)),
        ('s', rgb(0xA8803C)),
    ],
    at: (1, -5),
};

/// Against a bug: a fly swatter.
pub const SWATTER: Art = Art {
    rows: &[
        "...........oooooo.",
        "..........ogggggo.",
        ".........oggogoggo",
        ".........ogogogogo",
        ".........oggogoggo",
        ".........ogogogogo",
        ".........oggogggo.",
        "........olgggggo..",
        "......ollooooo....",
        "....ollo..........",
        "..ollo............",
        "ollo..............",
        ".o................",
    ],
    colors: &[
        ('o', rgb(0x1C4A3A)),
        ('g', rgb(0x6CE0A0)),
        ('l', rgb(0xE8F6E0)),
    ],
    at: (-2, -11),
};

pub const MUG: Art = Art {
    rows: &[
        "...v.....",
        "....v....",
        "...v.....",
        ".oooooo..",
        "ohhhhhhoo",
        "owwwwwso.o",
        "obbbbbdo.o",
        "owwwwwsoo.",
        "owwwwwso..",
        ".oooooo...",
    ],
    colors: &[
        ('o', rgb(0x3A2A40)),
        ('h', rgb(0x8A5238)),
        ('w', WHITE),
        ('s', rgb(0xCFC4D4)),
        ('v', rgb(0xCBBBD8)),
    ],
    at: (-1, -7),
};

/// A folder with a check mark.
pub const PARCEL: Art = Art {
    rows: &[
        ".oooo.......",
        "obbbdoooooo.",
        "onnnnnnnnnlo",
        "onwwwwwwgnlo",
        "onwwwwwggnso",
        "ongwwwggwnso",
        "onggwggwwnso",
        "onwgggwwwnso",
        "onwwgwwwwnso",
        "osssssssssso",
        ".oooooooooo.",
    ],
    colors: &[
        ('o', rgb(0x4A3020)),
        ('n', rgb(0xE8B25E)),
        ('l', rgb(0xFFD992)),
        ('s', rgb(0xC08A3E)),
        ('w', WHITE),
        ('g', rgb(0x3FA65A)),
    ],
    at: (-2, -7),
};

//! Clothes of the staff. Hats: the anchor is the middle of the forehead, the eyes are
//! two rows below it. In every piece `b` and `d` are the colours of the project.

use guild_core::event::Role;
use guild_core::stage::Figure;
use guild_gfx::Color;
use guild_gfx::canvas::rgb;
use guild_kit::creature::{Art, Outfit};
use guild_kit::palette::figure_color;

const INK: Color = rgb(0x2A2038);

pub fn outfit(figure: Figure) -> Outfit {
    let (hat, hides_curl, chest, back) = match figure {
        Figure::Lead => (CROWN, true, SUIT, None),
        Figure::Worker(role) => match role {
            Role::Scout => (SAFARI, true, BINOCULARS, Some(ROLL)),
            Role::Reader => (GLASSES, false, SCARF, Some(PAPERS)),
            Role::Advisor => (MORTARBOARD, true, BEARD, None),
            Role::Reviewer => (VISOR, false, WAISTCOAT, None),
            Role::Fixer => (HELMET, true, TOOLS, None),
            Role::Maker => (HEADPHONES, false, HOODIE, Some(HOOD)),
            Role::Planner => (BERET, true, NOTES, None),
            Role::Other => (CAP, true, BADGE, None),
        },
    };
    Outfit {
        skin: figure_color(figure),
        hat: Some(hat),
        hides_curl,
        chest: Some(chest),
        back,
    }
}

/// A paper crown from the last office party, and a suit with a tie.
const CROWN: Art = Art {
    rows: &[
        ".o....o....o.",
        "oyo..oyo..oyo",
        "oyyooyyyooyyo",
        "olyyyyyyyyyso",
        "olybyyrryybso",
        "olyyyyyyyysso",
        ".ooooooooooo.",
    ],
    colors: &[
        ('o', rgb(0x6A3A28)),
        ('y', rgb(0xF6C343)),
        ('l', rgb(0xFFE58A)),
        ('s', rgb(0xCF8F30)),
        ('r', rgb(0xE5484D)),
    ],
    at: (-7, -7),
};
const SUIT: Art = Art {
    rows: &[
        "nn....bb..nn",
        "nnn.wbbbwnnn",
        ".nnnwwbdwnn.",
        "..nnnwbdnn..",
    ],
    colors: &[('n', rgb(0x3E4470)), ('w', rgb(0xFFFDF5))],
    at: (-6, 1),
};

const SAFARI: Art = Art {
    rows: &[
        "....oooooo.....",
        "...oklkkkso....",
        "..oklkkkkkso...",
        "..obbbbbbddo...",
        "ookkkkkkkkssoo.",
        "olkkkkkkkkksss.",
        ".oooooooooooooo",
    ],
    colors: &[
        ('o', rgb(0x4E3A2C)),
        ('k', rgb(0xD8BC86)),
        ('l', rgb(0xF2DDAE)),
        ('s', rgb(0xAE8E5C)),
    ],
    at: (-7, -5),
};
const BINOCULARS: Art = Art {
    rows: &[
        "n..........",
        ".n.oo.oo...",
        "..ogkogko..",
        "..okkokko..",
        "...oo.oo...",
    ],
    colors: &[
        ('n', rgb(0x6A4A34)),
        ('o', INK),
        ('k', rgb(0x55507A)),
        ('g', rgb(0x9FE0F0)),
    ],
    at: (-6, 0),
};
const ROLL: Art = Art {
    rows: &[".ooo.", "obbdo", "obddo", "obbdo", "obddo", ".ooo."],
    colors: &[('o', rgb(0x4E3A2C))],
    at: (-11, -4),
};

/// Big round glasses, they move with the head.
const GLASSES: Art = Art {
    rows: &[
        "....ooo.ooo.",
        "oooo...o...o",
        "...o...o...o",
        "...o...o...o",
        "...o...o...o",
        "....ooo.ooo.",
    ],
    colors: &[('o', rgb(0xF0C25A))],
    at: (-6, 1),
};
const SCARF: Art = Art {
    rows: &[
        ".bbbbbbbbdd.",
        "..bbbbbddd..",
        "..bbd.......",
        "..bdd.......",
    ],
    colors: &[],
    at: (-6, 2),
};
const PAPERS: Art = Art {
    rows: &[
        ".ooooooo", "owwwwwwo", "ossssswo", "owwwwwwo", "orrrrrro", "owwwwwwo", "ossssswo",
        "obbbbbbo", "owwwwwwo", "ossssswo", ".ooooooo",
    ],
    colors: &[
        ('o', rgb(0x4A3A50)),
        ('w', rgb(0xFBF1DC)),
        ('s', rgb(0xD3C2B0)),
        ('r', rgb(0xC97A4A)),
    ],
    at: (-13, -8),
};

const MORTARBOARD: Art = Art {
    rows: &[
        ".......oo.......",
        "....oonnnnoo....",
        ".oonnlnnnnnnnoo.",
        "onnlnnnnnnnnnnno",
        "bboonnnnnnnnoo..",
        "bd.onnnnnnnno...",
        "bd..oooooooo....",
        "bd...ggg.ggg....",
        "b...g...g...g...",
        "....g...g...g...",
        "....g...g...g...",
        "....g...g...g...",
        ".....ggg.ggg....",
    ],
    colors: &[
        ('o', rgb(0x1E1830)),
        ('n', rgb(0x453A66)),
        ('l', rgb(0x6E609A)),
        ('g', rgb(0xE8C060)),
    ],
    at: (-7, -6),
};
const BEARD: Art = Art {
    rows: &[
        "...www.www..",
        "wwwwwwwwwwww",
        ".wwsswwwsww.",
        ".bbdwwwwbbd.",
        ".bdbbdbbbdd.",
        ".bd.wsw..bd.",
    ],
    colors: &[('w', rgb(0xEDE9F2)), ('s', rgb(0xC0B8D0))],
    at: (-6, 0),
};

/// A green eyeshade and a red pen behind the ear: sharp enough for any mistake.
const VISOR: Art = Art {
    rows: &[
        "..obbbbbbbbbbboo...",
        "..obddddddogggggoo.",
        "eeeee.....olggggggo",
        "wrrrre.....oooooooo",
        "eeeee..............",
    ],
    colors: &[
        ('o', rgb(0x1E4436)),
        ('g', rgb(0x46A874)),
        ('l', rgb(0x9CE8B0)),
        ('r', rgb(0xFF5A52)),
        ('w', rgb(0xFFE9D8)),
        ('e', rgb(0x7A1C34)),
    ],
    at: (-9, -2),
};
const WAISTCOAT: Art = Art {
    rows: &[
        "nn........nn",
        "nnw....wwnnn",
        ".nnwwrwwnnn.",
        "..nnnwnnnn..",
    ],
    colors: &[
        ('n', rgb(0x4A3A5E)),
        ('w', rgb(0xFFFDF5)),
        ('r', rgb(0xE5383D)),
    ],
    at: (-6, 1),
};

const HELMET: Art = Art {
    rows: &[
        ".....oooo.....",
        "...oowbbsoo...",
        "..olwwbbssso..",
        ".olwwwbbwssso.",
        ".owwwwbbwwsso.",
        "oowwwwwwwwwsooo",
        "olwwwwwwwwssssso",
        ".oooooooooooooo",
    ],
    colors: &[
        ('o', rgb(0x4A3A40)),
        ('w', rgb(0xF6F0E4)),
        ('l', rgb(0xFFFDF5)),
        ('s', rgb(0xC6BCC8)),
    ],
    at: (-7, -6),
};
const TOOLS: Art = Art {
    rows: &[
        "nnnnnnyynnnn",
        ".kkok..kko..",
        ".kkok..kgo..",
        "..oo....g...",
    ],
    colors: &[
        ('n', rgb(0x7A4630)),
        ('y', rgb(0xF6D860)),
        ('k', rgb(0xA8683E)),
        ('o', rgb(0x4A2A24)),
        ('g', rgb(0xC8CCE0)),
    ],
    at: (-6, 2),
};

const HEADPHONES: Art = Art {
    rows: &[
        "....oooooo....",
        "..oonnnnnnoo..",
        ".onnooooooono.",
        ".ono......ono.",
        "onno.......oo.",
        "obbbo.........",
        "obbbdo........",
        "obbbdo........",
        "obbddo........",
        ".oooo.........",
    ],
    colors: &[('o', INK), ('n', rgb(0x6A628E))],
    at: (-9, -4),
};
const HOODIE: Art = Art {
    rows: &[
        "nn........nn",
        "nnnn....nnnn",
        ".nnnnwnwnnn.",
        "..nnnwnwnn..",
    ],
    colors: &[('n', rgb(0x4C4F86)), ('w', rgb(0xF4EEDF))],
    at: (-6, 1),
};
const HOOD: Art = Art {
    rows: &[
        ".ooo..", "onnno.", "onnnno", "onnnno", "omnnno", ".omnno", "..ooo.",
    ],
    colors: &[
        ('o', rgb(0x262348)),
        ('n', rgb(0x4C4F86)),
        ('m', rgb(0x3A3C6C)),
    ],
    at: (-9, -3),
};

const BERET: Art = Art {
    rows: &[
        "......oo.......",
        "...oooprooo....",
        ".oolpppppprooo.",
        "olpppppppppprro",
        "oppppppppppprro",
        ".oopppppprrroo.",
        "...bbbbbbbbd...",
    ],
    colors: &[
        ('o', rgb(0x4A1C34)),
        ('p', rgb(0xB23A5A)),
        ('l', rgb(0xE8809A)),
        ('r', rgb(0x862A48)),
    ],
    at: (-9, -5),
};
const NOTES: Art = Art {
    rows: &[
        "yyy.........",
        "ysy.....ccc.",
        "yyyppp..csc.",
        "...psp..ccc.",
        "...ppp......",
    ],
    colors: &[
        ('y', rgb(0xFFE070)),
        ('p', rgb(0xF58FB0)),
        ('c', rgb(0x8FDCF4)),
        ('s', rgb(0x6A4A5A)),
    ],
    at: (-6, 0),
};

const CAP: Art = Art {
    rows: &[
        "....ooooo.....",
        "..oobbbbbdo...",
        ".obbbwwwbbdo..",
        ".obbbwwwbbdo..",
        ".obbbbbbbbddooo",
        ".obbbbbbbbbddddo",
        "..oooooooooooo.",
    ],
    colors: &[('o', rgb(0x3A3048)), ('w', rgb(0xFFFDF5))],
    at: (-7, -5),
};
/// A visitor's pass on a string.
const BADGE: Art = Art {
    rows: &[
        "b........b",
        ".b......b.",
        ".oooooo...",
        ".owwrwo...",
        ".owssso...",
        ".oooooo...",
    ],
    colors: &[
        ('o', rgb(0x3A3048)),
        ('w', rgb(0xFFFDF5)),
        ('r', rgb(0xE5484D)),
        ('s', rgb(0x8C87A0)),
    ],
    at: (-6, 0),
};

//! The classes of the guild. Art is drawn for a creature that looks to the right; its
//! body is 14 wide, the eyes are rows 4-7 and columns 5-11. A hat moves together with
//! the eyes, so beards and glasses belong to it.

use guild_core::event::Role;
use guild_core::stage::Figure;
use guild_gfx::canvas::{Color, rgb};
use guild_kit::creature::{Art, Outfit};
use guild_kit::palette::figure_color;

const INK: Color = rgb(0x2B1D36);

const CROWN: Art = Art {
    rows: &[
        ".o....oo....o.",
        "oYo..oWYo..oYo",
        "oYYooYYYYooYGo",
        "oYYYYYWYYYYYGo",
        "oYYrYYbbYYrYGo",
        "oYYYYYbbYYYYGo",
        "oGGGGGGGGGGGGo",
        ".oooooooooooo.",
    ],
    colors: &[
        ('o', rgb(0x5A3218)),
        ('Y', rgb(0xF6C544)),
        ('W', rgb(0xFFF2B0)),
        ('G', rgb(0xC8862C)),
        ('r', rgb(0xE5486A)),
    ],
    at: (-7, -7),
};
const CAPE: Art = Art {
    rows: &[
        ".....oooo",
        "...oobbbb",
        "..obbbbbb",
        "..obbdbbb",
        ".obbbdbbb",
        ".obbbdbbb",
        ".obbdbbbb",
        "obbbdbbbb",
        "obbbdbbbb",
        "oyyyyyyyy",
        ".oooooooo",
    ],
    colors: &[('o', INK), ('y', rgb(0xE8B040))],
    at: (-12, -5),
};
const FUR: Art = Art {
    rows: &["wwkwwwwwkwws", "swwwwyywwwss", ".sskssssks.."],
    colors: &[
        ('w', rgb(0xFFFDF5)),
        ('s', rgb(0xC9BEDA)),
        ('k', rgb(0x3A2E50)),
        ('y', rgb(0xF6C544)),
    ],
    at: (-6, 1),
};

const HOOD: Art = Art {
    rows: &[
        "..ooo...........",
        ".oLggoo.........",
        ".oLLgggoooo.....",
        "..oLLLggggggo...",
        "..oLLgggggggdo..",
        ".oLLggggggggddo.",
        ".oLgggggggggggdo",
        "oLggddddddddddgo",
        "oLgd..........do",
        "oLgd..........do",
        "oLgd..........do",
        "oLgd...........o",
        "oggd............",
        ".ogd............",
        ".oggd...........",
        "..ooo...........",
    ],
    colors: &[
        ('o', rgb(0x143028)),
        ('g', rgb(0x2C7048)),
        ('L', rgb(0x489A58)),
        ('d', rgb(0x1D4C3A)),
    ],
    at: (-8, -7),
};
const SCARF: Art = Art {
    rows: &["bbbbbbbbbbbd", "dbbbbyybbbdd", "...dbbd....."],
    colors: &[('y', rgb(0xF6C544))],
    at: (-6, 1),
};
const BOW: Art = Art {
    rows: &[
        "...oo.", "..ons.", ".on.s.", ".on.s.", "on..s.", "on..s.", "on..s.", "on..s.", "on..s.",
        "on..s.", "on..s.", ".on.s.", ".on.s.", "..ons.", "...oo.",
    ],
    colors: &[
        ('o', rgb(0x4A2A20)),
        ('n', rgb(0xC98A4A)),
        ('s', rgb(0xEDE3CC)),
    ],
    at: (-13, -11),
};

const GLASSES: Art = Art {
    rows: &[
        "ohHHHHhhhhhhhhoo",
        "ohHhhhggghggghho",
        "ohhh.g...g...gho",
        "ohhh.g...g...go.",
        ".oho.g...g...g..",
        "..o..g...g...g..",
        "......ggg.ggg...",
    ],
    colors: &[
        ('o', rgb(0x3A2030)),
        ('h', rgb(0x7E4B36)),
        ('H', rgb(0xAD7048)),
        ('g', rgb(0xC98A3A)),
    ],
    at: (-8, 0),
};
const ROBE: Art = Art {
    rows: &[
        "onnn.........nno",
        "oNnnnnnnnnnnnnmo",
        ".oNnnnnbbnnnnmo.",
        ".onnnnybbynnmmo.",
        "..oooooddoooooo.",
    ],
    colors: &[
        ('o', rgb(0x3A2030)),
        ('n', rgb(0x9A6844)),
        ('N', rgb(0xC48F5E)),
        ('m', rgb(0x6E4638)),
        ('y', rgb(0xF2E2BC)),
    ],
    at: (-8, 0),
};
const SCROLL_CASE: Art = Art {
    rows: &[
        "oooo....", "obbPo...", "obdPPo..", ".oPPPpo.", "..oPPpno", "..oPPpno", "...oPPpo",
        "...oPPpo", "....obbo", "....obdo", ".....oo.",
    ],
    colors: &[
        ('o', rgb(0x4A2A20)),
        ('P', rgb(0xE6C88C)),
        ('p', rgb(0xB98F58)),
        ('n', rgb(0x8A5A38)),
    ],
    at: (-13, -7),
};

const WIZARD: Art = Art {
    rows: &[
        "....ooo............",
        "...oLLVooo.........",
        "...ooooLVVo........",
        ".......oLVVo.......",
        ".......oLVVVo......",
        "......oLVsVVo......",
        "......oLVVVVVo.....",
        ".....oLLVVVVDo.....",
        ".....oLVVVVsVDo....",
        "....oLLsVVVVVDo....",
        "....oLLVVVVVVVDo...",
        "...obbbbbbbbbbbbo..",
        "...oddddddddddddo..",
        ".ooLLVVVVVVVVVVVDoo",
        "oLLLVVVVVVVVVVVVDDo",
        ".ooooooooooooooooo.",
        "...oww.............",
        "...oww.............",
        "...oww.............",
        "...oww.............",
        "...owww.........wo.",
        "...owwwwwwwwwwwwso.",
        "...owwwwww...wwwso.",
        "....owwwwwwwwwwso..",
        "....oswwwwwwwwsso..",
        ".....oswwwwwwsso...",
        "......osswwwso.....",
        "........ooooo......",
    ],
    colors: &[
        ('o', rgb(0x221C48)),
        ('V', rgb(0x3E4AA6)),
        ('L', rgb(0x6C80DC)),
        ('D', rgb(0x2C3278)),
        ('s', rgb(0xC4BCDC)),
        ('w', rgb(0xFFFDF5)),
    ],
    at: (-10, -15),
};

const HELM: Art = Art {
    rows: &[
        "....ooooooo.....",
        "..oobbbbbbboo...",
        ".obbbbbbbbbbdo..",
        ".obbddddddddddo.",
        ".oooHHsssssoooo.",
        "..oHHsssssssSo..",
        ".oHHssssssssSSo.",
        ".oHssssyyssssSo.",
        "oHssssyyyyssssSo",
        "osSSSSSyySSSSSSo",
        "osSo..........So",
        "osSo..........So",
        "osSo..........So",
        "osSo..........oo",
        "osSSo...........",
        ".ooo............",
    ],
    colors: &[
        ('o', rgb(0x2E2C4C)),
        ('H', rgb(0xF0F3FC)),
        ('s', rgb(0xB4BAD4)),
        ('S', rgb(0x7D83A8)),
        ('y', rgb(0xF6C544)),
    ],
    at: (-8, -8),
};
const SHIELD: Art = Art {
    rows: &[
        "ooooooooo",
        "oYYYYYYyo",
        "oYbbwbbyo",
        "oYbwwwbyo",
        "oYbbwbdyo",
        "oYbbwddyo",
        ".oYbbdyo.",
        "..oyyyo..",
        "...ooo...",
    ],
    colors: &[
        ('o', rgb(0x2E2C4C)),
        ('Y', rgb(0xFBDD84)),
        ('y', rgb(0xC8862C)),
        ('w', rgb(0xFFFDF5)),
    ],
    at: (-11, -3),
};

const HORNS: Art = Art {
    rows: &[
        "..o..................o..",
        ".oho................oho.",
        ".ohho..............ohho.",
        ".ohhho..oooooooo..ohhHo.",
        "..ohhhooLLiiiiiioohHHo..",
        "...ohhoLLiiiiiiiiohHo...",
        "....ooLLiiiiiiiiiioo....",
        "....oLiiiiiiiiiiiiIo....",
        "....oyyYyyYyyYyyYyyo....",
        "....oIIIIIIIIIIIIIIo....",
        "....off.................",
        "....off.................",
        "....offf................",
        "....offff........ffo....",
        "....offFFFfffffffffo....",
        "....offFFfff...ffffo....",
        "....offFFffffffffggo....",
        ".....offFfffffffggo.....",
        "......offffbbffggo......",
        ".......ogffddfggo.......",
        "........oooooooo........",
    ],
    colors: &[
        ('o', rgb(0x33203A)),
        ('h', rgb(0xF2E8D0)),
        ('H', rgb(0xBFB09C)),
        ('i', rgb(0x74789C)),
        ('L', rgb(0xB0B6D4)),
        ('I', rgb(0x4C4C6C)),
        ('y', rgb(0xC8862C)),
        ('Y', rgb(0xFBDD84)),
        ('f', rgb(0xB24A2C)),
        ('F', rgb(0xDD7840)),
        ('g', rgb(0x7E3030)),
    ],
    at: (-12, -8),
};

const GOGGLES: Art = Art {
    rows: &[
        ".......obbyyybyyybo..",
        "..oo..obbbycyyycybbo.",
        ".obbo.odddyyydyyyddo.",
        "obbbbo.oooo...o...o..",
        "obdoobo..............",
        ".oo.obo..............",
        ".....o...............",
    ],
    colors: &[
        ('o', rgb(0x2B2340)),
        ('y', rgb(0xE8B040)),
        ('c', rgb(0xBFF4FF)),
    ],
    at: (-13, -1),
};
const APRON: Art = Art {
    rows: &[
        "oaa........aao",
        "oaAAAAAAAAAaeo",
        ".oAaaakkkaaeo.",
        ".oaaaakykaaeo.",
        ".oeeeeeeeeeeo.",
    ],
    colors: &[
        ('o', rgb(0x3E2230)),
        ('a', rgb(0x9C5E3A)),
        ('A', rgb(0xCB8850)),
        ('e', rgb(0x6E3E32)),
        ('k', rgb(0x5A3430)),
        ('y', rgb(0xDDE1F0)),
    ],
    at: (-7, 0),
};

const FEATHER_HAT: Art = Art {
    rows: &[
        "..ooo.................",
        ".obbbo................",
        "obbbbbo...............",
        "obbdbbbo..............",
        ".oobdbbboooooo........",
        "...obbdbboLPPPoo......",
        "....obbdbbLPPPPPo.....",
        ".....oobdbLPPPPPpo....",
        "......oyyyyyyyyypo....",
        "..ooooLLPPPPPPPPppooo.",
        ".oLLLLLPPPPPPPPPPPpppo",
        "..oopppppppppppppooo..",
    ],
    colors: &[
        ('o', rgb(0x2C1638)),
        ('P', rgb(0x8A3F7C)),
        ('L', rgb(0xC06AA6)),
        ('p', rgb(0x5C2A5C)),
        ('y', rgb(0xF6C544)),
    ],
    at: (-13, -11),
};
const LUTE: Art = Art {
    rows: &[
        "oo.......",
        "ono......",
        ".ono.....",
        "..ono....",
        "..onoo...",
        ".ooWWWoo.",
        "oWWwwwwwo",
        "oWwwkkwwo",
        "oWwwkkwwo",
        "owwwwwwwo",
        ".owwwwwo.",
        "..ooooo..",
    ],
    colors: &[
        ('o', rgb(0x4A2420)),
        ('n', rgb(0x8A5436)),
        ('W', rgb(0xF0B060)),
        ('w', rgb(0xCF8040)),
        ('k', rgb(0x5A2C28)),
    ],
    at: (-14, -7),
};

const COWL: Art = Art {
    rows: &[
        "....oooooooo....",
        "..ooHHHhhhhhoo..",
        ".oHHHhhhhhhhhho.",
        ".oHHhhhhhhhhhDo.",
        "oHHhhhhhhhhhhhDo",
        "oHhhhDDDDDDDDhDo",
        "oHhD.........DDo",
        "oHhD..........Do",
        "oHhD..........Do",
        "oHhD..........Do",
        "oHhD..........Do",
        "ohhhD........Dho",
        ".ohhhD......Dho.",
        ".obbbbbbbbbbbbo.",
        ".obdbbbbbbbbddo.",
        "..oobbooooooo...",
        "...obdo.........",
        "....oo..........",
    ],
    colors: &[
        ('o', rgb(0x35222E)),
        ('h', rgb(0xA0744C)),
        ('H', rgb(0xCB9D68)),
        ('D', rgb(0x6C4A3C)),
    ],
    at: (-8, -5),
};
const PACK: Art = Art {
    rows: &[
        ".oooooo.", "oRRRRRRo", "oRryrryo", "oooooooo", "oLlllllo", "oLlyylll", "oLllllll",
        "olllllll", "oddddddd", ".ooooooo",
    ],
    colors: &[
        ('o', rgb(0x35222E)),
        ('R', rgb(0xC9BE9A)),
        ('r', rgb(0x9C8C74)),
        ('y', rgb(0xE8B040)),
        ('L', rgb(0x9A6A48)),
        ('l', rgb(0x7A4C38)),
    ],
    at: (-13, -6),
};

pub fn outfit(figure: Figure) -> Outfit {
    let (hat, hides_curl, chest, back) = match figure {
        Figure::Lead => (CROWN, true, Some(FUR), Some(CAPE)),
        Figure::Worker(role) => match role {
            Role::Scout => (HOOD, true, Some(SCARF), Some(BOW)),
            Role::Reader => (GLASSES, false, Some(ROBE), Some(SCROLL_CASE)),
            Role::Advisor => (WIZARD, true, None, None),
            Role::Reviewer => (HELM, true, Some(SHIELD), None),
            Role::Fixer => (HORNS, true, None, None),
            Role::Maker => (GOGGLES, false, Some(APRON), None),
            Role::Planner => (FEATHER_HAT, true, None, Some(LUTE)),
            Role::Other => (COWL, true, None, Some(PACK)),
        },
    };
    // A captain is a little darker than its fur collar and the whites of its eyes.
    let skin = match figure {
        Figure::Lead => rgb(0xF0C79C),
        Figure::Worker(_) => figure_color(figure),
    };
    Outfit {
        skin,
        hat: Some(hat),
        hides_curl,
        chest,
        back,
    }
}

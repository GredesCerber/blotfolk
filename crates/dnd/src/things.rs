//! Things in hands. The anchor is the middle of the hand, which covers two pixels
//! around it.

use guild_core::event::{Action, Role};
use guild_core::stage::Figure;
use guild_gfx::canvas::{Color, rgb};
use guild_kit::creature::Art;

const BROWN: Color = rgb(0x45261F);
const DARK: Color = rgb(0x2B2742);

const SCROLL: Art = Art {
    rows: &[
        "ooooooooo",
        "oWWWWWWpo",
        "oopppppoo",
        ".oPkkkPo.",
        ".oPPPPPo.",
        ".oPkkPPo.",
        "ooPPPPPoo",
        "oWWWWWWpo",
        "ooooooooo",
    ],
    colors: &[
        ('o', BROWN),
        ('W', rgb(0xFFF6DA)),
        ('P', rgb(0xF0DDB0)),
        ('p', rgb(0xC8A874)),
        ('k', rgb(0x9A7050)),
    ],
    at: (-1, -7),
};
const BOOK: Art = Art {
    rows: &[
        ".oooo.oooo.",
        "oWWWWoWWWWo",
        "oWkkWoWkkWo",
        "oWWWWoWWWWo",
        "oWkkWoWkkWo",
        "oWWWWoWWWWo",
        "obbbbobbbdo",
        ".oooooooooo",
    ],
    colors: &[('o', BROWN), ('W', rgb(0xFFF6DA)), ('k', rgb(0xB79A78))],
    at: (-1, -6),
};
const LANTERN: Art = Art {
    rows: &[
        "..ooo..", ".oYYYo.", "oyWWWyo", "oyWWfyo", "oyWffyo", "oYYYYyo", ".ooooo.",
    ],
    colors: &[
        ('o', BROWN),
        ('Y', rgb(0xF6C544)),
        ('y', rgb(0xC8862C)),
        ('W', rgb(0xFFF6C0)),
        ('f', rgb(0xFFC043)),
    ],
    at: (-3, 1),
};
const LENS: Art = Art {
    rows: &[
        "...oooo.",
        "..oYYYyo",
        ".oYcwccyo",
        ".oYwcccyo",
        ".oYccccyo",
        "..oyyyyo",
        ".onooo..",
        "ono.....",
        "oo......",
    ],
    colors: &[
        ('o', BROWN),
        ('Y', rgb(0xFBDD84)),
        ('y', rgb(0xC8862C)),
        ('c', rgb(0xA8DCF4)),
        ('w', rgb(0xFFFFFF)),
        ('n', rgb(0x9C5E3A)),
    ],
    at: (-1, -8),
};
const ORB: Art = Art {
    rows: &[
        "...ccc...",
        "..cwCCc..",
        ".cwwCCBc.",
        ".cwCCBBc.",
        ".cCCBBBc.",
        "..cBBBc..",
        "...ccc...",
    ],
    colors: &[
        ('c', rgb(0x246C9C)),
        ('w', rgb(0xE8FDFF)),
        ('C', rgb(0x8AEBF6)),
        ('B', rgb(0x47B4DC)),
    ],
    at: (-4, -10),
};
const QUILL: Art = Art {
    rows: &[
        "........oo",
        "......oowo",
        "....oowwwo",
        "...owwwnwo",
        "..owwwnwo.",
        "..owwnwwo.",
        ".oownwoo..",
        ".ownoo....",
        ".ono......",
        "oko.......",
        "ok........",
    ],
    colors: &[
        ('o', rgb(0x5C4258)),
        ('w', rgb(0xFFF4DA)),
        ('n', rgb(0xC98F62)),
        ('k', rgb(0x2B1D36)),
    ],
    at: (-1, -9),
};
const HAMMER: Art = Art {
    rows: &[
        "ooooooooo",
        "oSSsssddo",
        "oSsssdddo",
        "ossddddo.",
        "oooonooo.",
        "...oNo...",
        "...ono...",
        "...oNo...",
        "...ono...",
        "...ono...",
        "....o....",
    ],
    colors: &[
        ('o', DARK),
        ('S', rgb(0xE4E8F6)),
        ('s', rgb(0xA3A9C8)),
        ('d', rgb(0x6E7398)),
        ('n', rgb(0x9C5E3A)),
        ('N', rgb(0xCB8850)),
    ],
    at: (-4, -8),
};
const PENNANT: Art = Art {
    rows: &[
        ".oo........",
        "oYYo.......",
        "oNnoooo....",
        "oNnbbbbooo.",
        "oNnbbbbbbbo",
        "oNnbbYYbbo.",
        "oNnbbYYbo..",
        "oNndbbbbbo.",
        "oNnddddddbo",
        "oNnooooooo.",
        "oNno.......",
        "oNno.......",
        "oNno.......",
        "oNno.......",
        "oNno.......",
        ".oo........",
    ],
    colors: &[
        ('o', BROWN),
        ('Y', rgb(0xFBDD84)),
        ('N', rgb(0xCB8850)),
        ('n', rgb(0x8A5436)),
    ],
    at: (-2, -12),
};
const STAFF: Art = Art {
    rows: &[
        "..ooo..", ".oCwCo.", "oNCCBNo", "oNoBoNo", ".oNoNo.", "..oNo..", "..ono..", "..oNo..",
        "..ono..", "..oNo..", "..ono..", "..oNo..", "..ono..", "..oNo..", "..ono..", "..oNo..",
        "..ono..", "...o...",
    ],
    colors: &[
        ('o', BROWN),
        ('N', rgb(0xCB8850)),
        ('n', rgb(0x9C5E3A)),
        ('C', rgb(0x8AEBF6)),
        ('B', rgb(0x47B4DC)),
        ('w', rgb(0xFFFFFF)),
    ],
    at: (-3, -11),
};

pub const SWORD: Art = Art {
    rows: &[
        "...........oo",
        "..........oWo",
        ".........oWso",
        "........oWso.",
        ".......oWso..",
        "......oWso...",
        ".oo..oWso....",
        ".oYooWso.....",
        "..oYWso......",
        "..ooYo.......",
        ".onooYo......",
        "onno.oo......",
        ".oo..........",
    ],
    colors: &[
        ('o', DARK),
        ('W', rgb(0xFFFFFF)),
        ('s', rgb(0xA9B2D8)),
        ('Y', rgb(0xF6C544)),
        ('n', rgb(0xB0483C)),
    ],
    at: (-2, -10),
};
pub const MUG: Art = Art {
    rows: &[
        ".oooooo..",
        "owwWwwwo.",
        "oWwwwwwoo",
        "oNnwnwnoo",
        "oNnnnnnoo",
        "oyyyyyyo.",
        "oNnnnnno.",
        ".oooooo..",
    ],
    colors: &[
        ('o', BROWN),
        ('w', rgb(0xFFF3D0)),
        ('W', rgb(0xFFFFFF)),
        ('N', rgb(0xDDA05C)),
        ('n', rgb(0xAD6E3C)),
        ('y', rgb(0xA3A9C8)),
    ],
    at: (-1, -5),
};
pub const TREASURE: Art = Art {
    rows: &[
        ".oooooooooo.",
        "oNNNNNNNNNno",
        "oNnnnnnnnnno",
        "oYYYYYYYYYyo",
        "oNnnnbbnnnno",
        "oNnnbbbbnnno",
        "onnnnddnnnno",
        "oYYYYYYYYyyo",
        ".oooooooooo.",
    ],
    colors: &[
        ('o', BROWN),
        ('N', rgb(0xD69A5A)),
        ('n', rgb(0xA8683C)),
        ('Y', rgb(0xFBDD84)),
        ('y', rgb(0xC8862C)),
    ],
    at: (-3, -6),
};

pub fn held(figure: Figure, action: Action) -> Option<Art> {
    let role = match figure {
        Figure::Lead => None,
        Figure::Worker(role) => Some(role),
    };
    match action {
        Action::Thinking if role == Some(Role::Advisor) => Some(STAFF),
        Action::Thinking | Action::Waiting | Action::Reporting => None,
        Action::Reading if matches!(role, Some(Role::Reader | Role::Advisor | Role::Reviewer)) => {
            Some(BOOK)
        }
        Action::Reading => Some(SCROLL),
        Action::Searching
            if matches!(role, Some(Role::Reader | Role::Reviewer | Role::Advisor)) =>
        {
            Some(LENS)
        }
        Action::Searching => Some(LANTERN),
        Action::Browsing => Some(ORB),
        Action::Writing => Some(QUILL),
        Action::Running => Some(HAMMER),
        Action::Delegating => Some(PENNANT),
    }
}

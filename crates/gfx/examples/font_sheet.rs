//! Draws the font for looking at: every glyph in a grid, and text at reading size.
//!
//! `cargo run -p guild-gfx --example font_sheet -- <folder>`

use std::path::Path;
use std::process::ExitCode;

use guild_gfx::canvas::{Canvas, Color, rgb};
use guild_gfx::export::save_png;
use guild_gfx::font::{LINE, glyph, width};

const GROUPS: [&str; 12] = [
    "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ",
    "абвгдеёжзийклмнопрстуфхцчшщъыьэюя",
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    "abcdefghijklmnopqrstuvwxyz",
    "0123456789",
    "ӘәҒғҚқҢңӨөҰұҮүҺһІіЄєЇїҐґЎў",
    "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~",
    "«»“”„‘’–—…•·№§©°×÷±−≈≠≤≥€£₽₸",
    "←→↑↓▶◀▲▼⏸⏹↻⏱✓✗⚠★☆♥●○◆∞",
    "àáâäãåąæçćčèéêëěęğìíîïıłñńòóôöõøœřśšşß",
    "ùúûüýÿźžÄÅÇÉÑÖÜ",
    "漢",
];

const SAMPLES: [&str; 17] = [
    "Съешь ещё этих мягких французских булок, да выпей чаю",
    "The quick brown fox jumps over the lazy dog, 0O 1lI 5S 8B",
    "Сәлем! Жұмыс аяқталды, өңдеу үшін һәм ғылым. Әә Ққ Ңң",
    "",
    "Работают 5  Готово 12  Ошибки 1  ⏱ 1:24:07  Токены 1,2M",
    "Проверить миграцию базы",
    "general-purpose · opus · 3 мин 12 с",
    "Reviewer finished · 14 tools",
    "▶ Смотреть  ⏸ Пауза  ⏹ Стоп  ↻ Ещё раз  ← назад  вперёд →",
    "✓ Готово  ✗ Ошибка  ⚠ Ждёт ответа  ★★★☆☆  ♥ 7  ● в работе",
    "«Гильдия» — 3 задачи; “Office” – 24 °C, 50 % ± 2, №7, ×3",
    "Чтение файла, поиск, запуск команды, ожидание, объявление",
    "инпк нинк шщц зэ3 оО0 ъьыб дл жхк гт  uv rn m vw cl d fi tt",
    "ШИЩЦ ЗЭ3 ОО0 ЪЬЫБ ДЛ ЖХК ГТП  ЗАДАЧИ ГИЛЬДИИ  THE GUILD",
    "Уровень 4 (опыт 1 280 / 2 000) [Enter] {x: 1} a_b C:\\dir #42",
    "Kick off: fix `parse()` & run tests? Yes! $5 + 10% = max",
    "Ширина ограничена: этот текст кончается многоточи…",
];

const NIGHT: (Color, Color) = (rgb(0x1E1A26), rgb(0xF0E6D2));
const PAPER: (Color, Color) = (rgb(0xF4E8CE), rgb(0x3C2822));

fn main() -> ExitCode {
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("usage: font_sheet <folder for the pictures>");
        return ExitCode::FAILURE;
    };
    let folder = Path::new(&folder);
    let pictures = [
        ("glyphs.png", glyph_grid(NIGHT).scaled(4)),
        ("sample-dark-3x.png", sample(NIGHT).scaled(3)),
        ("sample-light-3x.png", sample(PAPER).scaled(3)),
        ("sample-dark-2x.png", sample(NIGHT).scaled(2)),
        ("sample-light-2x.png", sample(PAPER).scaled(2)),
    ];
    for (name, picture) in &pictures {
        if let Err(e) = save_png(picture, &folder.join(name)) {
            eprintln!("{name}: {e}");
            return ExitCode::FAILURE;
        }
        println!("{name}: {}x{}", picture.width(), picture.height());
    }
    ExitCode::SUCCESS
}

/// Every glyph in a cell of its own: the cell shows the width and the line height.
fn glyph_grid((paper, ink): (Color, Color)) -> Canvas {
    const PER_ROW: usize = 26;
    let (cell_w, cell_h) = (13, LINE + 3);
    let rows: Vec<Vec<char>> = GROUPS
        .iter()
        .flat_map(|g| {
            let chars: Vec<char> = g.chars().collect();
            chars
                .chunks(PER_ROW)
                .map(<[char]>::to_vec)
                .collect::<Vec<_>>()
        })
        .collect();
    let mut sheet = Canvas::new(PER_ROW as i32 * cell_w + 5, rows.len() as i32 * cell_h + 5);
    sheet.clear(paper);
    for (row, chars) in rows.iter().enumerate() {
        for (col, &ch) in chars.iter().enumerate() {
            let (x, y) = (4 + col as i32 * cell_w, 4 + row as i32 * cell_h);
            sheet.rect(x, y, i32::from(glyph(ch).w), LINE, rgb(0x2C2738));
            sheet.text(x, y, ch.encode_utf8(&mut [0; 4]), ink);
        }
    }
    sheet
}

/// A title at 2x and lines of text as they appear in the app.
fn sample((paper, ink): (Color, Color)) -> Canvas {
    let title = "Гильдия агентов · Agent Guild";
    let widest = SAMPLES.iter().map(|s| width(s)).max().unwrap_or_default();
    let mut page = Canvas::new(
        widest.max(2 * width(title)) + 16,
        SAMPLES.len() as i32 * (LINE + 2) + 40,
    );
    page.clear(paper);
    page.text_scaled(8, 6, title, ink, 2);
    for (i, line) in SAMPLES.iter().enumerate() {
        page.text(8, 34 + i as i32 * (LINE + 2), line, ink);
    }
    page
}

//! The sheet with the last message of an agent or a chat, its links and files.

use guild_claude::Who;
use guild_gfx::canvas::Rect;
use guild_gfx::font;

use super::{Command, READING_WIDTH, Ui, chat_title};
use crate::app::{App, Reading};
use crate::report::{Link, Tone};
use crate::text::labels;

const LINE: i32 = 11;

pub fn draw(ui: &mut Ui, app: &App, sheet: &Reading, scene: Rect) {
    let w = READING_WIDTH + 26;
    let r = Rect::new(scene.x + (scene.w - w) / 2, scene.y + 6, w, scene.h - 12);
    ui.sheet(r);
    let label = labels(app.lang);
    let ink = ui.ink;
    let (title, second) = match sheet.who {
        Who::Agent(id) => match app.guild.agents.get(&id) {
            Some(a) => (
                a.intro.task.to_string(),
                app.theme().words(app.lang).role(a.intro.role).to_string(),
            ),
            None => Default::default(),
        },
        Who::Chat(id) => match app.guild.chats.get(&id) {
            Some(c) => (chat_title(c, app.lang), c.project.to_string()),
            None => Default::default(),
        },
    };
    ui.c.text(r.x + 10, r.y + 7, &font::fit(&title, r.w - 40), ink.text);
    ui.c.text(r.x + 10, r.y + 19, &font::fit(&second, r.w - 40), ink.dim);
    let close = Rect::new(r.right() - 21, r.y + 5, 16, 14);
    ui.button(close, "✗", false, Command::Close);

    let mut top = r.y + 34;
    let Some(report) = &sheet.report else {
        ui.c.text(r.x + 10, top, label.fetching, ink.dim);
        return;
    };
    // Links and files as buttons, in as many rows as they need.
    let mut x = r.x + 9;
    let mut pointed = None;
    for (n, link) in report.links.iter().enumerate() {
        let text = font::fit(link.label(), 170);
        let bw = font::width(&text) + 12;
        if x + bw > r.right() - 9 {
            x = r.x + 9;
            top += 18;
        }
        let area = Rect::new(x, top, bw, 15);
        ui.button(area, &text, false, Command::Link(n));
        if ui.hot(area) {
            pointed = Some(link);
        }
        x += bw + 4;
    }
    if !report.links.is_empty() {
        top += 21;
    }
    ui.c.hline(r.x + 9, top - 2, r.w - 18, ink.border);

    let page = Rect::new(r.x + 10, top + 2, READING_WIDTH + 6, r.bottom() - top - 8);
    let height = LINE * sheet.lines.len() as i32;
    let scroll = sheet.scroll.min((height - page.h).max(0));
    ui.reading_scroll = scroll;
    ui.c.within(page, |c| {
        let first = (scroll / LINE).max(0);
        let rows = page.h / LINE + 2;
        let seen = sheet.lines.iter().enumerate();
        for (n, (tone, text)) in seen.skip(first as usize).take(rows as usize) {
            let y = LINE * n as i32 - scroll;
            let color = match tone {
                Tone::Heading => ink.accent,
                Tone::Code => ink.dim,
                Tone::Plain => ink.text,
            };
            c.text(0, y, text, color);
        }
    });
    if let Some(link) = pointed {
        // Where the click really goes, in full.
        let target = match link {
            Link::Web { url, .. } => url.clone(),
            Link::File { path, .. } => path.display().to_string(),
        };
        let line = Rect::new(r.x + 2, r.bottom() - 16, r.w - 4, 14);
        ui.c.fill(line, ink.border);
        ui.c.text(
            line.x + 6,
            line.y + 1,
            &font::fit(&target, line.w - 12),
            ink.accent,
        );
    }
    if height > page.h {
        let track = Rect::new(r.right() - 9, page.y, 3, page.h);
        let len = (page.h * page.h / height).max(12);
        let y = track.y + scroll * (track.h - len) / (height - page.h).max(1);
        ui.c.fill(track, ink.border);
        ui.c.rect(track.x, y, 3, len, ink.shine);
    }
}

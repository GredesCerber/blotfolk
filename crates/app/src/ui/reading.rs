//! The sheet with the last message of an agent or a chat, its links and files.

use guild_claude::Who;
use guild_core::event::{ChatState, Outcome};
use guild_gfx::canvas::Rect;
use guild_gfx::font;

use super::card::{open_label, reason};
use super::history::mark;
use super::{Command, READING_WIDTH, Ui, chat_title};
use crate::app::{App, Reading};
use crate::report::{Link, Report, Tone};
use crate::text::labels;

const LINE: i32 = 11;

/// Heading, links and the button below; the text gets the rest.
const FRAME: i32 = 82;

pub fn draw(ui: &mut Ui, app: &App, sheet: &Reading, scene: Rect) {
    let label = labels(app.lang);
    let ink = ui.ink;
    let w = READING_WIDTH + 26;
    // As high as the text needs.
    let links = sheet.report.as_ref().map_or(0, |r| r.links.len()) as i32;
    let need = FRAME + LINE * sheet.lines.len() as i32 + 21 * links.min(1) + 18 * (links / 4);
    let h = need.clamp(130, scene.h - 12);
    let r = Rect::new(
        scene.x + (scene.w - w) / 2,
        scene.y + (scene.h - h) / 2,
        w,
        h,
    );
    ui.sheet(r);
    let mut chat = None;
    let mut bad: Option<Outcome> = None;
    let (title, second) = match sheet.who {
        Who::Agent(id) => match app.guild.agents.get(&id) {
            Some(a) => {
                chat = app.guild.chats.get(&a.intro.chat);
                bad = a.outcome().filter(|o| !o.is_good());
                let role = app.theme().words(app.lang).role(a.intro.role);
                let project = app.guild.project_of(a.intro.chat);
                let second = match bad {
                    // The reason needs the room.
                    Some(_) => role.to_string(),
                    None => format!("{role}, {project}"),
                };
                (a.intro.task.to_string(), second)
            }
            None => Default::default(),
        },
        Who::Chat(id) => match app.guild.chats.get(&id) {
            Some(c) => {
                chat = Some(c);
                (chat_title(c, app.lang), c.project.to_string())
            }
            None => Default::default(),
        },
    };
    ui.c.text(r.x + 10, r.y + 7, &font::fit(&title, r.w - 40), ink.text);
    let end =
        ui.c.text(r.x + 10, r.y + 19, &font::fit(&second, 200), ink.dim);
    if let Some(outcome) = bad {
        // The text below is only as far as it got.
        let text = format!("{} {}", mark(bad).0, reason(label, outcome));
        let text = font::fit(&text, r.right() - 10 - end - 8);
        ui.c.text(end + 8, r.y + 19, &text, ink.bad);
    }
    let close = Rect::new(r.right() - 21, r.y + 5, 16, 14);
    ui.button(close, "✗", false, Command::Close);
    if let Some(chat) = chat {
        let b = Rect::new(r.x + 10, r.bottom() - 24, r.w - 20, 17);
        match open_label(label, chat) {
            Some(text) => ui.button(b, text, true, Command::OpenChat(chat.id)),
            None if chat.state != ChatState::Closed => {
                ui.c.text(b.x, b.y + 4, label.tip_foreign, ink.dim);
            }
            None => {}
        }
    }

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

    let page = Rect::new(r.x + 10, top + 2, READING_WIDTH + 6, r.bottom() - top - 32);
    let height = LINE * sheet.lines.len() as i32;
    let scroll = sheet.scroll.min((height - page.h).max(0));
    ui.scroll.reading = scroll;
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
            // An address in the text leads there like its button above.
            let is_link = links_in(report, text).is_some();
            c.text(0, y, text, if is_link { ink.accent } else { color });
        }
    });
    for (n, (_, text)) in sheet.lines.iter().enumerate() {
        let line = Rect::new(page.x, page.y + LINE * n as i32 - scroll, page.w, LINE);
        if let Some(link) = links_in(report, text)
            && line.y >= page.y
            && line.bottom() <= page.bottom()
        {
            ui.hit(line, Command::Link(link));
            if ui.hot(line) {
                pointed = report.links.get(link);
            }
        }
    }
    if let Some(link) = pointed {
        // Where the click really goes, in full.
        let target = match link {
            Link::Web { url, .. } => url.clone(),
            Link::File { path, .. } => path.display().to_string(),
        };
        let line = Rect::new(r.x + 2, r.bottom() - 40, r.w - 4, 14);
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

/// The link whose address stands in this line.
fn links_in(report: &Report, text: &str) -> Option<usize> {
    let length = |link: &Link| match link {
        Link::Web { url, .. } if text.contains(url.as_str()) => Some(url.len()),
        _ => None,
    };
    // `.../pull/2` is a part of `.../pull/27`: the longest one is meant.
    let here = report.links.iter().enumerate();
    let here = here.filter_map(|(n, link)| Some((length(link)?, n)));
    here.max().map(|(_, n)| n)
}

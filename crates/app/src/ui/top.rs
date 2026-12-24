//! Top bar: the world switch, counters, buttons.

use guild_core::event::Outcome;
use guild_core::model::{Counters, Guild};
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::Lang;

use super::{Command, Ui};
use crate::app::{App, Mode, Only};
use crate::args::Panel;
use crate::text::{labels, short, span};

/// Projects named under the tokens.
const MOST_SPENDERS: usize = 4;

pub fn draw(ui: &mut Ui, app: &App, r: Rect) {
    ui.panel(r);
    let words = app.theme().words(app.lang);
    let label = labels(app.lang);
    let y = r.y + 4;

    let mut x = r.x + 5;
    for (i, theme) in app.themes().iter().enumerate() {
        let name = theme.words(app.lang).world;
        let w = font::width(name) + 14;
        let area = Rect::new(x, y, w, 16);
        ui.button(area, name, i == app.world, Command::World(i));
        ui.tip(area, || vec![label.tip_world.to_string()]);
        x += w + 2;
    }

    // Buttons on the right.
    let mut right = r.right() - 5 - 16;
    ui.button(
        Rect::new(right, y, 16, 16),
        "?",
        app.panel == Panel::Help,
        Command::Help,
    );
    right -= 3;
    let lang = match app.lang {
        Lang::Ru => "RU",
        Lang::En => "EN",
    };
    right -= 22;
    ui.button(Rect::new(right, y, 22, 16), lang, false, Command::Language);
    let w = font::width(label.history) + 14;
    right -= w + 3;
    ui.button(
        Rect::new(right, y, w, 16),
        label.history,
        app.panel == Panel::History,
        Command::History,
    );
    let board = match app.lang {
        Lang::Ru => "Доска",
        Lang::En => "Board",
    };
    let w = font::width(board) + 12;
    right -= w + 3;
    let area = Rect::new(right, y, w, 16);
    ui.button(area, board, app.panel == Panel::Board, Command::Board);
    right -= 6;

    let (guild, _) = app.view();
    let counters = if app.replay.is_some() {
        guild.counters(&Default::default(), 0, app.view_now())
    } else {
        guild.counters(&app.filter, app.since(), app.now)
    };
    let (badge, color, note) = if app.replay.is_some() {
        (label.replay, ui.ink.accent, label.replay_note)
    } else if app.mode == Mode::Demo {
        (label.demo, ui.ink.warn, label.tip_demo)
    } else {
        (label.live, ui.ink.good, label.tip_live)
    };
    let w = font::width(badge) + 9;
    right -= w;
    ui.c.rect(right, y + 6, 4, 4, color);
    ui.c.text(right + 7, y + 2, badge, ui.ink.dim);
    ui.tip(Rect::new(right - 2, y, w + 2, 16), || {
        vec![note.to_string()]
    });
    right -= 6;

    let list = numbers(&counters, app.lang);
    let names = [
        words.working,
        words.finished,
        words.losses,
        words.time,
        words.tokens,
    ];
    let colors = [
        ui.ink.warn,
        ui.ink.good,
        if counters.failed > 0 {
            ui.ink.bad
        } else {
            ui.ink.dim
        },
        ui.ink.text,
        ui.ink.text,
    ];
    // All five with even gaps between the switch and the buttons.
    let widths: Vec<i32> = names
        .iter()
        .zip(&list)
        .map(|(name, value)| font::width(name) + 5 + font::width(value))
        .collect();
    let free = right - x - widths.iter().sum::<i32>();
    let gap = (free / 6).clamp(4, 22);
    let mut pen = x + gap.max((free - 4 * gap) / 2);
    for (n, ((name, value), (color, w))) in names
        .iter()
        .zip(&list)
        .zip(colors.iter().zip(&widths))
        .enumerate()
    {
        if pen + w > right {
            break;
        }
        let area = Rect::new(pen - 3, y, w + 6, 16);
        if app.replay.is_none() {
            // Every number leads to the runs behind it.
            let only = [
                Only::Working,
                Only::Done,
                Only::Failed,
                Only::Longest,
                Only::Costly,
            ][n];
            if ui.hot(area) {
                ui.c.soft_rect(area, ui.ink.raised);
            }
            ui.hit(area, Command::Show(only));
            // The list that a click has opened begins right below.
            if app.panel != Panel::History {
                ui.tip(area, || meaning(app, n, &counters));
            }
        }
        let end = ui.c.text(pen, y + 2, name, ui.ink.dim);
        ui.c.text(end + 4, y + 2, value, *color);
        pen += w + gap;
    }
}

fn numbers(c: &Counters, lang: Lang) -> [String; 5] {
    [
        c.working.to_string(),
        c.done.to_string(),
        c.failed.to_string(),
        span(c.time, lang),
        short(c.tokens.headline(), lang),
    ]
}

/// What a number means, in a few lines.
fn meaning(app: &App, n: usize, c: &Counters) -> Vec<String> {
    let label = labels(app.lang);
    let mut out = match n {
        0 => {
            let busy = app.busy_chats();
            vec![
                label.tip_working.to_string(),
                format!("{}: {busy}", label.tip_busy_chats),
            ]
        }
        1 => vec![label.tip_done.to_string()],
        2 => {
            let mut out = vec![label.tip_failed.to_string()];
            let ends = endings(app, &app.guild);
            let ends: Vec<String> = ends
                .iter()
                .map(|(word, count)| format!("{word}: {count}"))
                .collect();
            if !ends.is_empty() {
                out.push(ends.join(", "));
            }
            out
        }
        3 => vec![label.tip_time.to_string()],
        _ => {
            let mut out = vec![label.tip_tokens.to_string()];
            out.extend(spenders(app, &app.guild));
            let cached = short(c.tokens.cache_read, app.lang);
            out.push(format!("{}: {cached}", label.tip_cached));
            out
        }
    };
    out.push(label.tip_click.to_string());
    out
}

/// How many runs ended badly, by the way they ended.
fn endings(app: &App, guild: &Guild) -> Vec<(&'static str, usize)> {
    let label = labels(app.lang);
    let runs: Vec<Outcome> = guild
        .visible(&app.filter, app.since())
        .filter_map(|a| a.outcome())
        .collect();
    let bad = [
        Outcome::Failed,
        Outcome::Limit,
        Outcome::Stopped,
        Outcome::Vanished,
    ];
    bad.iter()
        .zip(&label.outcomes[1..])
        .map(|(end, word)| (*word, runs.iter().filter(|o| *o == end).count()))
        .filter(|(_, count)| *count > 0)
        .collect()
}

/// The projects that took the most tokens.
fn spenders(app: &App, guild: &Guild) -> Vec<String> {
    let mut sums: Vec<(std::sync::Arc<str>, u64)> = Vec::new();
    for a in guild.visible(&app.filter, app.since()) {
        let project = guild.project_of(a.intro.chat);
        let tokens = a.tokens.headline();
        match sums.iter_mut().find(|(name, _)| *name == project) {
            Some((_, sum)) => *sum += tokens,
            None => sums.push((project, tokens)),
        }
    }
    sums.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let most = sums.iter().take(MOST_SPENDERS);
    most.map(|(name, sum)| format!("{name}: {}", short(*sum, app.lang)))
        .collect()
}

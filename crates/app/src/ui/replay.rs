//! Bottom strip while a finished run is shown again.

use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::palette::role_color;

use super::{Command, Ui};
use crate::app::App;
use crate::text::clock;

pub fn draw(ui: &mut Ui, app: &App, r: Rect) {
    ui.panel(r);
    let Some(replay) = &app.replay else { return };
    let y = r.y + 10;
    let stopped = replay.paused || replay.is_at_end();
    let mut x = r.x + 6;
    let mut button = |ui: &mut Ui, w: i32, text: &str, command| {
        ui.button(Rect::new(x, y, w, 16), text, false, command);
        x += w + 3;
    };
    button(ui, 20, if stopped { "▶" } else { "⏸" }, Command::Pause);
    button(ui, 20, "↻", Command::Restart);
    button(ui, 34, &format!("×{}", replay.speed), Command::Speed);

    let close = Rect::new(r.right() - 26, y, 20, 16);
    ui.button(close, "✗", false, Command::StopReplay);

    let end = clock(replay.to - replay.from);
    let now = clock(replay.clock as i64 - replay.from);
    let times = format!("{now} / {end}");
    let tw = font::width(&times);
    ui.c.text(close.x - tw - 8, y + 3, &times, ui.ink.dim);

    let bar = Rect::new(x + 6, r.y + 20, close.x - tw - 16 - x - 6, 6);
    let agent = replay.guild.agents.get(&replay.agent);
    let color = agent.map_or(ui.ink.accent, |a| role_color(a.intro.role));
    if let Some(a) = agent {
        let title = font::fit(&a.intro.task, bar.w);
        ui.c.text(bar.x, r.y + 6, &title, ui.ink.text);
    }
    ui.bar(bar, replay.progress(), color);
    let knob = bar.x + (bar.w as f32 * replay.progress()) as i32;
    ui.c.rect(knob - 1, bar.y - 2, 3, 10, ui.ink.text);
    ui.hit(Rect::new(bar.x, bar.y - 4, bar.w, 14), Command::Seek(bar));
}

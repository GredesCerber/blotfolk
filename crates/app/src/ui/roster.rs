//! Bottom strip: the roles with their level and experience.

use guild_core::event::Role;
use guild_core::stage::Figure;
use guild_gfx::canvas::Rect;
use guild_gfx::font;
use guild_kit::creature::portrait;
use guild_kit::palette::{banner_color, role_color};

use super::Ui;
use crate::app::App;
use crate::text::labels;

pub fn draw(ui: &mut Ui, app: &App, r: Rect) {
    ui.panel(r);
    let world = app.theme();
    let words = world.words(app.lang);
    let label = labels(app.lang);
    let n = Role::ALL.len() as i32;
    let cell = (r.w - 8) / n;
    for role in Role::ALL {
        let i = role.index() as i32;
        let x = r.x + 3 + i * cell;
        let skill = app.guild.skill(role);
        let working = app
            .guild
            .visible(&app.filter, app.now)
            .filter(|a| a.is_working() && a.intro.role == role)
            .count();
        let box_ = Rect::new(x + 1, r.y + 6, 24, 24);
        ui.c.soft_rect(box_, ui.ink.border);
        ui.c.soft_rect(
            box_.inset(1),
            if working > 0 {
                ui.ink.active
            } else {
                ui.ink.raised
            },
        );
        let figure = Figure::Worker(role);
        portrait(
            ui.c,
            &world.outfit(figure),
            box_.x + 2,
            box_.y + 3,
            banner_color(0),
        );
        if working > 0 {
            let text = working.to_string();
            let w = font::width(&text) + 4;
            let badge = Rect::new(box_.x - 1, box_.bottom() - 9, w, 10);
            ui.c.soft_rect(badge, ui.ink.accent);
            ui.c.text(badge.x + 2, badge.y, &text, ui.ink.border);
        }
        let tx = box_.right() + 3;
        let tw = cell - 29;
        let name = font::fit(words.role(role), tw);
        ui.c.text(tx, r.y + 5, &name, ui.ink.text);
        let level = format!("{} {}", words.level, skill.level);
        ui.c.text(tx, r.y + 15, &font::fit(&level, tw), ui.ink.dim);
        let bar = Rect::new(tx, r.y + 27, tw.min(60), 4);
        let part = skill.step as f32 / skill.step_len.max(1) as f32;
        ui.bar(bar, part, role_color(role));
        ui.tip(Rect::new(x, r.y + 3, cell, r.h - 4), || {
            let left = skill.step_len - skill.step;
            vec![
                format!("{}: {}", words.role(role), label.roles_do[role.index()]),
                format!("{}: {}", label.tip_done_role, skill.runs),
                format!(
                    "{} {}: {} {left}",
                    words.level,
                    skill.level + 1,
                    label.tip_next
                ),
            ]
        });
    }
}

//! Plays today's finished runs of this computer to their end without a window and prints
//! numbers only: `replay_check [how many]`.

use agent_guild::app::{App, Mode};
use agent_guild::feed;
use guild_core::event::EventKind;
use guild_core::model::Filter;
use guild_kit::Lang;

fn main() {
    let most = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(20);
    let Some(home) = guild_claude::default_home() else {
        println!("no transcripts");
        return;
    };
    let now = feed::now();
    let mut app = App::new(Mode::Live, 0, Lang::En, now, feed::local_offset());
    let mut reader = guild_claude::Reader::new(home, app.since());
    loop {
        app.begin(&reader.poll(now, 64 << 20));
        if reader.backlog() == 0 {
            break;
        }
    }
    let ended: Vec<_> = app
        .guild
        .visible(&Filter::All, app.since())
        .filter(|a| !a.is_working())
        .map(|a| (a.id, a.tokens, a.outcome()))
        .collect();
    println!("{} runs today", ended.len());
    let (mut good, mut bad) = (0, 0);
    for (id, tokens, outcome) in ended.into_iter().take(most) {
        let events = reader.replay(id).unwrap_or_default();
        let checks = events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Checked { .. }))
            .count();
        app.loading = Some(id);
        app.play(id, events);
        let Some(length) = app.replay.as_ref().map(|r| (r.to - r.from) / 1000) else {
            println!("no replay");
            bad += 1;
            continue;
        };
        let mut seconds = 0.0;
        while app.replay.as_ref().is_some_and(|r| !r.is_over()) && seconds < 600.0 {
            app.update(now, 0.1, &[]);
            seconds += 0.1;
        }
        let same = app.replay.as_ref().is_some_and(|r| {
            r.is_over()
                && r.guild
                    .agents
                    .get(&id)
                    .is_some_and(|a| a.tokens == tokens && a.outcome() == outcome)
        });
        println!("{length} s shown in {seconds:.0} s, {checks} checks, same end: {same}");
        if same {
            good += 1;
        } else {
            bad += 1;
        }
    }
    println!("good {good}, bad {bad}");
}

//! Looks for the last message of every agent of the last hours and prints numbers only:
//! `said [hours]`.

use guild_claude::{Reader, Who};
use guild_core::event::EventKind;

fn main() {
    let hours = std::env::args()
        .nth(1)
        .and_then(|h| h.parse().ok())
        .unwrap_or(12);
    let Some(home) = guild_claude::default_home() else {
        return;
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let now = now.map_or(0, |d| d.as_millis() as i64);
    let mut reader = Reader::new(home, now - hours * 3_600_000);
    let (mut agents, mut chats) = (Vec::new(), Vec::new());
    loop {
        for event in reader.poll(now, 64 << 20) {
            match event.kind {
                EventKind::Ended { agent, .. } if !agents.contains(&agent) => agents.push(agent),
                EventKind::Chat { chat, .. } if !chats.contains(&chat) => chats.push(chat),
                _ => {}
            }
        }
        if reader.backlog() == 0 {
            break;
        }
    }
    let began = std::time::Instant::now();
    let count = |list: Vec<Who>| {
        let lengths: Vec<usize> = list
            .iter()
            .filter_map(|w| reader.said(*w))
            .map(|t| t.chars().count())
            .collect();
        let most = lengths.iter().max().copied().unwrap_or(0);
        format!(
            "{} of {} have a last message, the longest {most} letters",
            lengths.len(),
            list.len()
        )
    };
    println!(
        "agents: {}",
        count(agents.into_iter().map(Who::Agent).collect())
    );
    println!(
        "chats: {}",
        count(chats.into_iter().map(Who::Chat).collect())
    );
    println!("{:?}", began.elapsed());
}

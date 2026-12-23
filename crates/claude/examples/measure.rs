//! Reads the transcripts of this computer and prints only counts and times.
//!
//! `cargo run --release -p guild-claude --example measure [hours] [seconds to watch]`

use std::collections::BTreeMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use guild_claude::Reader;
use guild_core::event::{Event, EventKind, Millis};
use guild_core::model::{Filter, Guild};

const BUDGET: u64 = 8 * 1024 * 1024;

fn now() -> Millis {
    let passed = SystemTime::now().duration_since(UNIX_EPOCH);
    passed.map_or(0, |d| d.as_millis() as Millis)
}

fn kind(event: &Event) -> &'static str {
    match event.kind {
        EventKind::Chat { .. } => "chat",
        EventKind::ChatState { .. } => "chat state",
        EventKind::ChatDid { .. } => "chat did",
        EventKind::ChatAt { .. } => "chat at",
        EventKind::Started { .. } => "started",
        EventKind::Did { .. } => "did",
        EventKind::Used { .. } => "used",
        EventKind::Checked { .. } => "checked",
        EventKind::Ended { .. } => "ended",
        EventKind::Veteran { .. } => "veteran",
    }
}

fn main() {
    let mut args = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse::<i64>().ok());
    let hours = args.next().unwrap_or(24);
    let watch = args.next().unwrap_or(5);
    let Some(home) = guild_claude::default_home() else {
        println!("no home folder");
        return;
    };
    let since = now() - hours * 3_600_000;
    let mut reader = Reader::new(home.clone(), since);
    let mut guild = Guild::new();
    let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
    let mut feed = |events: &[Event], guild: &mut Guild| {
        for event in events {
            *counts.entry(kind(event)).or_default() += 1;
            guild.apply(event);
        }
    };

    let begin = Instant::now();
    let events = reader.poll(now(), 0);
    println!("scan without reading: {:?}", begin.elapsed());
    println!("to read: {:.1} MB", reader.backlog() as f64 / 1e6);
    feed(&events, &mut guild);

    let begin = Instant::now();
    let (mut rounds, mut slowest) = (0, Duration::ZERO);
    while rounds < 2 || (reader.backlog() > 0 && rounds < 2000) {
        let round = Instant::now();
        let events = reader.poll(now(), BUDGET);
        slowest = slowest.max(round.elapsed());
        feed(&events, &mut guild);
        rounds += 1;
    }
    println!(
        "read in {:?}, {rounds} rounds, slowest {slowest:?}",
        begin.elapsed()
    );

    let mut idle = Vec::new();
    for _ in 0..watch * 5 {
        std::thread::sleep(Duration::from_millis(200));
        let round = Instant::now();
        let events = reader.poll(now(), BUDGET);
        idle.push((round.elapsed(), events.len()));
        feed(&events, &mut guild);
    }
    idle.sort();
    let at = |part: usize| idle.get((idle.len().saturating_sub(1)) * part / 100);
    println!("poll while watching, time and events: best {:?}", at(0));
    println!("median {:?}, 90% {:?}, worst {:?}", at(50), at(90), at(100));

    println!("events: {counts:?}");
    let c = guild.counters(&Filter::All, since, now());
    println!(
        "agents {}: working {}, done {}, other {}, tokens {}",
        guild.agents.len(),
        c.working,
        c.done,
        c.failed,
        c.tokens.headline()
    );
    let mut ends: BTreeMap<String, u32> = BTreeMap::new();
    let (mut passed, mut failed) = (0, 0);
    for agent in guild.agents.values() {
        *ends.entry(format!("{:?}", agent.outcome())).or_default() += 1;
        passed += agent.checks_passed;
        failed += agent.checks_failed;
    }
    println!("ends: {ends:?}");
    println!("checks: {passed} passed, {failed} failed");
    let mut states: BTreeMap<String, u32> = BTreeMap::new();
    for chat in guild.chats.values() {
        *states.entry(format!("{:?}", chat.state)).or_default() += 1;
    }
    println!("chats: {states:?}");
    let unknown = guild.chats.values().filter(|c| &*c.project == "?").count();
    let untitled = guild.chats.values().filter(|c| c.title.is_empty()).count();
    println!("chats without project {unknown}, without title {untitled}");

    // Followed live or read at once: the picture must be the same.
    let mut fresh = Reader::new(home, since);
    let mut again = Guild::new();
    for round in 0..2000 {
        fresh
            .poll(now(), BUDGET)
            .iter()
            .for_each(|e| again.apply(e));
        if round > 1 && fresh.backlog() == 0 {
            break;
        }
    }
    let (mut same, mut other) = (0, Vec::new());
    for (id, a) in &guild.agents {
        match again.agents.get(id) {
            Some(b)
                if a.ended == b.ended
                    && a.tokens == b.tokens
                    && a.counts == b.counts
                    && a.started == b.started =>
            {
                same += 1;
            }
            Some(b) => other.push((a.outcome(), b.outcome(), a.tokens == b.tokens)),
            None => other.push((a.outcome(), None, false)),
        }
    }
    println!("read again: {same} agents are the same, others {other:?}");

    let longest = guild
        .agents
        .values()
        .max_by_key(|a| a.counts.iter().sum::<u32>());
    if let Some(agent) = longest {
        let begin = Instant::now();
        let events = reader.replay(agent.id).map_or(0, |e| e.len());
        println!(
            "replay of the longest run: {events} events, {:?}",
            begin.elapsed()
        );
    }
}

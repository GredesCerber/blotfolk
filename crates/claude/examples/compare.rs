//! Compares the reader with an independent count of the same transcripts, run by run.
//! Prints numbers and agent ids only.
//!
//! ```text
//! node scripts/count.mjs --json runs.json
//! cargo run --release -p guild-claude --example compare -- runs.json
//! ```

use std::collections::BTreeMap;
use std::process::ExitCode;

use guild_claude::Reader;
use guild_core::event::{AgentId, Millis, Outcome};
use guild_core::model::{Filter, Guild};
use serde_json::Value;

const BUDGET: u64 = 8 * 1024 * 1024;

fn main() -> ExitCode {
    let file = std::env::args().nth(1).unwrap_or_default();
    let count: Value = match std::fs::read(&file).map(|b| serde_json::from_slice(&b)) {
        Ok(Ok(count)) => count,
        _ => {
            eprintln!("the file of count.mjs is needed");
            return ExitCode::FAILURE;
        }
    };
    let time = |v: &Value| -> Millis {
        let text = v.as_str().unwrap_or_default();
        text.parse::<jiff::Timestamp>()
            .map_or(0, |t| t.as_millisecond())
    };
    let (since, until) = (time(&count["from"]), time(&count["until"]));
    let Some(home) = guild_claude::default_home() else {
        return ExitCode::FAILURE;
    };
    let mut reader = Reader::new(home, since);
    let mut guild = Guild::new();
    let now = || jiff::Timestamp::now().as_millisecond();
    for round in 0..2000 {
        reader
            .poll(now(), BUDGET)
            .iter()
            .for_each(|e| guild.apply(e));
        if round > 1 && reader.backlog() == 0 {
            break;
        }
    }

    let empty = Vec::new();
    let theirs = count["runs"].as_array().unwrap_or(&empty);
    let mut seen = BTreeMap::new();
    let (mut same, mut younger, mut problems) = (0, 0, Vec::new());
    for run in theirs {
        let id = run["id"].as_str().unwrap_or_default();
        let number = |name: &str| run[name].as_u64().unwrap_or(0);
        let tokens = number("input") + number("output") + number("cacheCreation");
        let outcome = run["outcome"].as_str().unwrap_or_default();
        seen.insert(AgentId::of(id), id);
        let Some(a) = guild.agents.get(&AgentId::of(id)) else {
            problems.push(format!("{id}: {outcome}, not known to the reader"));
            continue;
        };
        let ours = match a.outcome() {
            None => "working",
            Some(Outcome::Done) => "done",
            Some(Outcome::Failed) => "failed",
            Some(Outcome::Limit) => "limit",
            Some(Outcome::Stopped) => "stopped",
            Some(Outcome::Vanished) => "vanished",
        };
        // Whoever worked at that moment has gone on since.
        if outcome == "working" || a.seen > until {
            younger += 1;
            continue;
        }
        let equal = [
            ("outcome", ours == outcome),
            ("tokens", a.tokens.headline() == tokens),
            ("cache", a.tokens.cache_read == number("cacheRead")),
            ("start", a.started == time(&run["first"])),
            (
                "end",
                a.ended
                    .is_some_and(|(at, _)| (at - time(&run["last"])).abs() <= 1000),
            ),
        ];
        let wrong: Vec<&str> = equal
            .iter()
            .filter(|(_, ok)| !ok)
            .map(|(n, _)| *n)
            .collect();
        if wrong.is_empty() {
            same += 1;
        } else {
            let end = a.ended.map_or(0, |(at, _)| at - time(&run["last"]));
            problems.push(format!(
                "{id} ({}): {} differ; {ours}/{outcome}, tokens {}/{tokens}, start {:+} s, end {:+} s",
                a.intro.type_name,
                wrong.join(", "),
                a.tokens.headline(),
                (a.started - time(&run["first"])) / 1000,
                end / 1000,
            ));
        }
    }
    let extra = guild.visible(&Filter::All, since);
    let extra: Vec<_> = extra
        .filter(|a| a.started < until && !seen.contains_key(&a.id))
        .collect();
    println!(
        "{} runs in the count: {same} the same, {younger} went on since, {} differ",
        theirs.len(),
        problems.len()
    );
    for problem in problems.iter().take(20) {
        println!("  {problem}");
    }
    println!("known only to the reader: {}", extra.len());
    for a in &extra {
        let end = a.ended.map(|(at, o)| (o, (at - since) / 1000));
        println!("  {} {end:?}", a.intro.type_name);
    }
    let c = guild.counters(&Filter::All, since, now());
    println!(
        "the reader now: working {}, done {}, lost {}, {} h, tokens {}",
        c.working,
        c.done,
        c.failed,
        c.time / 3_600_000,
        c.tokens.headline()
    );
    ExitCode::SUCCESS
}

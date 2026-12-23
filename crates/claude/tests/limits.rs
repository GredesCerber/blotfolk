//! What the reader must not do: read too much, be slow, repeat itself, leak text.

mod common;

use std::io::Write;
use std::time::{Duration, Instant};

use common::*;
use serde_json::json;

#[test]
fn the_budget_is_respected() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let filler = json!({"type": "tool_result", "content": "x".repeat(2000)});
    let live = home.agent(CHAT, "a1");
    let done = home.agent(CHAT2, "a2");
    for a in [&live, &done] {
        a.scout(T0, json!({})).prompt(T0);
        let row = json!({"type": "user", "timestamp": stamp(T0 + SEC),
            "message": {"content": [filler]}});
        let many = format!("{row}\n").repeat(1000);
        a.raw(T0 + SEC, many.as_bytes());
        a.request(T0 + 2 * SEC);
    }
    let budget = 500_000;
    let mut reader = home.reader();
    let nothing = reader.poll(T0 + 3 * SEC, 0);
    assert!(story(&nothing, live.agent_id()).is_empty());
    let mut left = reader.backlog();
    assert!(left > 4_000_000, "everything is still to be read: {left}");
    let (mut rounds, mut live_first) = (0, None);
    while reader.backlog() > 0 {
        let events = reader.poll(T0 + 3 * SEC, budget);
        rounds += 1;
        if live_first.is_none() && !story(&events, done.agent_id()).is_empty() {
            live_first = Some(reader.backlog() < 2_200_000);
        }
        assert!(reader.backlog() < left, "progress");
        assert!(left - reader.backlog() <= budget + 256 * 1024, "too much");
        left = reader.backlog();
        assert!(rounds < 50);
    }
    assert!(rounds >= 6, "{rounds}");
    assert_eq!(live_first, Some(true), "the live agent goes first");
}

#[test]
fn a_huge_file_is_fast() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).prompt(T0);
    {
        let file = std::fs::OpenOptions::new().append(true).open(&a.path);
        let mut file = std::io::BufWriter::new(file.expect("opened"));
        let text = "lorem \\\"ipsum\\\" ".repeat(60_000);
        for i in 0..40 {
            writeln!(
                file,
                r#"{{"type":"api-request-blob","hash":"{i}","message":{{"content":"{text}"}}}}"#
            )
            .expect("written");
        }
    }
    a.request(T0 + SEC).shell(T0 + 2 * SEC, "m1", "ls");
    let size = std::fs::metadata(&a.path).expect("there").len();
    assert!(size > 35_000_000, "{size}");
    let mut reader = home.reader();
    let begin = Instant::now();
    let events = reader.poll(T0 + 3 * SEC, PLENTY);
    let took = begin.elapsed();
    assert_eq!(story(&events, a.agent_id()), ["start", "think", "Bash"]);
    assert_eq!(reader.backlog(), 0);
    // Far more than needed: the machine may be busy with other builds.
    assert!(took < Duration::from_secs(10), "{took:?}");
}

#[test]
fn nothing_new_means_no_events() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).working(T0);
    let b = home.agent(CHAT, "a2");
    b.working(T0)
        .hand_back(T0 + 9 * SEC, "m2")
        .scout(T0 + 9 * SEC + 20, json!({"finished": true}));
    let mut reader = home.reader();
    assert!(!reader.poll(T0 + 10 * SEC, PLENTY).is_empty());
    for i in 1..90 {
        let events = reader.poll(T0 + (10 + i) * SEC, PLENTY);
        assert!(events.is_empty(), "{events:?}");
    }
}

#[test]
fn a_missing_folder_is_not_an_error() {
    let dir = tempfile::tempdir().expect("a temp folder");
    let mut reader = guild_claude::Reader::new(dir.path().join("nothing"), T0);
    for i in 0..5 {
        assert!(reader.poll(T0 + i * SEC, PLENTY).is_empty());
    }
    assert_eq!(reader.backlog(), 0);
}

#[test]
fn no_text_leaves_the_reader() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .working(T0)
        .shell(T0 + 5 * SEC, "m3", &format!("cargo test {SECRET}"))
        .answer(T0 + 6 * SEC, "m3", true, SECRET)
        .tool(
            T0 + 7 * SEC,
            "m4",
            "mcp__kitchen__open_oven",
            json!({"command": SECRET, "url": SECRET}),
        )
        .result(T0 + 8 * SEC, "m4")
        .api_error(T0 + 8 * SEC, "server_error")
        .row(
            T0 + 8 * SEC,
            json!({"type": "assistant", "error": SECRET, "isApiErrorMessage": true,
                "message": {"id": SECRET, "stop_reason": SECRET, "content": SECRET}}),
        )
        .hand_back(T0 + 9 * SEC, "m5");
    home.chat_file(CHAT)
        .prompt(T0)
        .shell(T0 + SEC, "c1", SECRET)
        .line(T0, &json!({"type": "last-prompt", "lastPrompt": SECRET}));
    let mut reader = home.reader();
    let mut events = reader.poll(T0 + 10 * SEC, PLENTY);
    events.extend(reader.poll(T0 + 2 * MIN, PLENTY));
    events.extend(reader.replay(a.agent_id()).expect("a known run"));
    let told = story(&events, a.agent_id());
    assert!(told.contains(&"open_oven".to_owned()));
    assert!(told.contains(&"check failed".to_owned()));
    assert!(chat_story(&events, CHAT).contains(&"did Running".to_owned()));
    let text = format!("{events:?}");
    assert!(text.contains("count the loaves"), "the task is shown");
    assert!(!text.contains(SECRET), "{text}");
}

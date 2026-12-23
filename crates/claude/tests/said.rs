//! Where chats can be reached, and the last message somebody wants to read.

mod common;

use common::*;
use guild_claude::Who;
use guild_core::event::{ChatId, Door, Event, EventKind, Whereabouts};
use serde_json::json;

fn places(events: &[Event]) -> Vec<Whereabouts> {
    let place = |e: &Event| match &e.kind {
        EventKind::ChatAt { chat, place } if *chat == ChatId::of(CHAT) => Some((**place).clone()),
        _ => None,
    };
    events.iter().filter_map(place).collect()
}

#[test]
fn a_chat_tells_where_it_is_open() {
    let home = Home::new();
    let session = |extra: serde_json::Value| {
        let mut all = json!({"pid": 1, "sessionId": CHAT, "cwd": "C:\\code\\bakery",
            "status": "waiting", "waitingFor": "permission prompt", "statusUpdatedAt": T0});
        if let (Some(all), Some(extra)) = (all.as_object_mut(), extra.as_object()) {
            all.extend(extra.clone());
        }
        all
    };
    let host = "local_01234567-89ab-cdef-0123-456789abcdef";
    home.session_json(1, T0, &session(json!({"hostSessionId": host})));
    let mut reader = home.reader();
    let seen = places(&reader.poll(T0 + SEC, PLENTY));
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].door, Door::App(host.into()));
    assert_eq!(seen[0].folder.as_ref(), "C:\\code\\bakery");
    assert_eq!(seen[0].session.as_ref(), CHAT);
    assert!(seen[0].needs_permission);
    assert!(places(&reader.poll(T0 + 2 * SEC, PLENTY)).is_empty());

    home.session_json(1, T0 + 3 * SEC, &session(json!({"kind": "bg"})));
    let seen = places(&reader.poll(T0 + 3 * SEC, PLENTY));
    assert_eq!(seen[0].door, Door::Background("11111111".into()));

    home.session_json(1, T0 + 4 * SEC, &session(json!({"waitingFor": null})));
    let seen = places(&reader.poll(T0 + 4 * SEC, PLENTY));
    assert_eq!(seen[0].door, Door::Terminal);
    assert!(!seen[0].needs_permission);

    home.close_process(1);
    let mut events = reader.poll(T0 + 5 * SEC, PLENTY);
    events.extend(reader.poll(T0 + 15 * SEC, PLENTY));
    let seen = places(&events);
    assert_eq!(seen.last().map(|p| &p.door), Some(&Door::Closed));
    assert_eq!(
        seen.last().map(|p| p.folder.as_ref()),
        Some("C:\\code\\bakery")
    );
}

#[test]
fn the_report_of_an_agent_is_found() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let agent = home.agent(CHAT, "a1");
    agent.scout(T0, json!({"finished": true}));
    agent
        .prompt(T0)
        .reply(
            T0 + SEC,
            "m1",
            "tool_use",
            json!({"type": "text", "text": "Looking."}),
            5,
        )
        .tool(
            T0 + 2 * SEC,
            "t1",
            "SubagentHandback",
            json!({"message": "The oven\nis fine."}),
        )
        .result(T0 + 3 * SEC, "t1");
    let mut reader = home.reader();
    let events = reader.poll(T0 + 4 * SEC, PLENTY);
    let who = Who::Agent(agent.agent_id());
    assert_eq!(reader.said(who).as_deref(), Some("The oven\nis fine."));
    assert!(!format!("{events:?}").contains("oven"), "only when asked");
}

#[test]
fn the_last_reply_of_a_chat_is_joined_from_its_lines() {
    let home = Home::new();
    home.session(1, CHAT, "idle", T0);
    let text = |t: &str| json!({"type": "text", "text": t});
    home.chat_file(CHAT)
        .prompt(T0)
        .reply(T0 + SEC, "m1", "end_turn", text("Old."), 5)
        .prompt(T0 + 2 * SEC)
        .reply(T0 + 3 * SEC, "m2", "end_turn", text("First part."), 5)
        .reply(T0 + 3 * SEC, "m2", "end_turn", text("Second part."), 5);
    let mut reader = home.reader();
    reader.poll(T0 + 4 * SEC, PLENTY);
    let who = Who::Chat(ChatId::of(CHAT));
    assert_eq!(
        reader.said(who).as_deref(),
        Some("First part.\n\nSecond part.")
    );
    assert_eq!(reader.said(Who::Chat(ChatId::of(CHAT2))), None);
}

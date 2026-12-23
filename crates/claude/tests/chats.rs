//! Main chats: projects, titles, states, actions.

mod common;

use common::*;
use guild_core::event::{ChatId, EventKind};
use serde_json::json;

#[test]
fn a_live_chat_and_its_states() {
    let home = Home::new();
    home.session(1, CHAT, "idle", T0);
    let mut reader = home.reader();
    let events = reader.poll(T0 + SEC, PLENTY);
    assert_eq!(
        chat_story(&events, CHAT),
        ["chat bakery/Bread plan", "Idle"]
    );
    assert!(events.iter().all(|e| e.at == T0), "times from the file");

    let chat = home.chat_file(CHAT);
    chat.prompt(T0 + 9 * SEC).request(T0 + 10 * SEC);
    home.session(1, CHAT, "busy", T0 + 10 * SEC);
    let mut events = reader.poll(T0 + 11 * SEC, PLENTY);
    events.extend(reader.poll(T0 + 12 * SEC, PLENTY));
    assert_eq!(chat_story(&events, CHAT), ["Busy", "did Thinking"]);

    chat.shell(T0 + 13 * SEC, "c1", "ls")
        .result(T0 + 14 * SEC, "c1")
        .shell(T0 + 15 * SEC, "c2", "ls");
    let events = reader.poll(T0 + 16 * SEC, PLENTY);
    assert_eq!(chat_story(&events, CHAT), ["did Running"]);
    assert_eq!(events.first().map(|e| e.at), Some(T0 + 15 * SEC));
    assert!(reader.poll(T0 + 17 * SEC, PLENTY).is_empty());

    home.session(1, CHAT, "waiting", T0 + 18 * SEC);
    let events = reader.poll(T0 + 18 * SEC, PLENTY);
    assert_eq!(chat_story(&events, CHAT), ["Asking"]);
    home.session(1, CHAT, "busy", T0 + 20 * SEC);
    let events = reader.poll(T0 + 20 * SEC, PLENTY);
    assert_eq!(chat_story(&events, CHAT), ["Busy", "did Running"]);

    home.close_process(1);
    for i in 0..30 {
        let events = reader.poll(T0 + 30 * SEC + i * 90, PLENTY);
        assert!(events.is_empty(), "the file may be missing for a moment");
    }
    let events = reader.poll(T0 + 33 * SEC, PLENTY);
    assert_eq!(chat_story(&events, CHAT), ["Closed"]);
    assert_eq!(events.first().map(|e| e.at), Some(T0 + 33 * SEC));

    // The person opens it again.
    home.session(7, CHAT, "idle", T0 + 60 * SEC);
    let events = reader.poll(T0 + 61 * SEC, PLENTY);
    assert_eq!(chat_story(&events, CHAT), ["Idle"]);
}

#[test]
fn a_new_name_is_told() {
    let home = Home::new();
    home.session(1, CHAT, "idle", T0);
    let mut reader = home.reader();
    reader.poll(T0 + SEC, PLENTY);
    let mut session = json!({"sessionId": CHAT, "cwd": "/code/bakery", "status": "idle",
        "name": "Cakes", "updatedAt": T0});
    home.session_json(1, T0 + 2 * SEC, &session);
    let events = reader.poll(T0 + 3 * SEC, PLENTY);
    assert_eq!(chat_story(&events, CHAT), ["chat bakery/Cakes"]);

    // Half a file, then odd types: the last good content stands.
    std::fs::write(home.session_path(1), "{\"sessionId\":").expect("written");
    assert!(reader.poll(T0 + 4 * SEC, PLENTY).is_empty());
    session["status"] = json!(["busy"]);
    session["name"] = json!(null);
    home.session_json(1, T0 + 5 * SEC, &session);
    assert!(reader.poll(T0 + 6 * SEC, PLENTY).is_empty());
}

#[test]
fn a_closed_chat_is_described_by_its_transcript() {
    let home = Home::new();
    let mut chat = home.chat_file(CHAT);
    chat.cwd = "C:\\code\\bakery\\.claude\\worktrees\\brave-owl".into();
    chat.prompt(T0)
        .line(T0, &json!({"type": "custom-title", "customTitle": "Bread"}))
        .line(T0, &json!({"type": "ai-title", "aiTitle": "Made up"}));
    let mut a = home.agent(CHAT, "a1");
    a.cwd = "C:\\elsewhere\\mill".into();
    a.scout(T0, json!({"finished": true})).working(T0 - MIN);
    let mut reader = home.reader();
    let mut events = reader.poll(T0 + MIN, PLENTY);
    assert_eq!(chat_story(&events, CHAT), ["chat bakery/Bread", "Closed"]);
    events = reader.poll(T0 + MIN + SEC, PLENTY);
    assert!(events.is_empty());

    // Without a transcript only the agent knows the folder.
    let mut b = home.agent(CHAT2, "b1");
    b.cwd = "/code/mill/.claude/worktrees/calm-fox/src".into();
    b.scout(T0, json!({"finished": true})).working(T0 - MIN);
    let events = home.reader().poll(T0 + MIN, PLENTY);
    assert_eq!(chat_story(&events, CHAT2), ["chat mill/", "Closed"]);
}

#[test]
fn a_chat_is_told_before_its_agents() {
    let home = Home::new();
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).working(T0);
    let events = home.reader().poll(T0 + 4 * SEC, PLENTY);
    let chat = ChatId::of(CHAT);
    let first = |f: &dyn Fn(&EventKind) -> bool| events.iter().position(|e| f(&e.kind));
    let told = first(&|k| matches!(k, EventKind::Chat { chat: c, .. } if *c == chat));
    let started = first(&|k| matches!(k, EventKind::Started { .. }));
    assert!(told.is_some() && told < started);
}

#[test]
fn only_the_end_of_a_long_chat_is_read() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let chat = home.chat_file(CHAT);
    let line = json!({"type": "user", "timestamp": stamp(T0),
        "message": {"content": "x".repeat(1000)}});
    chat.raw(T0, format!("{line}\n").repeat(5000).as_bytes());
    chat.shell(T0 + SEC, "c1", "ls");
    let mut reader = home.reader();
    let mut events = reader.poll(T0 + 2 * SEC, 0);
    assert!(reader.backlog() <= 256 * 1024, "{}", reader.backlog());
    events.extend(reader.poll(T0 + 3 * SEC, PLENTY));
    assert_eq!(
        chat_story(&events, CHAT),
        ["chat bakery/Bread plan", "Busy", "did Running"]
    );
    assert_eq!(reader.backlog(), 0);
}

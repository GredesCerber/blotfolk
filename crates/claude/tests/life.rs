//! What happens to a computer over a day: chats are closed and opened again, the
//! laptop sleeps, files are locked or written anew.

mod common;

use common::*;
use guild_core::event::{ChatId, Event, EventKind};
use guild_core::model::Guild;
use serde_json::json;

/// A process that started at `started`; its file changes at `at`.
fn process(home: &Home, pid: u32, chat: &str, status: &str, started: i64, at: i64) {
    home.session_json(
        pid,
        at,
        &json!({"pid": pid, "sessionId": chat, "cwd": "C:\\code\\bakery", "name": "Bread",
            "status": status, "statusUpdatedAt": at, "startedAt": started}),
    );
}

#[test]
fn a_chat_opened_again_does_not_have_its_old_agents() {
    let home = Home::new();
    let old = T0 - 10 * HOUR;
    let a = home.agent(CHAT, "a1");
    a.scout(old, json!({}))
        .prompt(old)
        .request(old + 10)
        .shell(old + SEC, "m1", "cargo build");
    process(&home, 7, CHAT, "busy", T0 - 5 * MIN, T0);

    let events = home.reader_since(T0 - 24 * HOUR).poll(T0, PLENTY);
    assert_eq!(story(&events, a.agent_id()).pop().unwrap(), "end Vanished");
    assert_eq!(end_time(&events, a.agent_id()), Some(old + SEC));
    let events = home.reader().poll(T0, PLENTY);
    assert!(story(&events, a.agent_id()).is_empty(), "ended long before");

    // The same while the app is watching.
    let b = home.agent(CHAT, "b1");
    b.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .shell(T0 + SEC, "m1", "cargo build");
    let mut reader = home.reader();
    let events = reader.poll(T0 + 2 * SEC, PLENTY);
    assert_eq!(end_time(&events, b.agent_id()), None);
    process(&home, 7, CHAT, "idle", T0 + 10 * SEC, T0 + 11 * SEC);
    let events = reader.poll(T0 + 12 * SEC, PLENTY);
    assert_eq!(story(&events, b.agent_id()), ["end Vanished"]);

    // The new process goes on with it.
    process(&home, 7, CHAT, "busy", T0 + 10 * SEC, T0 + 20 * SEC);
    b.prompt(T0 + 20 * SEC)
        .request(T0 + 20 * SEC + 10)
        .shell(T0 + 21 * SEC, "m2", "ls");
    let events = watch(&mut reader, T0 + 22 * SEC, T0 + 5 * MIN);
    assert_eq!(story(&events, b.agent_id()), ["start", "think", "Bash"]);
}

#[test]
fn sleep_is_not_silence() {
    for in_flow in [false, true] {
        let home = Home::new();
        home.session(1, CHAT, "busy", T0);
        let a = match in_flow {
            true => home.flow_agent(CHAT, "wf_1", "w1"),
            false => home.agent(CHAT, "a1"),
        };
        a.scout(T0, json!({})).working(T0);
        let mut reader = home.reader();
        watch(&mut reader, T0 + 4 * SEC, T0 + MIN);
        let wake = T0 + 3 * HOUR;
        let events = watch(&mut reader, wake, wake + 5 * MIN);
        assert!(story(&events, a.agent_id()).is_empty(), "in_flow {in_flow}");
        a.shell(wake + 5 * MIN, "m5", "ls");
        let events = watch(&mut reader, wake + 5 * MIN + SEC, wake + 6 * MIN);
        assert_eq!(story(&events, a.agent_id()), ["Bash"]);
        a.result(wake + 6 * MIN, "m5").request(wake + 6 * MIN);
        let events = watch(&mut reader, wake + 6 * MIN + SEC, wake + 35 * MIN);
        assert_eq!(story(&events, a.agent_id()), ["think"]);
        let events = watch(&mut reader, wake + 35 * MIN, wake + 37 * MIN);
        assert_eq!(story(&events, a.agent_id()), ["end Vanished"]);
    }
}

#[test]
fn a_workflow_agent_comes_back_after_an_error() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.flow_agent(CHAT, "wf_1", "w1");
    a.scout(T0, json!({}))
        .working(T0)
        .api_error(T0 + 9 * SEC, "server_error");
    let mut reader = home.reader();
    let events = watch(&mut reader, T0 + 10 * SEC, T0 + 160 * SEC);
    assert_eq!(story(&events, a.agent_id()).pop().unwrap(), "end Failed");
    a.request(T0 + 170 * SEC)
        .shell(T0 + 171 * SEC, "m9", "ls")
        .result(T0 + 172 * SEC, "m9")
        .request(T0 + 172 * SEC);
    let events = watch(&mut reader, T0 + 173 * SEC, T0 + 5 * MIN);
    assert_eq!(
        story(&events, a.agent_id()),
        ["start", "think", "Bash", "think"]
    );
}

#[test]
fn a_forgotten_agent_is_met_again() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.working(T0)
        .hand_back(T0 + 9 * SEC, "m2")
        .scout(T0 + 9 * SEC + 20, json!({"finished": true}));
    let mut reader = home.reader();
    let mut guild = Guild::new();
    let apply = |events: Vec<Event>, guild: &mut Guild| {
        events.iter().for_each(|e| guild.apply(e));
    };
    apply(reader.poll(T0 + 10 * SEC, PLENTY), &mut guild);
    guild.forget(T0 + 5 * HOUR);
    assert!(guild.agents.is_empty());

    let later = T0 + 6 * HOUR;
    a.prompt(later).request(later + 10);
    home.session(1, CHAT, "busy", later);
    apply(
        watch(&mut reader, later + SEC, later + 10 * SEC),
        &mut guild,
    );
    let agent = guild.agents.get(&a.agent_id()).expect("it is back");
    assert!(agent.is_working());
    assert_eq!(agent.started, later + 10, "the time of the first new event");
}

#[cfg(windows)]
#[test]
fn a_locked_transcript_is_read_later() {
    use std::os::windows::fs::OpenOptionsExt;

    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).working(T0);
    let mut reader = home.reader();
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&a.path)
        .expect("locked");
    for i in 0..20 {
        let events = reader.poll(T0 + 5 * SEC + i * 30, PLENTY);
        assert!(story(&events, a.agent_id()).is_empty());
        assert_eq!(reader.backlog(), 0, "nothing to hurry for");
    }
    drop(lock);
    let events = reader.poll(T0 + 11 * SEC, PLENTY);
    assert_eq!(
        story(&events, a.agent_id()),
        ["start", "think", "Read", "think"]
    );
}

#[cfg(windows)]
#[test]
fn files_that_are_not_followed_are_closed() {
    use std::os::windows::fs::OpenOptionsExt;

    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let done = home.agent(CHAT, "a1");
    done.working(T0)
        .hand_back(T0 + 9 * SEC, "m2")
        .scout(T0 + 9 * SEC + 20, json!({"finished": true}));
    home.flow_agent(CHAT, "wf_1", "w1")
        .scout(T0, json!({}))
        .working(T0);
    let journal = home.journal(CHAT, "wf_1");
    journal.line(T0, &json!({"type": "started", "agentId": "w1"}));
    let mut reader = home.reader();
    watch(&mut reader, T0 + 10 * SEC, T0 + MIN);
    for path in [&done.path, &journal.path] {
        // Opening for itself alone fails while anybody else has the file.
        let alone = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path);
        assert!(alone.is_ok(), "{path:?}");
    }
}

#[test]
fn a_transcript_written_anew_is_read_from_its_start() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).working(T0);
    for i in 0..20 {
        let (at, id) = (T0 + 4 * SEC + i * 100, format!("k{i}"));
        a.shell(at, &id, "ls").result(at + 50, &id).request(at + 60);
    }
    let mut reader = home.reader();
    reader.poll(T0 + 10 * SEC, PLENTY);

    // Shorter, with the old beginning: only what is new is told.
    std::fs::write(&a.path, "").expect("written");
    a.working(T0).shell(T0 + 20 * SEC, "n1", "ls");
    let events = reader.poll(T0 + 21 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["Bash"]);
    a.result(T0 + 22 * SEC, "n1").end_turn(T0 + 30 * SEC, "zz");
    let events = watch(&mut reader, T0 + 31 * SEC, T0 + 3 * MIN);
    assert_eq!(story(&events, a.agent_id()), ["end Done"]);
    assert_eq!(reader.backlog(), 0);

    // The same after its end: the end is not repeated.
    std::fs::write(&a.path, "").expect("written");
    a.working(T0).end_turn(T0 + 30 * SEC, "zz");
    set_time(&a.path, T0 + 4 * MIN);
    let events = watch(&mut reader, T0 + 4 * MIN, T0 + 8 * MIN);
    assert!(story(&events, a.agent_id()).is_empty(), "{events:?}");
    a.prompt(T0 + 9 * MIN).request(T0 + 9 * MIN);
    let events = watch(&mut reader, T0 + 9 * MIN, T0 + 10 * MIN);
    assert_eq!(story(&events, a.agent_id()), ["start", "think"]);
}

#[test]
fn a_question_may_stay_open_over_night() {
    let home = Home::new();
    home.session(1, CHAT, "waiting", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .shell(T0 + SEC, "m1", "ls");
    let mut reader = home.reader();
    let events = watch(&mut reader, T0 + 2 * SEC, T0 + 15 * HOUR);
    assert_eq!(story(&events, a.agent_id()), ["start", "think", "Bash"]);
}

#[test]
fn a_crashed_process_does_not_speak_for_its_chat() {
    let home = Home::new();
    process(&home, 1, CHAT, "waiting", T0, T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .shell(T0 + SEC, "m1", "cargo build");
    let mut reader = home.reader();
    let events = reader.poll(T0 + 2 * SEC, PLENTY);
    assert_eq!(chat_story(&events, CHAT).pop().unwrap(), "Asking");
    home.crash(1);
    let events = watch(&mut reader, T0 + 3 * SEC, T0 + MIN);
    assert_eq!(chat_story(&events, CHAT), ["Closed"]);
    assert_eq!(story(&events, a.agent_id()), ["end Vanished"]);

    // The chat is opened again in a new process; the old file still says "waiting".
    process(&home, 2, CHAT, "busy", T0 + 2 * MIN, T0 + 2 * MIN);
    let events = watch(&mut reader, T0 + 2 * MIN, T0 + 3 * MIN);
    assert_eq!(chat_story(&events, CHAT), ["Busy"]);
    process(&home, 2, CHAT, "idle", T0 + 2 * MIN, T0 + 3 * MIN);
    let events = watch(&mut reader, T0 + 3 * MIN, T0 + 4 * MIN);
    assert_eq!(chat_story(&events, CHAT), ["Idle"]);
}

#[test]
fn a_second_process_of_a_chat_takes_nothing_away() {
    let home = Home::new();
    process(&home, 1, CHAT, "busy", T0, T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .shell(T0 + SEC, "m1", "cargo build");
    let mut reader = home.reader();
    reader.poll(T0 + 2 * SEC, PLENTY);
    process(&home, 2, CHAT, "idle", T0 + MIN, T0 + MIN);
    let events = watch(&mut reader, T0 + MIN + SEC, T0 + 5 * MIN);
    assert!(events.is_empty(), "still at work: {events:?}");
    // Two that wait or work: a question comes first.
    process(&home, 2, CHAT, "waiting", T0 + MIN, T0 + 5 * MIN);
    let events = watch(&mut reader, T0 + 5 * MIN + SEC, T0 + 6 * MIN);
    assert_eq!(chat_story(&events, CHAT), ["Asking"]);
}

#[test]
fn a_chat_written_anew_is_read_again() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let chat = home.chat_file(CHAT);
    chat.prompt(T0);
    for n in 0..50 {
        chat.shell(T0 + n, &format!("c{n}"), "ls")
            .result(T0 + n, &format!("c{n}"));
    }
    let mut reader = home.reader();
    reader.poll(T0 + SEC, PLENTY);
    chat.delete();
    chat.prompt(T0 + MIN)
        .tool(T0 + MIN + SEC, "n1", "Read", json!({"file_path": SECRET}));
    let events = watch(&mut reader, T0 + MIN + 2 * SEC, T0 + 2 * MIN);
    assert_eq!(chat_story(&events, CHAT), ["did Reading"]);
}

#[test]
fn a_session_file_may_be_missing_for_a_moment() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .shell(T0 + SEC, "m1", "cargo build");
    let mut reader = home.reader();
    reader.poll(T0 + 2 * SEC, PLENTY);
    home.close_process(1);
    for i in 1..20 {
        let events = reader.poll(T0 + 2 * SEC + i * 30, PLENTY);
        assert!(events.is_empty(), "{events:?}");
    }
    home.session(1, CHAT, "busy", T0);
    let events = watch(&mut reader, T0 + 3 * SEC, T0 + 5 * MIN);
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn a_fork_does_not_take_a_working_agent_away() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).prompt(T0).request(T0 + 10);
    let mut reader = home.reader();
    reader.poll(T0 + SEC, PLENTY);
    // The copy is longer than what was seen of the original so far.
    a.shell(T0 + 2 * SEC, "m1", "cargo build");
    let copy = home.agent(CHAT2, "a1");
    std::fs::copy(&a.path, &copy.path).expect("copied");
    set_time(&copy.path, T0 + 3 * SEC);
    copy.scout(
        T0 + 3 * SEC,
        json!({"stoppedByUser": true, "stoppedForCopy": true}),
    );
    home.session(2, CHAT2, "busy", T0 + 3 * SEC);
    let events = watch(&mut reader, T0 + 3 * SEC, T0 + 5 * MIN);
    assert_eq!(story(&events, a.agent_id()), ["Bash"]);
    let moved = events.iter().any(
        |e| matches!(&e.kind, EventKind::Started { intro, .. } if intro.chat == ChatId::of(CHAT2)),
    );
    assert!(!moved);
}

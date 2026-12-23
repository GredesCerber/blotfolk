//! How a run ends, and when that is decided.

mod common;

use common::*;
use guild_core::event::{Event, EventKind};
use serde_json::json;

#[test]
fn a_reply_that_ends_the_turn() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .working(T0)
        .end_turn(T0 + 9 * SEC, "m2");
    let mut reader = home.reader();
    let first = reader.poll(T0 + 10 * SEC, PLENTY);
    assert_eq!(
        story(&first, a.agent_id()),
        ["start", "think", "Read", "think"]
    );
    assert_ordered(&first, a.agent_id());

    a.scout(T0 + 9 * SEC, json!({"finished": true}));
    let then = reader.poll(T0 + 11 * SEC, PLENTY);
    assert_eq!(story(&then, a.agent_id()), ["end Done"]);
    assert_eq!(end_time(&then, a.agent_id()), Some(T0 + 9 * SEC));
    assert_eq!(reader.backlog(), 0);
}

#[test]
fn a_result_handed_back() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0 + 9 * SEC + 10, json!({"finished": true}))
        .working(T0)
        .hand_back(T0 + 9 * SEC, "m2");
    let events = home.reader().poll(T0 + 10 * SEC, PLENTY);
    assert_eq!(
        story(&events, a.agent_id()),
        [
            "start",
            "think",
            "Read",
            "think",
            "SubagentHandback",
            "end Done"
        ]
    );
}

#[test]
fn old_versions_have_no_mark_and_end_by_silence() {
    for by_handback in [false, true] {
        let home = Home::new();
        home.session(1, CHAT, "busy", T0);
        let a = home.agent(CHAT, "a1");
        a.scout(T0, json!({})).working(T0);
        if by_handback {
            a.hand_back(T0 + 9 * SEC, "m2");
        } else {
            a.end_turn(T0 + 9 * SEC, "m2");
        }
        let mut reader = home.reader();
        let early = reader.poll(T0 + 50 * SEC, PLENTY);
        assert_eq!(end_time(&early, a.agent_id()), None);
        let late = reader.poll(T0 + 70 * SEC, PLENTY);
        assert_eq!(story(&late, a.agent_id()), ["end Done"]);
    }
}

#[test]
fn api_errors_are_final_when_nothing_follows() {
    for (error, end) in [
        ("rate_limit", "end Limit"),
        ("server_error", "end Failed"),
        ("something_new", "end Failed"),
    ] {
        let home = Home::new();
        home.session(1, CHAT, "busy", T0);
        let a = home.agent(CHAT, "a1");
        a.scout(T0, json!({}))
            .working(T0)
            .api_error(T0 + 9 * SEC, error);
        let mut reader = home.reader();
        let early = reader.poll(T0 + 100 * SEC, PLENTY);
        assert_eq!(end_time(&early, a.agent_id()), None, "may be retried");
        let late = reader.poll(T0 + 9 * SEC + 2 * MIN, PLENTY);
        assert_eq!(story(&late, a.agent_id()), [end]);
        assert_eq!(end_time(&late, a.agent_id()), Some(T0 + 9 * SEC));

        // With the mark there is nothing to wait for.
        a.scout(T0 + 9 * SEC, json!({"finished": true}));
        let events = home.reader().poll(T0 + 10 * SEC, PLENTY);
        assert_eq!(story(&events, a.agent_id()).last().unwrap(), end);
    }
}

#[test]
fn a_retry_after_a_limit_goes_on() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .working(T0)
        .api_error(T0 + 9 * SEC, "rate_limit");
    let mut reader = home.reader();
    reader.poll(T0 + 10 * SEC, PLENTY);
    a.request(T0 + 40 * SEC)
        .shell(T0 + 45 * SEC, "m3", "ls")
        .result(T0 + 46 * SEC, "m3");
    let events = reader.poll(T0 + 5 * MIN, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["Bash"]);
    a.request(T0 + 5 * MIN)
        .end_turn(T0 + 5 * MIN + SEC, "m4")
        .scout(T0 + 5 * MIN + SEC, json!({"finished": true}));
    let events = reader.poll(T0 + 5 * MIN + 2 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["think", "end Done"]);
}

#[test]
fn stopped_by_the_person() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let stop = |id: &str| {
        let a = home.agent(CHAT, id);
        a.working(T0);
        a
    };
    let plain = stop("a1");
    plain.scout(T0 + 5 * SEC, json!({"stoppedByUser": true}));
    let swept = stop("a2");
    swept.interrupted(T0 + 4 * SEC).scout(
        T0 + 5 * SEC,
        json!({"stoppedByUser": true, "sweptByStop": true}),
    );
    // It had finished before; the stop only let a copy of it go on.
    let copied = stop("a3");
    copied.end_turn(T0 + 4 * SEC, "m2").scout(
        T0 + HOUR,
        json!({"finished": true, "stoppedByUser": true, "stoppedForCopy": true}),
    );
    let half = stop("a4");
    half.scout(
        T0 + 5 * SEC,
        json!({"finished": true, "stoppedByUser": true}),
    );
    let events = home.reader().poll(T0 + HOUR + SEC, PLENTY);
    let end = |a: &Script| story(&events, a.agent_id()).pop().unwrap();
    assert_eq!(end(&plain), "end Stopped");
    assert_eq!(end(&swept), "end Stopped");
    assert_eq!(end(&copied), "end Done");
    assert_eq!(end(&half), "end Stopped");
}

#[test]
fn an_interruption_without_a_mark() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .shell(T0 + SEC, "m1", "sleep 100")
        .interrupted(T0 + 5 * SEC);
    let events = home.reader().poll(T0 + 6 * SEC, PLENTY);
    assert_eq!(
        story(&events, a.agent_id()),
        ["start", "think", "Bash", "end Stopped"]
    );
    assert_eq!(end_time(&events, a.agent_id()), Some(T0 + 5 * SEC));
}

#[test]
fn an_interruption_beats_the_mark() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.working(T0)
        .interrupted(T0 + 5 * SEC)
        .scout(T0 + 5 * SEC, json!({"finished": true}));
    let events = home.reader().poll(T0 + 20 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()).pop().unwrap(), "end Stopped");
}

#[test]
fn vanished_with_its_process() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).working(T0);
    let mut reader = home.reader();
    reader.poll(T0 + 10 * SEC, PLENTY);
    home.close_process(1);
    let once = reader.poll(T0 + 20 * SEC, PLENTY);
    assert_eq!(end_time(&once, a.agent_id()), None, "one look may be wrong");
    let again = reader.poll(T0 + 20 * SEC + 50, PLENTY);
    assert_eq!(
        end_time(&again, a.agent_id()),
        None,
        "quick looks prove nothing"
    );
    let twice = reader.poll(T0 + 23 * SEC, PLENTY);
    assert_eq!(story(&twice, a.agent_id()), ["end Vanished"]);
    assert_eq!(
        end_time(&twice, a.agent_id()),
        Some(T0 + 3 * SEC + 10),
        "the time of the last line"
    );
    assert_eq!(chat_story(&twice, CHAT), ["Closed"]);
}

#[test]
fn a_finished_agent_does_not_vanish_with_its_process() {
    let home = Home::new();
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .working(T0)
        .end_turn(T0 + 9 * SEC, "m2");
    let b = home.agent(CHAT, "a2");
    b.scout(T0, json!({}))
        .working(T0)
        .api_error(T0 + 9 * SEC, "rate_limit");
    let mut reader = home.reader();
    let mut events = reader.poll(T0 + 10 * SEC, PLENTY);
    events.extend(reader.poll(T0 + 13 * SEC, PLENTY));
    assert_eq!(story(&events, a.agent_id()).pop().unwrap(), "end Done");
    assert_eq!(story(&events, b.agent_id()).pop().unwrap(), "end Limit");
}

#[test]
fn a_long_command_keeps_the_agent_working() {
    let home = Home::new();
    home.session(1, CHAT, "idle", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .shell(T0 + SEC, "m1", "cargo build");
    let mut reader = home.reader();
    reader.poll(T0 + 2 * SEC, PLENTY);
    // Something unimportant is written meanwhile.
    let events = watch(&mut reader, T0 + MIN, T0 + 31 * MIN);
    assert!(story(&events, a.agent_id()).is_empty());
    let attachment = json!({"attachment": {"type": "x"}, "type": "attachment"});
    a.row(T0 + 31 * MIN, attachment);
    let events = watch(&mut reader, T0 + 31 * MIN, T0 + 300 * MIN);
    assert!(story(&events, a.agent_id()).is_empty());
    a.result(T0 + 301 * MIN, "m1").request(T0 + 301 * MIN);
    let events = reader.poll(T0 + 301 * MIN + SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["check ok", "think"]);

    // Its process crashed and left the session file: nobody believes it for ever.
    a.shell(T0 + 302 * MIN, "m2", "cargo build");
    let events = watch(&mut reader, T0 + 302 * MIN, T0 + 14 * HOUR);
    assert!(end_time(&events, a.agent_id()).is_none());
    let events = watch(&mut reader, T0 + 14 * HOUR, T0 + 18 * HOUR);
    assert_eq!(story(&events, a.agent_id()), ["end Vanished"]);
}

#[test]
fn a_lost_request_is_given_up() {
    let home = Home::new();
    home.session(1, CHAT, "idle", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).prompt(T0).request(T0 + 10);
    let mut reader = home.reader();
    let events = watch(&mut reader, T0 + SEC, T0 + 29 * MIN);
    assert_eq!(story(&events, a.agent_id()), ["start", "think"]);
    let events = watch(&mut reader, T0 + 29 * MIN, T0 + 31 * MIN);
    assert_eq!(story(&events, a.agent_id()), ["end Vanished"]);
}

#[test]
fn the_mark_may_overtake_the_last_lines() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0 + 5 * SEC, json!({"finished": true})).working(T0);
    let mut reader = home.reader();
    let events = reader.poll(T0 + 6 * SEC, PLENTY);
    assert_eq!(end_time(&events, a.agent_id()), None, "wait for the rest");
    a.hand_back(T0 + 4 * SEC, "m2");
    let events = reader.poll(T0 + 7 * SEC, PLENTY);
    assert_eq!(
        story(&events, a.agent_id()),
        ["SubagentHandback", "end Done"]
    );
}

fn is_start(event: &Event) -> bool {
    matches!(event.kind, EventKind::Started { .. })
}

#[test]
fn a_resumed_agent_ends_twice() {
    let write_first = |a: &Script| {
        a.working(T0)
            .hand_back(T0 + 9 * SEC, "m2")
            .scout(T0 + 9 * SEC + 20, json!({"finished": true}));
    };
    let write_second = |a: &Script| {
        // The old mark is still there while it works.
        a.prompt(T0 + 10 * MIN)
            .request(T0 + 10 * MIN + 10)
            .shell(T0 + 10 * MIN + SEC, "m3", "ls")
            .result(T0 + 10 * MIN + 2 * SEC, "m3");
    };
    let write_third = |a: &Script| {
        a.request(T0 + 11 * MIN)
            .end_turn(T0 + 11 * MIN + SEC, "m4")
            .scout(T0 + 11 * MIN + SEC, json!({"finished": true}));
    };

    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    let mut reader = home.reader();
    write_first(&a);
    let mut live = reader.poll(T0 + 10 * SEC, PLENTY);
    assert_eq!(story(&live, a.agent_id()).pop().unwrap(), "end Done");
    write_second(&a);
    let second = reader.poll(T0 + 10 * MIN + 10 * SEC, PLENTY);
    // Told again: whoever forgot it after the first end has to meet it again.
    assert_eq!(story(&second, a.agent_id()), ["start", "think", "Bash"]);
    assert_eq!(second.first().map(|e| e.at), Some(T0 + 10 * MIN + 10));
    live.extend(second);
    write_third(&a);
    let third = reader.poll(T0 + 11 * MIN + 2 * SEC, PLENTY);
    assert_eq!(story(&third, a.agent_id()), ["think", "end Done"]);
    live.extend(third);
    assert_ordered(&live, a.agent_id());

    // Reading everything later tells the same story, and so does a replay; there
    // the second start is not needed.
    live.remove(live.iter().rposition(is_start).expect("two starts"));
    let mut late = home.reader();
    let at_once = late.poll(T0 + HOUR, PLENTY);
    assert_eq!(
        full_story(&at_once, a.agent_id()),
        full_story(&live, a.agent_id())
    );
    let replay = late.replay(a.agent_id()).expect("a known agent");
    assert_eq!(
        full_story(&replay, a.agent_id()),
        full_story(&live, a.agent_id())
    );
}

#[test]
fn a_copy_of_an_unfinished_run_is_not_working() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let long_ago = T0 - 100 * HOUR;
    let thinking = home.agent(CHAT, "a1");
    thinking.scout(long_ago, json!({})).working(long_ago);
    let running = home.agent(CHAT, "a2");
    running.scout(long_ago, json!({})).working(long_ago).shell(
        long_ago + 5 * SEC,
        "m2",
        "cargo build",
    );
    // A fork of the chat writes the files anew.
    for a in [&thinking, &running] {
        set_time(&a.path, T0);
    }
    let events = home.reader().poll(T0 + SEC, PLENTY);
    for a in [&thinking, &running] {
        assert_eq!(story(&events, a.agent_id()).pop().unwrap(), "end Vanished");
        let end = end_time(&events, a.agent_id()).unwrap();
        assert!(end < long_ago + MIN, "the time of the last line");
    }
}

//! Finding and reading transcripts: odd content, growth, limits, privacy.

mod common;

use std::io::Write;
use std::time::{Duration, Instant};

use common::*;
use guild_core::event::{AgentId, EventKind, Role};
use guild_core::model::Guild;
use serde_json::{Value, json};

fn intro_of(
    events: &[guild_core::event::Event],
    id: AgentId,
) -> Option<guild_core::event::AgentIntro> {
    events.iter().rev().find_map(|e| match &e.kind {
        EventKind::Started { agent, intro } if *agent == id => Some((**intro).clone()),
        _ => None,
    })
}

#[test]
fn an_agent_is_introduced_by_its_meta() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(
        T0,
        json!({"agentType": "ecc:rust-reviewer", "model": "claude-opus-5-6[1m]"}),
    )
    .working(T0);
    let b = home.agent(CHAT, "b1");
    b.scout(
        T0,
        json!({"parentAgentId": "a1", "spawnDepth": 2, "model": null}),
    )
    .working(T0 + SEC);
    let events = home.reader().poll(T0 + 10 * SEC, PLENTY);

    let first = intro_of(&events, a.agent_id()).expect("started");
    assert_eq!(first.role, Role::Reviewer);
    assert_eq!(first.type_name.as_ref(), "ecc:rust-reviewer");
    assert_eq!(first.task.as_ref(), "count the loaves");
    assert_eq!(first.model.as_ref(), "opus");
    assert_eq!((first.parent, first.phase), (None, None));
    let nested = intro_of(&events, b.agent_id()).expect("started");
    assert_eq!(nested.parent, Some(a.agent_id()));
    assert_eq!(nested.model.as_ref(), "haiku", "from the first reply");
    let started = events
        .iter()
        .find(|e| matches!(&e.kind, EventKind::Started { agent, .. } if *agent == b.agent_id()));
    assert_eq!(started.map(|e| e.at), Some(T0 + SEC));
}

#[test]
fn workflow_agents_end_by_the_journal() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.flow_agent(CHAT, "wf_one", "w1");
    a.meta(
        T0,
        json!({"agentType": "workflow-subagent", "description": "check:oven",
            "inWorkflowRun": true, "workflowPhase": "Verify"}),
    )
    .working(T0);
    // This one is described only by the journal.
    let b = home.flow_agent(CHAT, "wf_one", "w2");
    b.meta(T0, json!({"agentType": "workflow-subagent"}))
        .working(T0);
    let journal = home.journal(CHAT, "wf_one");
    journal
        .line(T0, &json!({"type": "launched"}))
        .line(
            T0,
            &json!({"type": "started", "agentId": "w1", "phase": "Verify"}),
        )
        .line(
            T0,
            &json!({"type": "started", "agentId": "w2", "label": "find:flour", "phase": "Find"}),
        );
    let mut reader = home.reader();
    let events = reader.poll(T0 + 10 * SEC, PLENTY);
    let (first, second) = (
        intro_of(&events, a.agent_id()).expect("started"),
        intro_of(&events, b.agent_id()).expect("started"),
    );
    assert_eq!(first.role, Role::Reviewer);
    assert_eq!(first.phase.as_deref(), Some("Verify"));
    assert_eq!(second.role, Role::Scout);
    assert_eq!(second.task.as_ref(), "find:flour");
    assert_eq!(end_time(&events, a.agent_id()), None);

    let output = json!({"verdict": SECRET});
    a.tool(T0 + 11 * SEC, "m2", "StructuredOutput", output.clone())
        .result(T0 + 12 * SEC, "m2");
    journal.line(
        T0 + 12 * SEC,
        &json!({"type": "result", "agentId": "w1", "result": output}),
    );
    let events = reader.poll(T0 + 13 * SEC, PLENTY);
    assert_eq!(
        story(&events, a.agent_id()),
        ["StructuredOutput", "end Done"]
    );
    assert!(story(&events, b.agent_id()).is_empty());
}

#[test]
fn broken_and_half_written_lines() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .prompt(T0)
        .raw(
            T0,
            b"{\"type\":\"assistant\",\"mess\n\n\xff\xfe\n[]\nnull\n",
        )
        .request(T0 + 10);
    let whole = json!({"type": "assistant", "timestamp": stamp(T0 + SEC),
        "message": {"id": "m1", "content": [
            {"type": "tool_use", "id": "t1", "name": "Grep", "input": {}}]}})
    .to_string();
    let (left, right) = whole.split_at(whole.len() / 2);
    a.raw(T0 + SEC, left.as_bytes());
    let mut reader = home.reader();
    let events = reader.poll(T0 + 2 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["start", "think"]);
    assert_eq!(reader.backlog(), 0, "half a line is not a backlog");
    assert!(story(&reader.poll(T0 + 3 * SEC, PLENTY), a.agent_id()).is_empty());
    a.raw(T0 + 3 * SEC, right.as_bytes())
        .raw(T0 + 3 * SEC, b"\n");
    let events = reader.poll(T0 + 4 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["Grep"]);
}

#[test]
fn a_reply_on_several_lines_counts_once() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    let thought = json!({"type": "thinking", "thinking": SECRET});
    let call = |id: &str| json!({"type": "tool_use", "id": id, "name": "Read", "input": {}});
    a.scout(T0, json!({}))
        .prompt(T0)
        .request(T0 + 10)
        .reply(T0 + SEC, "m1", "tool_use", thought, 3)
        .reply(T0 + SEC, "m1", "tool_use", call("t1"), 3)
        .reply(T0 + SEC, "m1", "tool_use", call("t2"), 7)
        .result(T0 + 2 * SEC, "t2")
        .request(T0 + 2 * SEC)
        .result(T0 + 3 * SEC, "t1")
        .request(T0 + 3 * SEC)
        .reply(T0 + 4 * SEC, "m2", "tool_use", call("t3"), 100);
    let events = home.reader().poll(T0 + 5 * SEC, PLENTY);
    // 1 input + 10 cache writes + output; the second reply adds to the first.
    assert_eq!(
        full_story(&events, a.agent_id()),
        [
            "start", "think", "used 14", "Read", "Read", "used 18", "think", "Read", "used 129"
        ]
    );
    let mut guild = Guild::new();
    events.iter().for_each(|e| guild.apply(e));
    let agent = &guild.agents[&a.agent_id()];
    assert_eq!(agent.tokens.cache_read, 1000);
}

#[test]
fn unknown_things_are_ignored() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.meta(T0, json!({"brandNew": {"deep": [1, 2]}, "agentType": 7}))
        .line(T0, &json!({"type": "hologram", "message": 5}))
        .line(T0, &json!({"no": "type"}))
        .row(T0, json!({"type": "user"}))
        .row(
            T0,
            json!({"type": "assistant", "message": {"content": "text"}}),
        )
        .row(
            T0 + SEC,
            json!({"type": "assistant", "message": {"id": null, "content": [
                {"type": "hologram"}, {"type": "tool_use", "name": "NewTool"}]}}),
        );
    // Files that are not agents.
    let folder = a.path.parent().expect("a folder");
    std::fs::create_dir_all(folder.join("model-calls/agent-x.jsonl")).expect("created");
    std::fs::write(folder.join("notes.txt"), SECRET).expect("written");
    let events = home.reader().poll(T0 + 2 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["start", "NewTool"]);
    let intro = intro_of(&events, a.agent_id()).expect("started");
    assert_eq!((intro.type_name.as_ref(), intro.role), ("", Role::Other));
}

#[test]
fn lines_without_a_time_get_the_time_of_the_file() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).line(
        T0,
        &json!({"type": "assistant", "timestamp": "soon", "message": {"id": "m1",
            "content": [{"type": "tool_use", "id": "t1", "name": "Read"}]}}),
    );
    let events = home.reader().poll(T0 + 5 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["start", "Read"]);
    assert!(events.iter().all(|e| e.at == T0), "{events:?}");
}

#[test]
fn an_attachment_from_the_past_is_not_the_start() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}))
        .row(
            T0 - 50 * HOUR,
            json!({"attachment": {"type": "x"}, "type": "attachment"}),
        )
        .working(T0);
    let events = home.reader().poll(T0 + 5 * SEC, PLENTY);
    let start = events
        .iter()
        .find(|e| matches!(e.kind, EventKind::Started { .. }));
    assert_eq!(start.map(|e| e.at), Some(T0));
}

#[test]
fn a_meta_that_comes_late_or_never() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let (late, never) = (home.agent(CHAT, "a1"), home.agent(CHAT, "a2"));
    late.working(T0);
    never.working(T0);
    let mut reader = home.reader();
    let events = reader.poll(T0 + 4 * SEC, PLENTY);
    assert!(story(&events, late.agent_id()).is_empty(), "wait a little");
    late.scout(T0 + 5 * SEC, json!({}));
    let events = reader.poll(T0 + 5 * SEC, PLENTY);
    assert_eq!(
        story(&events, late.agent_id()),
        ["start", "think", "Read", "think"]
    );
    let mut events = Vec::new();
    for i in 0..4 {
        events.extend(reader.poll(T0 + (6 + i) * SEC, PLENTY));
    }
    assert_eq!(
        story(&events, never.agent_id()),
        ["start", "think", "Read", "think"]
    );
    let intro = intro_of(&events, never.agent_id()).expect("started");
    assert_eq!(intro.type_name.as_ref(), "");

    never.scout(T0 + 20 * SEC, json!({}));
    let events = reader.poll(T0 + 20 * SEC, PLENTY);
    assert_eq!(story(&events, never.agent_id()), ["start"], "told again");
    let intro = intro_of(&events, never.agent_id()).expect("started");
    assert_eq!(intro.role, Role::Scout);
}

#[test]
fn a_meta_without_a_transcript_is_enough_to_start() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({}));
    let mut reader = home.reader();
    let events = reader.poll(T0 + SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["start"]);
    a.working(T0 - 20);
    let events = reader.poll(T0 + 4 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()), ["think", "Read", "think"]);
    assert!(events.iter().all(|e| e.at >= T0), "never before the start");
}

#[test]
fn checks_are_told_with_their_result() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).prompt(T0);
    let mut at = T0;
    let mut run = |command: &str, is_error: bool, text: &str| {
        at += SEC;
        let id = format!("m{at}");
        a.shell(at, &id, command)
            .answer(at + 10, &id, is_error, text);
    };
    run("cd oven && cargo test", false, "ok");
    run("npm run lint", true, "Exit code 1\nbad");
    run("cat tests/oven.rs", true, "Exit code 1");
    run("cargo test", true, "Permission to use Bash has been denied");
    let background = json!({"command": "cargo test", "run_in_background": true});
    a.tool(T0 + 20 * SEC, "bg", "Bash", background)
        .result(T0 + 21 * SEC, "bg");
    let events = home.reader().poll(T0 + 30 * SEC, PLENTY);
    let checks: Vec<_> = story(&events, a.agent_id())
        .into_iter()
        .filter(|s| s.starts_with("check"))
        .collect();
    assert_eq!(checks, ["check ok", "check failed"]);
}

#[test]
fn old_runs_are_counted_but_not_read() {
    let home = Home::new();
    let old = T0 - 10 * HOUR;
    let write = |id: &str, meta: Value| {
        let a = home.agent(CHAT, id);
        a.working(old).hand_back(old + 9 * SEC, "m2");
        a.scout(old + 10 * SEC, meta);
        a
    };
    let resumed = write("a1", json!({"finished": true}));
    write("a2", json!({"finished": true}));
    write("a3", json!({"finished": true, "stoppedByUser": true}));
    write("a4", json!({}));
    write("a5", json!({"finished": true, "agentType": "advisor"}));
    let flow = home.flow_agent(CHAT, "wf_old", "w1");
    flow.working(old).meta(
        old,
        json!({"agentType": "workflow-subagent", "workflowPhase": "Fix"}),
    );
    home.journal(CHAT, "wf_old")
        .line(old, &json!({"type": "result", "agentId": "w1"}));
    let today = home.agent(CHAT, "a9");
    today
        .working(T0)
        .hand_back(T0 + 9 * SEC, "m2")
        .scout(T0 + 9 * SEC + 20, json!({"finished": true}));

    let mut reader = home.reader();
    let events = reader.poll(T0 + 10 * SEC, PLENTY);
    let veterans = |events: &[guild_core::event::Event]| {
        let mut out = Vec::new();
        for e in events {
            if let EventKind::Veteran { role, runs } = e.kind {
                out.push((role, runs));
            }
        }
        out
    };
    assert_eq!(
        veterans(&events),
        [(Role::Scout, 2), (Role::Advisor, 1), (Role::Fixer, 1)]
    );
    let mut guild = Guild::new();
    events.iter().for_each(|e| guild.apply(e));
    assert_eq!(guild.agents.len(), 1, "only today's run is an agent");
    assert_eq!(guild.skill(Role::Scout).runs, 3);
    assert!(veterans(&reader.poll(T0 + 11 * SEC, PLENTY)).is_empty());

    // An old one goes on: now it is an agent and no longer a veteran.
    home.session(1, CHAT, "busy", T0 + MIN);
    resumed.prompt(T0 + MIN).request(T0 + MIN + 10);
    let events = reader.poll(T0 + MIN + SEC, PLENTY);
    assert_eq!(veterans(&events), [(Role::Scout, 1)]);
    assert_eq!(
        story(&events, resumed.agent_id()),
        [
            "start",
            "think",
            "Read",
            "think",
            "SubagentHandback",
            "end Done",
            "think"
        ]
    );
    // Old runs can be replayed too.
    let replay = reader.replay(AgentId::of("a2")).expect("a known run");
    assert_eq!(story(&replay, AgentId::of("a2")).pop().unwrap(), "end Done");
    assert!(reader.replay(AgentId::of("nobody")).is_none());
}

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
fn agents_that_appear_or_disappear_later() {
    let home = Home::new();
    home.session(1, CHAT, "idle", T0 - HOUR);
    let mut reader = home.reader();
    reader.poll(T0, PLENTY);
    // The whole project folder is new.
    let a = home.agent(CHAT, "a1");
    a.scout(T0, json!({})).working(T0);
    home.chat_file(CHAT).prompt(T0);
    home.session(1, CHAT, "busy", T0);
    let mut events = reader.poll(T0 + 12 * SEC, PLENTY);
    events.extend(reader.poll(T0 + 30 * SEC, PLENTY));
    assert_eq!(
        story(&events, a.agent_id()),
        ["start", "think", "Read", "think"]
    );

    // A chat without a process file is still found by the slow look over the tree.
    let b = home.agent(CHAT2, "b1");
    b.scout(T0 + 30 * SEC, json!({})).working(T0 + 30 * SEC);
    let mut events = Vec::new();
    for i in 0..40 {
        events.extend(reader.poll(T0 + (31 + i) * SEC, PLENTY));
    }
    assert_eq!(story(&events, b.agent_id()).pop().unwrap(), "end Vanished");

    a.delete();
    for i in 0..10 {
        reader.poll(T0 + (80 + i) * SEC, PLENTY);
    }
    assert_eq!(reader.backlog(), 0);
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

#[test]
fn a_forked_chat_has_copies_of_its_agents() {
    let home = Home::new();
    home.session(1, CHAT, "busy", T0);
    let a = home.agent(CHAT, "a1");
    a.scout(T0 + 10 * SEC, json!({"finished": true}))
        .working(T0)
        .hand_back(T0 + 9 * SEC, "m2");
    let mut reader = home.reader();
    let events = reader.poll(T0 + 10 * SEC, PLENTY);
    assert_eq!(story(&events, a.agent_id()).pop().unwrap(), "end Done");

    let copy = home.agent(CHAT2, "a1");
    std::fs::copy(&a.path, &copy.path).expect("copied");
    set_time(&copy.path, T0 + MIN);
    copy.scout(
        T0 + MIN,
        json!({"finished": true, "stoppedByUser": true, "stoppedForCopy": true}),
    );
    home.session(2, CHAT2, "busy", T0 + MIN);
    let events = reader.poll(T0 + MIN + SEC, PLENTY);
    assert!(story(&events, a.agent_id()).is_empty(), "nothing happened");
    let mut both = home.reader();
    let events = both.poll(T0 + MIN + SEC, PLENTY);
    let intro = intro_of(&events, a.agent_id()).expect("started");
    assert_eq!(intro.chat, guild_core::event::ChatId::of(CHAT));

    // The copy goes on: only what is new is told, and it belongs to the fork.
    copy.prompt(T0 + 2 * MIN)
        .request(T0 + 2 * MIN)
        .shell(T0 + 2 * MIN + SEC, "m3", "ls");
    for reader in [&mut reader, &mut both] {
        let events = reader.poll(T0 + 3 * MIN, PLENTY);
        assert_eq!(story(&events, a.agent_id()), ["start", "think", "Bash"]);
        assert_ordered(&events, a.agent_id());
        let intro = intro_of(&events, a.agent_id()).expect("started");
        assert_eq!(intro.chat, guild_core::event::ChatId::of(CHAT2));
    }

    // A copy made today of a run from last week is not today's run.
    let old = home.agent(CHAT2, "a7");
    old.working(T0 - 100 * HOUR)
        .hand_back(T0 - 99 * HOUR, "m2")
        .scout(
            T0,
            json!({"finished": true, "stoppedByUser": true, "stoppedForCopy": true}),
        );
    set_time(&old.path, T0);
    let events = home.reader().poll(T0 + 3 * MIN, PLENTY);
    assert!(story(&events, old.agent_id()).is_empty());
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::Veteran {
            role: Role::Scout,
            runs: 1
        }
    )));
}

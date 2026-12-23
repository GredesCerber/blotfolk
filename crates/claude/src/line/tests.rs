use super::*;

fn row(json: &str) -> Row<'_> {
    parse(json.as_bytes()).expect("valid JSON").row
}

#[test]
fn useless_lines_are_seen_by_their_start() {
    let cases: [(&str, bool); 9] = [
        (r#"{"type":"api-request-blob","message":{}}"#, true),
        (r#"{"type":"data-flow-records","v":1}"#, true),
        (r#"{"type":"something-new","v":1}"#, true),
        (r#"{"type":"api-request","id":"x"}"#, false),
        (r#"{"type":"user","message":{}}"#, false),
        (
            r#"{"parentUuid":"x","attachment":{"a":1},"type":"attachment"}"#,
            true,
        ),
        (
            r#"{"parentUuid":"x","type":"user","message":{"attachment":{}}}"#,
            false,
        ),
        (r#"{"a":"\"attachment\":{","type":"user"}"#, false),
        ("", false),
    ];
    for (line, expected) in cases {
        assert_eq!(useless(line.as_bytes()), expected, "{line}");
    }
}

#[test]
fn unexpected_types_do_not_lose_the_line() {
    let odd = r#"{"type":"assistant","timestamp":5,"cwd":null,"isSidechain":"yes",
        "message":{"id":7,"usage":null,"stop_reason":["x"],"content":[3,null,"x",
        {"type":"tool_use","id":"t1","name":"Read","input":"text"}]}}"#;
    let Row::Reply(reply) = row(odd) else {
        panic!("a reply")
    };
    assert_eq!(reply.tools.len(), 1);
    assert_eq!(reply.tokens, Some(Tokens::default()));
    assert!(matches!(row(r#"{"type":"user","message":4}"#), Row::Prompt));
    assert!(matches!(row(r#"{"type":{}}"#), Row::Other));
    assert!(matches!(row("{}"), Row::Other));
    assert!(parse(b"{\"type\":\"us").is_none());
    assert!(matches!(row("[1]"), Row::Other));
}

#[test]
fn interruptions_come_as_text_or_blocks() {
    for json in [
        r#"{"type":"user","message":{"content":"[Request interrupted by user]"}}"#,
        r#"{"type":"user","message":{"content":[{"type":"text",
            "text":"[Request interrupted by user for tool use]"}]}}"#,
    ] {
        assert!(matches!(row(json), Row::Interrupted));
    }
}

fn result(is_error: bool, content: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"content":[{{"type":"tool_result",
        "tool_use_id":"t","is_error":{is_error},"content":{content}}}]}}}}"#
    )
}

#[test]
fn commands_that_did_not_run_or_finish_say_nothing() {
    let moved = r#""Command was moved to the background (ID: x)""#;
    let late = r#"[{"type":"text","text":"Command did not complete within 120 s"}]"#;
    let cases = [
        (true, r#""Exit code 1\nboom""#, false),
        (true, r#""Permission to use Bash was denied""#, true),
        (false, r#""Permission bits are fine""#, false),
        (
            true,
            r#"[{"type":"text","text":"<tool_use_error>no"}]"#,
            true,
        ),
        (true, r#"[{"type":"image"}]"#, false),
        (true, "[]", false),
        (false, moved, true),
        (true, moved, true),
        (false, late, true),
    ];
    for (is_error, content, unknown) in cases {
        let json = result(is_error, content);
        let Row::Answers(a) = row(&json) else {
            panic!("answers")
        };
        let got = a.first().map(|a| (a.failed, a.unknown));
        assert_eq!(got, Some((is_error, unknown)), "{content}");
    }
}

#[test]
fn reports_are_read_only_when_asked() {
    let cases = [
        (r#""1 failed, 2 passed""#, Some(false)),
        (r#""3 passed""#, Some(true)),
        (r#""hello""#, None),
        (
            r#"[{"type":"text","text":"3 passed"},{"type":"text","text":"1 failed"}]"#,
            Some(false),
        ),
        ("5", None),
    ];
    for (content, expected) in cases {
        let json = result(false, content);
        let Row::Answers(mut answers) = row(&json) else {
            panic!("answers")
        };
        assert_eq!(answers.first().and_then(|a| a.report), None);
        add_reports(json.as_bytes(), &mut answers);
        assert_eq!(
            answers.first().and_then(|a| a.report),
            expected,
            "{content}"
        );
    }
}

#[test]
fn only_shell_commands_in_the_foreground_are_checks() {
    let tool = |name: &str, input: &str| {
        let json = format!(
            r#"{{"type":"assistant","message":{{"id":"m","content":[
            {{"type":"tool_use","id":"t","name":"{name}","input":{input}}}]}}}}"#
        );
        match row(&json) {
            Row::Reply(r) => r.tools.first().map(|t| t.check).unwrap_or_default(),
            _ => Check::No,
        }
    };
    use Check::{Hidden, No, Telling};
    let piped = r#"{"command":"cargo test | Select-Object -Last 3"}"#;
    let cases = [
        ("Bash", r#"{"command":"cargo test"}"#, Telling),
        (
            "PowerShell",
            r#"{"timeout":5,"command":"npm run lint"}"#,
            Telling,
        ),
        ("Bash", piped, Hidden),
        ("PowerShell", piped, Telling),
        (
            "Bash",
            r#"{"command":"cargo test","run_in_background":true}"#,
            No,
        ),
        ("Other", r#"{"command":"cargo test"}"#, No),
        ("Bash", r#"{"command":["cargo test"]}"#, No),
    ];
    for (name, input, expected) in cases {
        assert_eq!(tool(name, input), expected, "{name} {input}");
    }
}

#[test]
fn times_are_milliseconds() {
    let line = br#"{"type":"user","timestamp":"2026-01-02T03:04:05.678Z"}"#;
    assert_eq!(parse(line).and_then(|l| l.at), Some(1_767_323_045_678));
    assert_eq!(parse(br#"{"timestamp":"soon"}"#).and_then(|l| l.at), None);
}
